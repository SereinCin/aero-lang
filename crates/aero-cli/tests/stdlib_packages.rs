//! core/ 下的生态包测试：真的把它们编译出来跑一遍，而不是只过 `aero check`。
//!
//! 每个包的 `tests/` 目录本身就是一个依赖该包的 Aero 小程序，这里调用
//! `aero build .` 再执行产物。走 AOT 而不是 JIT，是因为 JIT 与 AOT 解析
//! 外部符号的方式不一样，AOT 更接近用户实际使用（也覆盖链接参数）。

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

/// 在 `core/<pkg>/tests` 里 `aero build .`，再跑 `target/aero/<exe_name>`。
/// 返回 (是否成功, 完整的构建与运行输出)。
fn build_and_run(pkg: &str, exe_name: &str, envs: &[(&str, String)]) -> (bool, String) {
    let dir = repo_root().join("core").join(pkg).join("tests");
    let aero = env!("CARGO_BIN_EXE_aero");
    let build = Command::new(aero)
        .current_dir(&dir)
        .args(["build", "."])
        .output()
        .unwrap_or_else(|e| panic!("cannot start {}: {e}", aero));
    let mut text = format!(
        "[build {}]\n{}{}",
        dir.display(),
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    if !build.status.success() {
        return (false, text);
    }
    let exe = dir.join("target").join("aero").join(exe_name);
    let mut cmd = Command::new(&exe);
    // 包的测试可能读相对路径的夹具（aero-io 就是），运行目录和 `aero run .`
    // 保持一致，都在 core/<pkg>/tests。
    cmd.current_dir(&dir);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let run = cmd
        .output()
        .unwrap_or_else(|e| panic!("cannot run {}: {e}", exe.display()));
    text.push_str(&format!(
        "[run {}]\n{}{}",
        exe.display(),
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    ));
    (run.status.success(), text)
}

/// 启动测试目录里的 server.py，返回进程和实际端口。找得到 python 才会启动。
fn spawn_test_server(dir: &Path) -> Option<(Child, u16)> {
    for py in ["python3", "python"] {
        let child = Command::new(py)
            .current_dir(dir)
            .args(["server.py", "0"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let mut child = match child {
            Ok(c) => c,
            Err(_) => continue,
        };
        let stdout = child.stdout.take().expect("server stdout is piped");
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        if reader.read_line(&mut line).is_ok() {
            if let Some(port) = line.trim().strip_prefix("PORT=") {
                if let Ok(port) = port.parse::<u16>() {
                    return Some((child, port));
                }
            }
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    None
}

#[test]
fn aero_json_package_tests_pass() {
    let (ok, text) = build_and_run("aero-json", "aero-json-tests.exe", &[]);
    assert!(ok, "aero-json tests failed:\n{text}");
    assert!(text.contains("aero-json tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_csv_package_tests_pass() {
    let (ok, text) = build_and_run("aero-csv", "aero-csv-tests.exe", &[]);
    assert!(ok, "aero-csv tests failed:\n{text}");
    assert!(text.contains("aero-csv tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_toml_package_tests_pass() {
    let (ok, text) = build_and_run("aero-toml", "aero-toml-tests.exe", &[]);
    assert!(ok, "aero-toml tests failed:\n{text}");
    assert!(text.contains("aero-toml tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_regex_package_tests_pass() {
    // Windows 上没有 POSIX 的 regcomp/regexec，这个包暂时用不了。1.2.8 再补。
    // 这里明确跳过并说明原因，不是默默绿掉。
    if cfg!(windows) {
        eprintln!("SKIP aero-regex: Windows 没有 POSIX regex.h（regcomp/regexec），1.2.8 再补");
        return;
    }
    let (ok, text) = build_and_run("aero-regex", "aero-regex-tests.exe", &[]);
    assert!(ok, "aero-regex tests failed:\n{text}");
    assert!(text.contains("aero-regex tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_collections_package_tests_pass() {
    let (ok, text) = build_and_run("aero-collections", "aero-collections-tests.exe", &[]);
    assert!(ok, "aero-collections tests failed:\n{text}");
    assert!(text.contains("aero-collections tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_crypto_package_tests_pass() {
    let (ok, text) = build_and_run("aero-crypto", "aero-crypto-tests.exe", &[]);
    assert!(ok, "aero-crypto tests failed:\n{text}");
    assert!(text.contains("aero-crypto tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_io_package_tests_pass() {
    let (ok, text) = build_and_run("aero-io", "aero-io-tests.exe", &[]);
    assert!(ok, "aero-io tests failed:\n{text}");
    assert!(text.contains("aero-io tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_logger_package_tests_pass() {
    let (ok, text) = build_and_run("aero-logger", "aero-logger-tests.exe", &[]);
    assert!(ok, "aero-logger tests failed:\n{text}");
    // 这个包只写 stdout，格式化对不对只能看输出
    for want in [
        "[ERROR] boom",
        "[WARN]  disk almost full",
        "[INFO]  started",
        "[DEBUG] x = 1",
        "[ERROR] failed: %s and %d",
        "[CUSTOM] hello",
        "  host: 127.0.0.1",
        "  startup",
    ] {
        assert!(text.contains(want), "missing log line [{want}]:\n{text}");
    }
    assert!(text.contains("aero-logger tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_time_package_tests_pass() {
    let (ok, text) = build_and_run("aero-time", "aero-time-tests.exe", &[]);
    assert!(ok, "aero-time tests failed:\n{text}");
    assert!(text.contains("aero-time tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_test_package_tests_pass() {
    let (ok, text) = build_and_run("aero-test", "aero-test-tests.exe", &[]);
    assert!(ok, "aero-test tests failed:\n{text}");
    // 断言函数不中止进程，PASS / FAIL 都得真的打出来
    for want in [
        "PASS: true is true",
        "FAIL: false should fail",
        "FAIL: i64 mismatch (got 1, expected 2)",
        "FAIL: str mismatch (got 'aero', expected 'aera')",
        "ALL TESTS PASSED",
        "SOME TESTS FAILED",
    ] {
        assert!(text.contains(want), "missing assert line [{want}]:\n{text}");
    }
    assert!(text.contains("aero-test tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_http_package_tests_pass() {
    let dir = repo_root().join("core").join("aero-http").join("tests");
    let Some((mut server, port)) = spawn_test_server(&dir) else {
        eprintln!(
            "skipping aero-http package tests: no python3/python on PATH; \
             start {:?} by hand and run the package manually",
            dir.join("server.py")
        );
        return;
    };
    let (ok, text) = build_and_run(
        "aero-http",
        "aero-http-tests.exe",
        &[("AERO_HTTP_TEST_PORT", port.to_string())],
    );
    let _ = server.kill();
    let _ = server.wait();
    assert!(ok, "aero-http tests failed:\n{text}");
    assert!(text.contains("aero-http tests passed"), "missing pass line:\n{text}");
}

#[test]
fn aero_net_package_tests_pass() {
    let dir = repo_root().join("core").join("aero-net").join("tests");
    let Some((mut server, port)) = spawn_test_server(&dir) else {
        eprintln!(
            "skipping aero-net package tests: no python3/python on PATH; \
             start {:?} by hand and run the package manually",
            dir.join("server.py")
        );
        return;
    };
    let (ok, text) = build_and_run(
        "aero-net",
        "aero-net-tests.exe",
        &[("AERO_NET_TEST_PORT", port.to_string())],
    );
    let _ = server.kill();
    let _ = server.wait();
    assert!(ok, "aero-net tests failed:\n{text}");
    assert!(text.contains("aero-net tests passed"), "missing pass line:\n{text}");
}
