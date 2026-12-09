//! The cartoon's loop: assets/cartoon/loop.html (the 8 s animation, a pure function of the time
//! that ?t= asks for) stands alone, and assets/cartoon/make_gif.py, which takes one headless
//! Chrome screenshot per moment and joins them into assets/cartoon.gif with ffmpeg, runs. The
//! page holds no http(s) reference and no external file: every href and url() points inside it,
//! no src, link, import or request. make_gif.py --help runs without Chrome or ffmpeg.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn cartoon_loop_page_stands_alone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let f = "assets/cartoon/loop.html";
    let page = fs::read_to_string(root.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
    let low = page.to_lowercase();
    assert!(low.contains("<svg") && low.contains("<title"), "{f}: the drawing and its title are in the page");
    assert!(low.contains("urlsearchparams") && low.contains("get('t')"), "{f}: draws the moment ?t= asks for");
    assert!(!low.contains("http:") && !low.contains("https:"), "{f}: refers to something on the web");
    for bad in ["src=", "<link", "<img", "<iframe", "<image", "<object", "<embed", "<foreignobject", "@import", "import(", "fetch(", "xmlhttprequest", "websocket", "eventsource", "sendbeacon", "file:"] {
        assert!(!low.contains(bad), "{f}: holds {bad}");
    }
    for key in ["href=\"", "url("] {
        for (i, _) in low.match_indices(key) {
            assert!(low[i + key.len()..].starts_with('#'), "{f}: a {key} that is not inside the page");
        }
    }
    assert!(root.join("assets/cartoon.gif").is_file(), "assets/cartoon.gif is there");
}

#[test]
fn cartoon_make_gif_help_runs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("python3").args(["assets/cartoon/make_gif.py", "--help"]).current_dir(&root).output().expect("python3 runs");
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "make_gif.py --help failed:\n{said}");
    assert!(said.contains("--work") && said.contains("--mp4"), "make_gif.py --help names its options:\n{said}");
}
