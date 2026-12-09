//! The cartoon's drawings (assets/cartoon/*.svg: the picture at the top of the README and the
//! website, and its three characters) stand alone: each starts with an svg element, has a title,
//! and holds no script, no image element, no foreignObject, no event handler and no reference to
//! anything outside it (an http one besides the xmlns, an href not inside the file). Each file is
//! named here by its path, and every svg in the folder must be named.

use std::fs;
use std::path::Path;

const FILES: [&str; 5] = [
    "assets/cartoon/elephant.svg",
    "assets/cartoon/goldfish.svg",
    "assets/cartoon/terminal.svg",
    "assets/cartoon/hero-light.svg",
    "assets/cartoon/hero-dark.svg",
];

#[test]
fn cartoon_svgs_stand_alone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found: Vec<String> = fs::read_dir(root.join("assets/cartoon"))
        .expect("assets/cartoon is there")
        .map(|e| e.expect("a folder entry").file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".svg"))
        .map(|n| format!("assets/cartoon/{n}"))
        .collect();
    found.sort();
    let mut named: Vec<String> = FILES.iter().map(|s| s.to_string()).collect();
    named.sort();
    assert_eq!(found, named, "every assets/cartoon/*.svg is named in this test, and every named one is there");
    for f in FILES {
        let svg = fs::read_to_string(root.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        let low = svg.to_lowercase();
        assert!(svg.trim_start().starts_with("<svg"), "{f}: does not start with an svg element");
        assert!(low.contains("<title"), "{f}: has no title");
        for bad in ["<script", "<image", "<foreignobject", "javascript:", "onload=", "onclick=", "onerror=", "@import", "url(http"] {
            assert!(!low.contains(bad), "{f}: holds {bad}");
        }
        let rest = low.replace("xmlns=\"http://www.w3.org/2000/svg\"", "");
        assert!(!rest.contains("http:") && !rest.contains("https:"), "{f}: refers to something on the web");
        for (i, _) in low.match_indices("href=\"") {
            assert!(low[i + 6..].starts_with('#'), "{f}: an href that is not inside the file");
        }
    }
}
