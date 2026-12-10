//! The benchmark's allowed tools (bench/bench.py: what a `-p` run may use without asking): its own
//! tests (bench/allow_test.py: Mac and Linux runs' rules byte for byte as before; on Windows the
//! PowerShell twin of each Bash rule on both sides, `fewer` on Fewer's) pass. No Claude Code runs.

use std::path::Path;
use std::process::Command;

#[test]
fn bench_allow_py_tests_pass() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("python3").args(["-W", "ignore", "bench/allow_test.py"]).current_dir(&root).output().expect("python3 runs");
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "bench/allow_test.py failed:\n{said}");
}
