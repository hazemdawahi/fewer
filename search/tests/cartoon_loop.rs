//! The cartoon's loop: assets/cartoon/loop.html (the 8 s animation, a pure function of the time
//! that ?t= asks for) stands alone, and assets/cartoon/make_gif.py, which takes one headless
//! Chrome screenshot per moment and joins them into assets/cartoon.gif with ffmpeg, runs. The
//! page holds no http(s) reference and no external file: every href and url() points inside it,
//! no src, link, import or request. make_gif.py --help runs without Chrome or ffmpeg.
//!
//! Its cast is drawn from assets/cartoon/hero-light.svg, the one source: every part named in
//! HERO_PARTS is in the page once and reads as it does in the picture (the script only moves,
//! hides or reshapes them while it plays). Claude Code is the little terminal whose glass head
//! holds a goldfish for a brain: the page's one element with id bowl is inside the terminal's
//! group, and the script makes no element, sets no id, moves nothing out of its group and no
//! `use` copies the glass, so no bowl stands beside it at any moment. The name tag (Anthropic's
//! mark beside the words Claude Code) stands still from the first frame to the last: it is the
//! hero's group as it is, a child of the drawing itself (in no group the script moves), drawn
//! last (nothing covers it), inside the picture (nothing crops it), with no transform; the
//! script never names it, its mark or the drawing, and the page has no CSS or SVG animation and
//! no style that reaches it, so its transform is the same at t=0, 4 and 8 and at every moment.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The parts of hero-light.svg the loop draws, by their ids: Claude Code (its arms, window, glass
/// head with the goldfish, title bar and face), the question mark, the name tag and the elephant.
const HERO_PARTS: [&str; 33] = [
    "skull", "spark", "arm-left", "arm-right", "window", "bowl", "water", "folds", "bubbles", "fish", "glint", "glass-edge",
    "title-bar", "dots", "screen", "prompt", "term-eye-left", "term-eye-right", "term-mouth", "question", "name-tag",
    "legs", "body", "toes", "ear-left", "ear-right", "head", "tusks", "cheeks", "mouth", "brows", "eye-left", "eye-right",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(f: &str) -> String {
    fs::read_to_string(root().join(f)).unwrap_or_else(|e| panic!("{f}: {e}"))
}

/// (start, end) of the g element whose id is ID: from its "<g" to just past its matching "</g>".
fn group_span(doc: &str, id: &str) -> Option<(usize, usize)> {
    let at = doc.find(&format!("id=\"{id}\""))?;
    let start = doc[..at].rfind('<')?;
    if !doc[start..].starts_with("<g ") {
        return None;
    }
    let mut depth = 0i32;
    let mut i = start;
    while let Some(off) = doc[i..].find('<') {
        let at = i + off;
        let end = at + doc[at..].find('>')? + 1;
        let tag = &doc[at..end];
        if tag == "</g>" {
            depth -= 1;
            if depth == 0 {
                return Some((start, end));
            }
        } else if (tag.starts_with("<g ") || tag == "<g>") && !tag.ends_with("/>") {
            depth += 1;
        }
        i = end;
    }
    None
}

/// The element whose id is ID, whole: a g with all it holds, a closed tag, or up to its end tag.
fn element(doc: &str, id: &str) -> Option<String> {
    let at = doc.find(&format!("id=\"{id}\""))?;
    let start = doc[..at].rfind('<')?;
    if doc[start..].starts_with("<g ") {
        let (s, e) = group_span(doc, id)?;
        return Some(doc[s..e].to_string());
    }
    let open_end = start + doc[start..].find('>')? + 1;
    if doc[..open_end].ends_with("/>") {
        return Some(doc[start..open_end].to_string());
    }
    let name: String = doc[start + 1..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
    let close = format!("</{name}>");
    let end = open_end + doc[open_end..].find(&close)? + close.len();
    Some(doc[start..end].to_string())
}

/// The same drawing whatever its indentation: runs of white space as one, none between tags.
fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").replace("> <", "><")
}

fn script(page: &str) -> String {
    let s = page.find("<script>").expect("the page has its script") + "<script>".len();
    let e = page[s..].find("</script>").expect("the script ends") + s;
    page[s..e].to_string()
}

#[test]
fn cartoon_loop_page_stands_alone() {
    let root = root();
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
fn cartoon_loop_is_drawn_from_the_hero_picture() {
    let hero = read("assets/cartoon/hero-light.svg");
    let page = read("assets/cartoon/loop.html");
    for id in HERO_PARTS {
        let key = format!("id=\"{id}\"");
        assert_eq!(page.matches(&key).count(), 1, "loop.html: the part {id} is there once");
        let h = element(&hero, id).unwrap_or_else(|| panic!("hero-light.svg has no part {id}"));
        let l = element(&page, id).unwrap_or_else(|| panic!("loop.html has no part {id}"));
        assert_eq!(norm(&l), norm(&h), "loop.html: the part {id} is not drawn as hero-light.svg draws it (the picture is the one source)");
    }
}

#[test]
fn cartoon_loop_keeps_the_goldfish_in_the_terminal_s_head() {
    let page = read("assets/cartoon/loop.html");
    let (s, e) = group_span(&page, "terminal").expect("loop.html: no g element with id terminal (Claude Code)");
    for id in ["goldfish", "bowl", "water", "fish"] {
        let key = format!("id=\"{id}\"");
        let all: Vec<usize> = page.match_indices(&key).map(|(i, _)| i).collect();
        assert_eq!(all.len(), 1, "loop.html: one element with id {id}, not {}", all.len());
        assert!(s < all[0] && all[0] < e, "loop.html: the {id} stands outside the terminal: the glass is Claude Code's head, never a bowl beside it");
    }
    for (i, _) in page.match_indices("href=\"#") {
        let target: String = page[i + 7..].chars().take_while(|c| *c != '"').collect();
        assert!(["sheet", "page", "spark"].contains(&target.as_str()), "loop.html: a use of #{target}: only the papers and the spark are drawn twice");
    }
    let js = script(&page).to_lowercase();
    assert!(!js.contains("'bowl'") && !js.contains("'goldfish'") && !js.contains("'terminal').append"), "loop.html: the script handles the glass head itself");
    for bad in ["createelement", "innerhtml", "outerhtml", "insertadjacent", "insertbefore", "replacechild", "replacewith", ".before(", ".after(", ".prepend(", ".append(", "setattribute('id'", ".id =", ".id="] {
        assert!(!js.contains(bad), "loop.html: the script makes or names an element ({bad})");
    }
    for (i, _) in js.match_indices("appendchild(") {
        let before = &js[..i];
        let into = ["papersg.", "$('tr-bo').", "$('tr-bi')."].into_iter().find(|p| before.ends_with(p));
        assert!(into.is_some(), "loop.html: the script moves an element somewhere other than the papers or the trunk's bulges");
        assert!(js[i..].split(')').next().is_some_and(|a| a.contains("clonenode(")), "loop.html: appendChild takes only a copy");
    }
    for id in ["papers", "tr-bo", "tr-bi"] {
        let (gs, ge) = group_span(&page, id).unwrap_or_else(|| panic!("loop.html: no group {id}"));
        let inner = &page[gs + page[gs..].find('>').unwrap() + 1..ge];
        assert!(!inner.contains("id="), "loop.html: the script copies what {id} holds, so it holds no id");
    }
}

#[test]
fn cartoon_loop_name_tag_stands_still() {
    let hero = read("assets/cartoon/hero-light.svg");
    let page = read("assets/cartoon/loop.html");
    let (s, e) = group_span(&page, "name-tag").expect("loop.html: no g element with id name-tag");
    assert!(page[s..].starts_with("<g id=\"name-tag\">"), "loop.html: the name tag's group has its id and nothing else: no transform, no style");
    assert_eq!(norm(&page[s..e]), norm(&element(&hero, "name-tag").expect("hero-light.svg has its name tag")), "loop.html: the name tag is hero-light.svg's, as it is");
    // a child of the drawing itself, in no group the script moves, and the last thing drawn
    let svg = page.find("<svg id=\"scene\"").expect("loop.html: the drawing is the svg with id scene");
    let mut depth = 0i32;
    let mut i = svg;
    while let Some(off) = page[i..s].find('<') {
        let at = i + off;
        let end = at + page[at..].find('>').unwrap() + 1;
        let tag = &page[at..end];
        if tag == "</g>" || tag == "</defs>" {
            depth -= 1;
        } else if (tag.starts_with("<g ") || tag == "<g>" || tag == "<defs>") && !tag.ends_with("/>") {
            depth += 1;
        }
        i = end;
    }
    assert_eq!(depth, 0, "loop.html: the name tag is inside another group: it moves with it");
    assert!(page[e..].trim_start().starts_with("</svg>"), "loop.html: the name tag is drawn last, so nothing covers it");
    // inside the picture: its pill within the viewBox 0 0 800 450
    assert!(page[svg..].starts_with("<svg id=\"scene\" viewBox=\"0 0 800 450\""), "loop.html: the drawing's viewBox is 0 0 800 450");
    let rect = &page[s..e][page[s..e].find("<rect").expect("the tag's pill")..];
    let num = |k: &str| -> f64 { rect.split_once(&format!(" {k}=\"")).and_then(|(_, r)| r.split_once('"')).and_then(|(v, _)| v.parse().ok()).unwrap_or_else(|| panic!("the pill's {k}")) };
    let (x, y, w, h) = (num("x"), num("y"), num("width"), num("height"));
    assert!(x >= 0.0 && y >= 0.0 && x + w <= 800.0 && y + h <= 450.0, "loop.html: the name tag is cropped");
    assert_eq!(page.matches("M4.709 15.955l4.72-2.647").count(), 1, "loop.html: Anthropic's mark outside its name tag");
    // nothing moves it: the script never names it, its mark or the drawing, nor walks the page to it
    let js = script(&page).to_lowercase();
    for bad in ["name-tag", "anthropic-mark", "'scene'", "queryselector", "getelementsby", "parentnode", "parentelement", "lastelementchild", "lastchild", "nextsibling", "nextelementsibling", "previoussibling", "documentelement", "document.body", ".animate(", "style"] {
        assert!(!js.contains(bad), "loop.html: the script holds {bad}");
    }
    let low = page.to_lowercase();
    for bad in ["<animate", "<set", "@keyframes", "animation:", "animation-", "transition", "transform:", "#name-tag", "#anthropic-mark"] {
        assert!(!low.contains(bad), "loop.html: the page animates or styles something with {bad}");
    }
    let css = &low[low.find("<style>").expect("the page's style") + 7..low.find("</style>").expect("the style ends")];
    let selectors: Vec<&str> = css.split('}').filter_map(|r| r.split_once('{')).map(|(sel, _)| sel.trim()).collect();
    assert_eq!(selectors, ["html,body", "svg", ".word", ".say"], "loop.html: the style reaches only the page, the drawing and the cartoon's own words");
}

#[test]
fn cartoon_make_gif_help_runs() {
    let root = root();
    let out = Command::new("python3").args(["assets/cartoon/make_gif.py", "--help"]).current_dir(&root).output().expect("python3 runs");
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "make_gif.py --help failed:\n{said}");
    assert!(said.contains("--work") && said.contains("--mp4"), "make_gif.py --help names its options:\n{said}");
}
