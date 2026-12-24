//! Package building: merge dependency sources in topological order into one executable source.
//!
//! Merge rules:
//! - Dependency libraries (`src/lib.aero`) may only contain declarations (functions, types,
//!   constants, traits, impls, modules, imports); executable statements are rejected
//!   (libraries have no side effects at load time);
//! - The root package `src/main.aero` statements are appended last (the main block);

use std::path::Path;

use aero_parse::ast::Stmt;

use crate::graph::{resolve_with_lock, load_manifest, CrateSource, PmError};

/// Resolve the tree, persist `Aero.lock`, and log a friendly summary line.
fn resolve_and_lock(root: &std::path::Path) -> Result<Vec<CrateSource>, PmError> {
    let res = resolve_with_lock(root)?;
    if !res.lock.entries.is_empty() {
        res.lock.save(root)?;
    }
    Ok(res.crates)
}

/// 目标平台对应的源码后缀：Windows 取 `src/lib.windows.aero`，其余取
/// `src/lib.unix.aero`（没有这个文件就退回 `src/lib.aero`）。
///
/// 语言还没有条件编译，包管理器只认一个 `src/lib.aero`，所以同一个包想在两个
/// 平台上各自调各自的系统接口时，只能把平台相关那份单独放一个文件。
fn platform_tag(target: &str) -> &'static str {
    if target.contains("windows") {
        "windows"
    } else {
        "unix"
    }
}

fn read_source_file(path: &std::path::Path) -> Result<String, PmError> {
    std::fs::read_to_string(path)
        .map_err(|e| PmError::new(format!("cannot read {}: {e}", path.display())))
}

/// Merge the dependency tree into a single source text.
pub fn merge_source(crates: &[CrateSource], target: &str) -> Result<String, PmError> {
    let tag = platform_tag(target);
    let mut out = String::new();
    for cs in crates {
        if cs.is_root {
            continue;
        }
        // 平台专用的库优先：src/lib.<tag>.aero 存在就用它。
        let per_os = cs.root.join("src").join(format!("lib.{tag}.aero"));
        let lib = if per_os.exists() {
            Some(read_source_file(&per_os)?)
        } else {
            cs.lib_source.clone()
        };
        if let Some(lib) = &lib {
            reject_top_level_stmts(cs, lib)?;
            out.push_str(&format!("// ===== dependency library: {} =====\n", cs.name));
            out.push_str(lib);
            if !lib.ends_with('\n') {
                out.push('\n');
            }
        }
    }
    let root = crates.iter().find(|c| c.is_root).ok_or_else(|| {
        PmError::new("dependency tree lacks the root package".to_string())
    })?;
    let main = root.main_source.as_ref().ok_or_else(|| {
        PmError::new(format!("root package {} lacks src/main.aero", root.name))
    })?;
    out.push_str(&format!("// ===== root package: {} (main) =====\n", root.name));
    out.push_str(main);
    Ok(out)
}

/// Library files may only contain function definitions: any non-`FnDef` top-level statement is an error.
fn reject_top_level_stmts(cs: &CrateSource, lib: &str) -> Result<(), PmError> {
    let program = aero_parse::parse_source(lib).map_err(|e| {
        PmError::new(format!("library {} syntax error: {}:{}: {}", cs.name, e.line, e.col, e.msg))
    })?;
    for stmt in &program.stmts {
        // Libraries may contain any declaration with no load-time side effects:
        // functions, types, constants, traits, impls, modules and imports.
        // Executable statements (`let`, `print`, expressions, ...) are rejected.
        match stmt {
            Stmt::FnDef { .. }
            | Stmt::StructDef { .. }
            | Stmt::UnionDef { .. }
            | Stmt::ConstDef { .. }
            | Stmt::EnumDef { .. }
            | Stmt::TraitDef { .. }
            | Stmt::ImplBlock { .. }
            | Stmt::ModDef { .. }
            | Stmt::UseDecl { .. }
            | Stmt::Pub(..) => continue,
            _ => {}
        }
        let sp = stmt.span();
        return Err(PmError::new(format!(
            "library {} may only contain declarations; non-declaration statement at line {}",
            cs.name, sp.line
        )));
    }
    Ok(())
}

