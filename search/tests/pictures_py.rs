//! The benchmark's pictures and the README's numbers, by script (bench/pictures.py): its own
//! tests (bench/pictures_test.py, on a made-up results folder) pass, and `--check` is green on
//! this tree: every number in README.md between its <!--n:NAME--> marks and every picture drawn
//! from bench/results is what the committed results give.

use std::path::Path;
use std::process::Command;

fn python(args: &[&str]) -> (bool, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("python3").args(args).current_dir(&root).output().expect("python3 runs");
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[test]
fn pictures_py_tests_pass() {
    let (ok, said) = python(&["-W", "ignore", "bench/pictures_test.py"]);
    assert!(ok, "bench/pictures_test.py failed:\n{said}");
}

#[test]
fn pictures_py_check_is_green_on_this_tree() {
    let (ok, said) = python(&["bench/pictures.py", "--check"]);
    assert!(ok, "python3 bench/pictures.py --check differs from the results (run python3 bench/pictures.py):\n{said}");
}
