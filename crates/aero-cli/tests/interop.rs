//! CLI-level interoperability tests.
//!
//! These tests build real artifacts and then load or run them. They do not
//! inspect LLVM IR: `--shared` is called from C, `--cpp` is compiled with a C++
//! compiler, `--pyext` is imported by CPython, and `cov` runs the instrumented
//! executable. Missing host tools skip with a reason; `AERO_REQUIRE_INTEROP=1`
//! turns those skips into failures for CI.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let path = env::temp_dir().join(format!(
            "aero_interop_{}_{}_{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst),
            tag
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dir");
        }
        fs::write(&path, contents).expect("write temp file");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        if env::var("AERO_KEEP_TMP").ok().as_deref() == Some("1") {
            eprintln!("kept temp dir: {}", self.path.display());
            return;
        }
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn aero() -> Command {
    Command::new(env!("CARGO_BIN_EXE_aero"))
}

fn have(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn skip(case: &str, reason: &str) {
    let msg = format!("SKIP {case}: {reason}");
    if env::var("AERO_REQUIRE_INTEROP").ok().as_deref() == Some("1") {
        panic!("{msg}");
    }
    eprintln!("{msg}");
}

fn require_tool(tool: &str, case: &str) -> bool {
    if have(tool) {
        return true;
    }
    skip(case, &format!("`{tool}` not found on PATH"));
    false
}

fn c_compiler() -> &'static str {
    if cfg!(windows) { "gcc" } else { "cc" }
}

fn cxx_compiler() -> &'static str {
    if cfg!(windows) { "g++" } else { "c++" }
}

fn python() -> &'static str {
    if cfg!(windows) { "python" } else { "python3" }
}

fn shared_ext() -> &'static str {
    if cfg!(windows) {
        "dll"
    } else if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    }
}

fn pyext_ext() -> &'static str {
    if cfg!(windows) { "pyd" } else { "so" }
}

fn host_exe_name(stem: &str) -> String {
    if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    }
}

// aero always writes executables with a `.exe` suffix, including on Unix.
fn aero_exe_name(stem: &str) -> String {
    format!("{stem}.exe")
}

fn run(cmd: &mut Command) -> Output {
    cmd.output()
        .unwrap_or_else(|e| panic!("cannot run {cmd:?}: {e}"))
}

fn assert_success(out: &Output, what: &str) {
    assert!(
        out.status.success(),
        "{what} failed with {}\nstdout:\n{}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n")
}

fn build(dir: &Path, src: &Path, args: &[&str]) -> Output {
    let mut cmd = aero();
    cmd.arg("build").arg(src).args(args).current_dir(dir);
    run(&mut cmd)
}

const SHARED_SRC: &str = r#"
#[export]
fn add(a: i64, b: i64) -> i64 {
    return a + b;
}

#[export]
fn double(x: f64) -> f64 {
    return x * 2.0;
}

#[export]
fn is_even(n: i64) -> bool {
    if (n % 2 == 0) {
        return true;
    }
    return false;
}
"#;

const SHARED_CALLER: &str = r#"
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

extern int64_t add(int64_t a, int64_t b);
extern double double_(double x) __asm__("double");
extern bool is_even(int64_t n);

int main(void) {
    if (add(40, 2) != 42) return 1;
    if (double_(3.5) != 7.0) return 2;
    if (!is_even(10) || is_even(7)) return 3;
    puts("shared C: ALL PASS");
    return 0;
}
"#;

#[test]
fn shared_library_builds_and_runs_from_c() {
    let case = "shared_library_builds_and_runs_from_c";
    if !require_tool(c_compiler(), case) {
        return;
    }

    let dir = TempDir::new("shared");
    let src = dir.write("demo.aero", SHARED_SRC);
    let built = build(dir.path(), &src, &["--shared", "-O2"]);
    assert_success(&built, "aero build --shared");

    let lib = dir.path().join(format!("demo.{}", shared_ext()));
    assert!(lib.exists(), "missing {}", lib.display());

    let caller = dir.write("caller.c", SHARED_CALLER);
    let caller_exe = dir.path().join(host_exe_name("caller"));
    let mut cc = Command::new(c_compiler());
    cc.arg(&caller).arg(&lib).arg("-o").arg(&caller_exe);
    if !cfg!(windows) {
        cc.arg(format!("-Wl,-rpath,{}", dir.path().display()));
    }
    cc.current_dir(dir.path());
    let compiled = run(&mut cc);
    assert_success(&compiled, "compile C caller");

    let mut cmd = Command::new(&caller_exe);
    cmd.current_dir(dir.path());
    let out = run(&mut cmd);
    assert_success(&out, "run C caller");
    assert!(
        stdout(&out).contains("shared C: ALL PASS"),
        "unexpected caller output:\n{}",
        stdout(&out)
    );
}

const CPP_MAIN: &str = r#"
#include <cassert>
#include <cstdio>

#include "demo.hpp"

int main() {
    assert(add(40, 2) == 42);
    assert(double_(3.5) == 7.0);
    assert(is_even(10));
    assert(!is_even(7));
    std::puts("cpp: ALL PASS");
    return 0;
}
"#;