pub fn build_source(root: &std::path::Path) -> Result<String, PmError> {
    build_source_for_target(root, aero_ir::aot::host_target_triple())
}

/// [`build_source`] for an explicit target triple, so `src/lib.<os>.aero` picks
/// the right file for cross builds too.
pub fn build_source_for_target(root: &std::path::Path, target: &str) -> Result<String, PmError> {
    let crates = resolve_and_lock(root)?;
    merge_source(&crates, target)
}

/// Resolve from the root directory and merge; returns the merged source.
pub fn build_package(root: &std::path::Path) -> Result<(), PmError> {
    let merged = build_source(root)?;
    aero_ir::check_source(&merged).map_err(|e| PmError::new(e.to_string()))
}

/// Collect the deduplicated `[link]` config (libs + lib paths) across every crate
/// in the resolved dependency tree.
fn collect_link_config(crates: &[CrateSource], target: &str) -> Result<(Vec<String>, Vec<String>), PmError> {
    let mut libs: Vec<String> = Vec::new();
    let mut lib_paths: Vec<String> = Vec::new();
    for cs in crates {
        let m = load_manifest(&cs.root)?;
        let mut push = |l: &String| {
            if !libs.contains(l) {
                libs.push(l.clone());
            }
        };
        for l in &m.link_libs {
            push(l);
        }
        // [link.windows] / [link.unix]：只按目标挑一组。
        let per_os = if target.contains("windows") {
            &m.link_libs_windows
        } else {
            &m.link_libs_unix
        };
        for l in per_os {
            push(l);
        }
        for p in &m.link_paths {
            // Relative lib_paths are resolved against the crate's own root, so a
            // dependency installed to `deps/<name>/` can declare `lib_paths = ["shim"]`
            // and still link correctly from any working directory.
            let resolved = resolve_link_path(&cs.root, p);
            if !lib_paths.contains(&resolved) {
                lib_paths.push(resolved);
            }
        }
    }
    Ok((libs, lib_paths))
}

/// Resolve a `[link].lib_paths` entry to an absolute path. Absolute entries are
/// passed through unchanged; relative entries are joined onto the crate root and
/// made absolute (against the current working directory) so `gcc -L` sees a path
/// that does not depend on where the user launched the build from.
fn resolve_link_path(crate_root: &Path, p: &str) -> String {
    let p_path = Path::new(p);
    let abs = if p_path.is_absolute() {
        p_path.to_path_buf()
    } else {
        let mut root = crate_root.to_path_buf();
        if !root.is_absolute() {
            if let Ok(cwd) = std::env::current_dir() {
                root = cwd.join(root);
            }
        }
        root.join(p_path)
    };
    // Normalize separators to '/' (gcc on Windows accepts forward slashes).
    abs.to_string_lossy().replace('\\', "/")
}

/// Build the package: resolve deps -> merge -> full compile check (LLVM IR + verify), no execution.
/// Compile the package to a standalone executable (AOT): resolve -> merge -> LLVM IR -> link.
pub fn compile_package(root: &std::path::Path, out_exe: &std::path::Path, target: &str) -> Result<(), PmError> {
    let crates = resolve_and_lock(root)?;
    let merged = merge_source(&crates, target)?;
    let (libs, lib_paths) = collect_link_config(&crates, target)?;
    aero_ir::aot::compile_to_exe_linked(&merged, out_exe, &libs, &lib_paths, aero_ir::aot::OptLevel::default(), target, &[], None)
        .map_err(|e| PmError::new(e.to_string()))
}

