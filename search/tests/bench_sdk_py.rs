//! The benchmark's --sdk option (bench/bench.py: Claude Code started as a program starts it): its
//! own tests (bench/sdk_test.py: the arguments and input, the result read from the stream, the
//! option's parsing, the runs named apart in setup.json and the report) pass. No Claude Code runs.

use std::path::Path;
use std::process::Command;

#[test]
fn bench_sdk_py_tests_pass() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("python3").args(["-W", "ignore", "bench/sdk_test.py"]).current_dir(&root).output().expect("python3 runs");
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "bench/sdk_test.py failed:\n{said}");
}
