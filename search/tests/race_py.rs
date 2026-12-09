//! The race video's script (bench/race/race.py: a replay of two measured benchmark runs of one
//! job, drawn side by side in one terminal; bench/race/race.tape records it with VHS): its own
//! tests (bench/race/race_test.py, on a made-up results folder) pass, and its GIF
//! (assets/race.gif, made from the video by the command in race.tape) is there and at most 2.5 MB.
//! No VHS runs here.

use std::path::Path;
use std::process::Command;

#[test]
fn race_py_tests_pass() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("python3").args(["-W", "ignore", "bench/race/race_test.py"]).current_dir(&root).output().expect("python3 runs");
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "bench/race/race_test.py failed:\n{said}");
}

#[test]
fn race_tape_records_race_py() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("python3").args(["bench/race/race.py", "--help"]).current_dir(&root).output().expect("python3 runs");
    assert!(out.status.success(), "python3 bench/race/race.py --help failed");
    let tape = std::fs::read_to_string(root.join("bench/race/race.tape")).expect("bench/race/race.tape is there");
    assert!(tape.contains("\"python3 bench/race/race.py "), "bench/race/race.tape does not type race.py");
}

#[test]
fn race_gif_is_there_and_small() {
    let gif = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/race.gif");
    let len = std::fs::metadata(&gif).expect("assets/race.gif is there").len();
    assert!(len <= 2_500_000, "assets/race.gif is {len} bytes: at most 2.5 MB");
}