/// Link config (the `[link]` section) merges declarations from the root package and all deps.
pub fn run_package(root: &std::path::Path) -> Result<(), PmError> {
    let crates = resolve_and_lock(root)?;
    let target = aero_ir::aot::host_target_triple();
    let merged = merge_source(&crates, target)?;
    let (libs, lib_paths) = collect_link_config(&crates, target)?;
    if libs.is_empty() && lib_paths.is_empty() {
        // Pure package: run via the in-process JIT.
        return aero_ir::run_source(&merged).map_err(|e| PmError::new(e.to_string()));
    }
    // FFI package: the JIT cannot resolve external C library symbols (OpenSSL,
    // Winsock2, libcurl, ...) at runtime, so AOT-compile to an exe (same output
    // location as `aero build`) and run it as a child process instead.
    let root_manifest = load_manifest(root)?;
    let out_dir = root.join("target").join("aero");
    std::fs::create_dir_all(&out_dir).map_err(|e| {
        PmError::new(format!("cannot create output directory {}: {e}", out_dir.display()))
    })?;
    let exe = out_dir.join(format!("{}.exe", root_manifest.name));
    aero_ir::aot::compile_to_exe_linked(
        &merged,
        &exe,
        &libs,
        &lib_paths,
        aero_ir::aot::OptLevel::default(),
        aero_ir::aot::host_target_triple(),
        &[],
        None,
    )
    .map_err(|e| PmError::new(e.to_string()))?;
    let status = std::process::Command::new(&exe)
        .status()
        .map_err(|e| PmError::new(format!("failed to run {}: {e}", exe.display())))?;
    if !status.success() {
        return Err(PmError::new(format!(
            "program {} exited with {}",
            exe.display(),
            status
                .code()
                .map(|c| format!("code {c}"))
                .unwrap_or_else(|| "a signal".to_string())
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("aero_pm_build_{}_{}", std::process::id(), tag));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_pkg(dir: &std::path::Path, name: &str, deps: &[(&str, &str)]) {
        std::fs::create_dir_all(dir).unwrap();
        let mut toml = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n");
        if !deps.is_empty() {
            toml.push_str("\n[dependencies]\n");
            for (n, p) in deps {
                toml.push_str(&format!("{n} = {{ path = \"{p}\" }}\n"));
            }
        }
        std::fs::write(dir.join("Aero.toml"), toml).unwrap();
        std::fs::create_dir_all(&dir.join("src")).unwrap();
        if name.starts_with("lib") {
            std::fs::write(dir.join("src").join("lib.aero"), "fn lib_fn() -> i64 { return 1; }\n").unwrap();
        } else {
            std::fs::write(dir.join("src").join("main.aero"), "print(1);\n").unwrap();
        }
    }

    #[test]
    fn merge_picks_the_os_specific_library() {
        let d = tmpdir("per_os");
        write_pkg(&d.join("liba"), "liba", &[]);
        std::fs::write(
            d.join("liba").join("src").join("lib.windows.aero"),
            "fn from_windows() -> i64 { return 2; }\n",
        )
        .unwrap();
        write_pkg(&d.join("app"), "app", &[("liba", "../liba")]);

        let unix = build_source_for_target(&d.join("app"), "x86_64-unknown-linux-gnu").unwrap();
        assert!(unix.contains("lib_fn"), "{unix}");
        assert!(!unix.contains("from_windows"), "{unix}");

        let win = build_source_for_target(&d.join("app"), "x86_64-pc-windows-msvc").unwrap();
        assert!(win.contains("from_windows"), "{win}");
        assert!(!win.contains("lib_fn"), "{win}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn merge_orders_deps_before_root() {
        let d = tmpdir("merge");
        write_pkg(&d.join("liba"), "liba", &[]);
        write_pkg(&d.join("app"), "app", &[("liba", "../liba")]);
        let merged = build_source(&d.join("app")).unwrap();
        assert!(merged.contains("dependency library: liba"));
        assert!(merged.find("liba").unwrap() < merged.find("app").unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lib_with_top_level_stmt_rejected() {
        let d = tmpdir("badlib");
        write_pkg(&d.join("liba"), "liba", &[]);
        // Overwrite lib.aero with a top-level statement
        std::fs::write(
            d.join("liba").join("src").join("lib.aero"),
            "fn lib_fn() -> i64 { return 1; }\nprint(1);\n",
        )
        .unwrap();
        write_pkg(&d.join("app"), "app", &[("liba", "../liba")]);
        let err = build_source(&d.join("app")).unwrap_err();
        assert!(err.msg.contains("non-declaration statement"), "got: {}", err.msg);
        let _ = std::fs::remove_dir_all(&d);
    }
}
