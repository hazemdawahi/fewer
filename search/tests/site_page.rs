//! The website (site/index.html, site/style.css, site/app.js, site/calc.js, site/build.py, site/test.js,
//! site/data.json, .github/workflows/pages.yml): `python3 site/build.py --check` is green on this
//! tree (data.json, the page's generated parts and site/assets are what bench/results and assets/
//! give) and the page's tests (`node site/test.js`) pass. Each runs where python3 or node is found.
//! Anthropic's mark is on the page only in the name tags of the two inline hero pictures, each the
//! picture's own, and no style or script of the page names the tag or its mark.

use std::path::Path;
use std::process::Command;

/// The files this lane covers, by path (the page, its style, its script and arithmetic, its numbers, the workflow that publishes it).
const FILES: [&str; 6] = ["site/index.html", "site/style.css", "site/app.js", "site/calc.js", "site/data.json", ".github/workflows/pages.yml"];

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

/// The name tag on the page: in each inline hero picture (light l-, dark d-) exactly the picture's own
/// group, its ids prefixed and nothing else changed, the mark's path the one string cartoon_svg.rs holds
/// and nowhere else on the page; no style or script names the tag or its mark (nothing moves,
/// recolours, scales or hides it), and the page has no style of its own inline.
#[test]
fn site_page_name_tag_is_the_picture_s_own() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
    let rs = read("search/tests/cartoon_svg.rs");
    let quoted = |name: &str| {
        rs.split_once(&format!("const {name}: &str = \""))
            .and_then(|(_, r)| r.split_once('"'))
            .map(|(s, _)| s.to_string())
            .unwrap_or_else(|| panic!("cartoon_svg.rs holds {name}"))
    };
    let (mark, fill) = (quoted("MARK_D"), quoted("MARK_FILL"));
    assert_eq!(mark.chars().count(), 1499, "the mark's path as cartoon_svg.rs holds it");
    let page = read("site/index.html");
    assert_eq!(page.matches(mark.as_str()).count(), 2, "the mark's path: once in each inline hero picture, nowhere else");
    for (pre, pic) in [("l-", "assets/cartoon/hero-light.svg"), ("d-", "assets/cartoon/hero-dark.svg")] {
        let svg = read(pic);
        let start = svg.find("<g id=\"name-tag\">").unwrap_or_else(|| panic!("{pic}: no name tag"));
        let words = start + svg[start..].find("</text>").expect("the tag's words") + "</text>".len();
        let end = words + svg[words..].find("</g>").expect("the tag's group closes") + "</g>".len();
        let tag = svg[start..end].replace(" id=\"", &format!(" id=\"{pre}"));
        assert!(tag.contains(&format!("<path d=\"{mark}\" fill=\"{fill}\"/>")), "{pic}: the name tag holds the mark as Anthropic made it");
        assert!(page.contains(&tag), "{pic}: the page's name tag is not the picture's own, untouched");
    }
    for f in ["site/style.css", "site/app.js", "site/calc.js"] {
        let s = read(f);
        assert!(!s.contains("name-tag") && !s.contains("anthropic-mark"), "{f} names the name tag or its mark");
    }
    let s = page.find("<!--g:hero-->").expect("the page's inline hero");
    let e = s + page[s..].find("<!--/g-->").expect("the inline hero's end");
    let outside = format!("{}{}", &page[..s], &page[e..]);
    assert!(!outside.contains("name-tag") && !outside.contains("anthropic-mark"), "the page names the name tag outside its pictures");
    assert!(!page.contains("<style") && !outside.contains(" style=\""), "the page styles something inline");
}

#[test]
fn site_calculator_tests_pass() {
    if let Some((ok, said)) = run("node", &["site/test.js"]) {
        assert!(ok, "node site/test.js failed:\n{said}");
    }
}