#[test]
fn cpp_binding_builds_and_runs_from_cpp() {
    let case = "cpp_binding_builds_and_runs_from_cpp";
    if !require_tool(cxx_compiler(), case) {
        return;
    }

    let dir = TempDir::new("cpp");
    let src = dir.write("demo.aero", SHARED_SRC);
    let built = build(dir.path(), &src, &["--cpp", "-O2"]);
    assert_success(&built, "aero build --cpp");

    let header = fs::read_to_string(dir.path().join("demo.hpp")).expect("read generated header");
    assert!(
        header.contains("int64_t add(int64_t a, int64_t b);"),
        "header is missing add:\n{header}"
    );
    assert!(
        header.contains("double double_(double x) asm(\"double\");"),
        "header is missing the keyword alias:\n{header}"
    );

    let lib = dir.path().join(format!("demo.{}", shared_ext()));
    assert!(lib.exists(), "missing {}", lib.display());

    let main = dir.write("main.cpp", CPP_MAIN);
    let prog = dir.path().join(host_exe_name("cpp_main"));
    let mut cxx = Command::new(cxx_compiler());
    cxx.arg(&main)
        .arg(&lib)
        .arg("-I")
        .arg(dir.path())
        .arg("-std=c++17")
        .arg("-o")
        .arg(&prog);
    if !cfg!(windows) {
        cxx.arg(format!("-Wl,-rpath,{}", dir.path().display()));
    }
    cxx.current_dir(dir.path());
    let compiled = run(&mut cxx);
    assert_success(&compiled, "compile C++ caller");

    let mut cmd = Command::new(&prog);
    cmd.current_dir(dir.path());
    let out = run(&mut cmd);
    assert_success(&out, "run C++ caller");
    assert!(
        stdout(&out).contains("cpp: ALL PASS"),
        "unexpected C++ output:\n{}",
        stdout(&out)
    );
}

#[test]
fn cpp_rejects_types_outside_the_v1_mapping() {
    let dir = TempDir::new("cpp_reject");
    let src = dir.write(
        "bad.aero",
        "#[export]\nfn takes_string(s: String) -> i64 { return s.len(); }\n",
    );
    let out = build(dir.path(), &src, &["--cpp"]);
    assert!(!out.status.success(), "unsupported type should fail");
    assert!(
        stderr(&out).contains("not supported by C++ bindgen v1"),
        "unexpected stderr:\n{}",
        stderr(&out)
    );
}

const PYEXT_SRC: &str = r#"
#[py_export]
fn add(a: i64, b: i64) -> i64 {
    return a + b;
}

#[py_export]
fn double(x: f64) -> f64 {
    return x * 2.0;
}

#[py_export]
fn is_even(n: i64) -> bool {
    if (n % 2 == 0) {
        return true;
    }
    return false;
}

#[py_export]
fn greet(name: str) -> str {
    return name;
}

#[py_export]
fn log_message(msg: str) {
    print(msg);
}

print("top-level should stay hidden\n");
"#;

#[test]
fn python_extension_imports_and_runs() {
    let case = "python_extension_imports_and_runs";
    if !require_tool(python(), case) {
        return;
    }

    let dir = TempDir::new("pyext");
    let src = dir.write("pyext_demo.aero", PYEXT_SRC);
    let built = build(dir.path(), &src, &["--pyext", "-O2"]);
    assert_success(&built, "aero build --pyext");

    let lib = dir.path().join(format!("pyext_demo.{}", pyext_ext()));
    assert!(lib.exists(), "missing {}", lib.display());

    dir.write(
        "check.py",
        r#"
import pyext_demo

assert pyext_demo.add(40, 2) == 42
assert pyext_demo.double(3.5) == 7.0
assert pyext_demo.is_even(4) is True
assert pyext_demo.is_even(7) is False
assert pyext_demo.greet("aero") == "aero"
assert pyext_demo.log_message("hi") is None
print("pyext: ALL PASS")
"#,
    );

    let mut cmd = Command::new(python());
    cmd.arg("check.py")
        .current_dir(dir.path())
        .env("PYTHONPATH", dir.path());
    let out = run(&mut cmd);
    assert_success(&out, "import and call pyext");
    assert!(
        stdout(&out).contains("pyext: ALL PASS"),
        "unexpected Python output:\n{}",
        stdout(&out)
    );
    assert!(
        !stdout(&out).contains("top-level should stay hidden"),
        "top-level statements ran on import:\n{}",
        stdout(&out)
    );
}

