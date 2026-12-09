//! SlopCodeBench's count (bench/scb/count.py): each checkpoint's tokens from Claude Code's own chat
//! records, every assistant message id once; its own tests (bench/scb/count_test.py, on a made-up
//! run whose second checkpoint the harness undercounts) pass.

use std::path::Path;
use std::process::Command;

#[test]
fn scb_count_py_tests_pass() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("python3").args(["-W", "ignore", "bench/scb/count_test.py"]).current_dir(&root).output().expect("python3 runs");
    assert!(
        out.status.success(),
        "bench/scb/count_test.py failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
