//! The benchmark's scorer of M1 and M2's answers (bench/bench.py score_multi): its own tests
//! (bench/score_test.py: a run's answer that holds all seven facts is right, a range of labels
//! such as "(a) to (c)" starts no answer, and the labels that begin answers still split them)
//! pass. No Claude Code runs.

use std::path::Path;
use std::process::Command;

#[test]
fn bench_score_py_tests_pass() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("python3").args(["-W", "ignore", "bench/score_test.py"]).current_dir(&root).output().expect("python3 runs");
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "bench/score_test.py failed:\n{said}");
}