#[test]
fn python_extension_round_trips_bytes() {
    let case = "python_extension_round_trips_bytes";
    if !require_tool(python(), case) {
        return;
    }

    let dir = TempDir::new("pyext_bytes");
    let src = dir.write(
        "pyext_bytes.aero",
        r#"
#[py_export]
fn bytes_len(b: String) -> i64 {
    return b.len();
}

#[py_export]
fn bytes_echo(b: String) -> String {
    return b;
}

#[py_export]
fn bytes_reverse(b: String) -> String {
    let out = String::new();
    let n = b.len();
    let mut i = n - 1;
    while (i >= 0) {
        out.push(b.at(i));
        i = i - 1;
    }
    return out;
}
"#,
    );
    let built = build(dir.path(), &src, &["--pyext", "-O2"]);
    assert_success(&built, "aero build --pyext (bytes)");

    dir.write(
        "check.py",
        r#"
import pyext_bytes

assert pyext_bytes.bytes_len(b"hello") == 5
assert pyext_bytes.bytes_len(b"") == 0
assert pyext_bytes.bytes_echo(b"\x00\x01\x02") == b"\x00\x01\x02"
assert pyext_bytes.bytes_reverse(b"abc") == b"cba"
print("pyext bytes: ALL PASS")
"#,
    );

    let mut cmd = Command::new(python());
    cmd.arg("check.py")
        .current_dir(dir.path())
        .env("PYTHONPATH", dir.path());
    let out = run(&mut cmd);
    assert_success(&out, "import and call pyext bytes");
    assert!(
        stdout(&out).contains("pyext bytes: ALL PASS"),
        "unexpected Python output:\n{}",
        stdout(&out)
    );
}

#[test]
fn pyext_rejects_invalid_module_name() {
    let dir = TempDir::new("pyext_name");
    let src = dir.write(
        "demo.aero",
        "#[py_export]\nfn add(a: i64, b: i64) -> i64 { return a + b; }\n",
    );
    let out = build(dir.path(), &src, &["--pyext", "--py-module", "1bad"]);
    assert_eq!(out.status.code(), Some(2), "stderr:\n{}", stderr(&out));
    assert!(
        stderr(&out).contains("invalid Python module name"),
        "unexpected stderr:\n{}",
        stderr(&out)
    );
}

#[test]
fn coverage_report_counts_each_statement() {
    let dir = TempDir::new("cov");
    let src = dir.write("cov.aero", "let x = 1;\nprint(\"x=%lld\\n\", x);\n");
    let mut cmd = aero();
    cmd.arg("cov").arg(&src).current_dir(dir.path());
    let out = run(&mut cmd);
    assert_success(&out, "aero cov");
    assert!(
        stdout(&out).contains("2/2 statements covered (100.0%)"),
        "unexpected coverage report:\n{}",
        stdout(&out)
    );
}

#[test]
fn coverage_report_counts_same_line_statements() {
    let dir = TempDir::new("cov_same_line");
    let src = dir.write(
        "cov_same_line.aero",
        "let a = 1; let b = 2; print(\"%lld %lld\\n\", a, b);\n",
    );
    let mut cmd = aero();
    cmd.arg("cov").arg(&src).current_dir(dir.path());
    let out = run(&mut cmd);
    assert_success(&out, "aero cov");
    assert!(
        stdout(&out).contains("3/3 statements covered (100.0%)"),
        "unexpected coverage report:\n{}",
        stdout(&out)
    );
}

fn has_sqlite() -> bool {
    if !have(c_compiler()) {
        return false;
    }
    let dir = TempDir::new("sqlite_probe");
    let src = dir.write(
        "probe.c",
        "extern int sqlite3_libversion_number(void);\nint main(void) { return sqlite3_libversion_number() > 0 ? 0 : 1; }\n",
    );
    let exe = dir.path().join(host_exe_name("probe"));
    let mut cmd = Command::new(c_compiler());
    cmd.arg(&src).arg("-lsqlite3").arg("-o").arg(&exe);
    cmd.output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

#[test]
fn sqlite_ffi_package_builds_and_runs() {
    let case = "sqlite_ffi_package_builds_and_runs";
    if !require_tool(c_compiler(), case) {
        return;
    }
    if !has_sqlite() {
        skip(case, "`-lsqlite3` is not available");
        return;
    }

    let dir = TempDir::new("sqlite");
    let pkg = dir.path().join("sqlite_demo");
    fs::create_dir_all(pkg.join("src")).expect("create package");
    fs::write(
        pkg.join("Aero.toml"),
        "[package]\nname = \"sqlite_demo\"\nversion = \"0.1.0\"\n\n[link]\nlibs = [\"sqlite3\"]\n",
    )
    .expect("write manifest");
    fs::write(
        pkg.join("src/main.aero"),
        "extern \"C\" fn sqlite3_libversion_number() -> i32;\nprint(\"%lld\\n\", sqlite3_libversion_number());\n",
    )
    .expect("write source");

    let mut cmd = aero();
    cmd.arg("build").arg(".").current_dir(&pkg);
    let built = run(&mut cmd);
    assert_success(&built, "aero build sqlite package");

    let exe = pkg
        .join("target")
        .join("aero")
        .join(aero_exe_name("sqlite_demo"));
    assert!(exe.exists(), "missing {}", exe.display());
    let mut run_cmd = Command::new(&exe);
    run_cmd.current_dir(dir.path());
    let out = run(&mut run_cmd);
    assert_success(&out, "run sqlite package");
    let version: i64 = stdout(&out)
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("unexpected sqlite version output: {:?}", stdout(&out)));
    assert!(
        version > 3_000_000,
        "sqlite3_libversion_number returned {version}"
    );
}
