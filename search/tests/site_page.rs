//! The website (site/index.html, site/style.css, site/calc.js, site/build.py, site/test.js,
//! site/data.json, .github/workflows/pages.yml): `python3 site/build.py --check` is green on this
//! tree (data.json, the page's generated parts and site/assets are what bench/results and assets/
//! give) and the calculator's tests (`node site/test.js`) pass. Each runs where python3 or node is found.

use std::path::Path;
use std::process::Command;

/// The files this lane covers, by path (the page, its style, its numbers, the workflow that publishes it).
const FILES: [&str; 4] = ["site/index.html", "site/style.css", "site/data.json", ".github/workflows/pages.yml"];

#[test]
fn site_files_are_there() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for f in FILES {
        assert!(root.join(f).exists(), "{f} is missing");
    }
}

fn run(prog: &str, args: &[&str]) -> Option<(bool, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new(prog).args(args).current_dir(&root).output().ok()?;
    Some((out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))))
}

#[test]
fn site_build_check_is_green_on_this_tree() {
    if let Some((ok, said)) = run("python3", &["site/build.py", "--check"]) {
        assert!(ok, "python3 site/build.py --check: stale (run python3 bench/pictures.py):\n{said}");
    }
}

#[test]
fn site_calculator_tests_pass() {
    if let Some((ok, said)) = run("node", &["site/test.js"]) {
        assert!(ok, "node site/test.js failed:\n{said}");
    }
}
