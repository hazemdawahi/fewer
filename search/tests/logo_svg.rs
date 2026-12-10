//! Fewer's logo (assets/logo-*.svg and plugin/icon.svg): the elephant holds up the one page.
//!
//! The page is a plain sheet, all four corners square (a rect), with a few lines on it and no
//! folded corner: an elephant with a folded page corner is another company's mark, and nothing of
//! any other company's mark is ever in Fewer's logo. The comments say where the eyes are: on the
//! elephant's head, never "on the page" (nor on a fish). The website's tab icon, the logo's one
//! use at 16 pixels, is the small form drawn for that size (assets/logo-small-light.svg), not the
//! full mark with its page.

use std::fs;
use std::path::Path;

/// The files that draw the full mark, the page in its trunk.
const MARKS: [&str; 5] = [
    "assets/logo-mark-light.svg",
    "assets/logo-mark-dark.svg",
    "assets/logo-light.svg",
    "assets/logo-dark.svg",
    "plugin/icon.svg",
];

/// The small forms, for 32 pixels and under.
const SMALL: [&str; 2] = ["assets/logo-small-light.svg", "assets/logo-small-dark.svg"];

fn read(f: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"))
}

/// The page's part of a mark file: from its comment to the trunk's.
fn page(f: &str, t: &str) -> String {
    let from = t.find("<!-- the one page").unwrap_or_else(|| panic!("{f}: no '<!-- the one page' comment"));
    let to = t[from..].find("<!-- trunk").unwrap_or_else(|| panic!("{f}: no '<!-- trunk' comment after the page")) + from;
    t[from..to].to_string()
}

#[test]
fn the_page_is_a_plain_sheet_with_no_folded_corner() {
    for f in MARKS {
        let t = read(f);
        let p = page(f, &t);
        assert!(!t.to_lowercase().contains("fold"), "{f}: says 'fold': the page has no folded corner");
        assert_eq!(p.matches("<rect ").count(), 1, "{f}: the page is one rect, its four corners square:\n{p}");
        assert!(p.contains("fill=\"#FFFFFF\""), "{f}: the sheet is white:\n{p}");
        for el in p.split('<').filter(|e| e.starts_with("path ")) {
            assert!(!el.contains("fill=\"#"), "{f}: a filled shape on the page besides the sheet (a corner?): <{el}");
            let d = el.split("d=\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or_else(|| panic!("{f}: a path with no d: <{el}"));
            assert!(d.chars().all(|c| "MH -.0123456789".contains(c)), "{f}: a line on the page that is not straight across: <{el}");
        }
        assert!(p.contains("stroke=\"#2DD4BF\""), "{f}: one line on the page is lit teal:\n{p}");
    }
}

#[test]
fn the_eyes_are_on_the_head_in_every_comment() {
    for f in MARKS.iter().chain(SMALL.iter()) {
        let t = read(f);
        let eyes: Vec<&str> = t.lines().filter(|l| l.contains("<!-- eyes")).collect();
        assert_eq!(eyes.len(), 1, "{f}: one comment for the eyes: {eyes:?}");
        assert!(!eyes[0].contains(" on the "), "{f}: the eyes are on the elephant's head: {}", eyes[0].trim());
    }
}

#[test]
fn the_sites_tab_icon_is_the_small_form() {
    let html = read("site/index.html");
    assert!(
        html.contains("<!--g:icon--><link rel=\"icon\" href=\"assets/logo-small-light.svg\" type=\"image/svg+xml\"><!--/g-->"),
        "site/index.html: the tab icon (16 pixels) is the small form, assets/logo-small-light.svg: {:?}",
        html.lines().find(|l| l.contains("rel=\"icon\""))
    );
    for f in SMALL {
        let t = read(f);
        assert!(!t.contains("<!-- the one page"), "{f}: the small form draws no page");
    }
}
