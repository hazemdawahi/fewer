//! The cartoon's drawings (assets/cartoon/*.svg: the picture at the top of the README and the
//! website, and its characters) stand alone: each starts with an svg element, has a title,
//! and holds no script, no image element, no foreignObject, no event handler and no reference to
//! anything outside it (an http one besides the xmlns, an href not inside the file). Each file is
//! named here by its path, and every svg in the folder must be named.
//!
//! Claude Code is drawn as our own little terminal whose head is a glass dome with a goldfish for a
//! brain: the glass and its fish are part of the terminal's group, never a bowl standing beside it.
//! Anthropic's mark is shown only as a name tag, exactly as Anthropic made it: in every .svg under
//! assets/ and site/assets/ that holds an element with id anthropic-mark, that group's transform is
//! one translate and one scale with a single number, it holds the one path of the mark (its d as
//! MARK_D, character for character, fill #D97757) and nothing else, the words right after it are
//! Claude Code, the mark's path is nowhere else in the file, and the tag is not inside the character.

use std::fs;
use std::path::{Path, PathBuf};

const FILES: [&str; 4] = [
    "assets/cartoon/elephant.svg",
    "assets/cartoon/terminal.svg",
    "assets/cartoon/hero-light.svg",
    "assets/cartoon/hero-dark.svg",
];

/// The drawings that hold Claude Code: its glass head and its goldfish are inside its own group.
const WITH_CLAUDE_CODE: [&str; 3] = ["assets/cartoon/terminal.svg", "assets/cartoon/hero-light.svg", "assets/cartoon/hero-dark.svg"];

/// The one path of Claude's mark, as the file Claude Code 2.1.332 ships has it (viewBox 0 0 24 24).
const MARK_D: &str = "M4.709 15.955l4.72-2.647.08-.23-.08-.128H9.2l-.79-.048-2.698-.073-2.339-.097-2.266-.122-.571-.121L0 11.784l.055-.352.48-.321.686.06 1.52.103 2.278.158 1.652.097 2.449.255h.389l.055-.157-.134-.098-.103-.097-2.358-1.596-2.552-1.688-1.336-.972-.724-.491-.364-.462-.158-1.008.656-.722.881.06.225.061.893.686 1.908 1.476 2.491 1.833.365.304.145-.103.019-.073-.164-.274-1.355-2.446-1.446-2.49-.644-1.032-.17-.619a2.97 2.97 0 01-.104-.729L6.283.134 6.696 0l.996.134.42.364.62 1.414 1.002 2.229 1.555 3.03.456.898.243.832.091.255h.158V9.01l.128-1.706.237-2.095.23-2.695.08-.76.376-.91.747-.492.584.28.48.685-.067.444-.286 1.851-.559 2.903-.364 1.942h.212l.243-.242.985-1.306 1.652-2.064.73-.82.85-.904.547-.431h1.033l.76 1.129-.34 1.166-1.064 1.347-.881 1.142-1.264 1.7-.79 1.36.073.11.188-.02 2.856-.606 1.543-.28 1.841-.315.833.388.091.395-.328.807-1.969.486-2.309.462-3.439.813-.042.03.049.061 1.549.146.662.036h1.622l3.02.225.79.522.474.638-.079.485-1.215.62-1.64-.389-3.829-.91-1.312-.329h-.182v.11l1.093 1.068 2.006 1.81 2.509 2.33.127.578-.322.455-.34-.049-2.205-1.657-.851-.747-1.926-1.62h-.128v.17l.444.649 2.345 3.521.122 1.08-.17.353-.608.213-.668-.122-1.374-1.925-1.415-2.167-1.143-1.943-.14.08-.674 7.254-.316.37-.729.28-.607-.461-.322-.747.322-1.476.389-1.924.315-1.53.286-1.9.17-.632-.012-.042-.14.018-1.434 1.967-2.18 2.945-1.726 1.845-.414.164-.717-.37.067-.662.401-.589 2.388-3.036 1.44-1.882.93-1.086-.006-.158h-.055L4.132 18.56l-1.13.146-.487-.456.061-.746.231-.243 1.908-1.312-.006.006z";
const MARK_FILL: &str = "#D97757";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[test]
fn cartoon_svgs_stand_alone() {
    let root = root();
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

/// (start, end) of the g element whose id is ID: from its "<g" to just past its matching "</g>".
fn group_span(svg: &str, id: &str) -> Option<(usize, usize)> {
    let at = svg.find(&format!("id=\"{id}\""))?;
    let start = svg[..at].rfind('<')?;
    if !svg[start..].starts_with("<g ") {
        return None;
    }
    let mut depth = 0i32;
    let mut i = start;
    while let Some(off) = svg[i..].find('<') {
        let at = i + off;
        let end = at + svg[at..].find('>')? + 1;
        let tag = &svg[at..end];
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

#[test]
fn claude_code_s_glass_head_is_part_of_the_terminal() {
    let root = root();
    for f in WITH_CLAUDE_CODE {
        let svg = fs::read_to_string(root.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        let (s, e) = group_span(&svg, "terminal").unwrap_or_else(|| panic!("{f}: no g element with id terminal (Claude Code)"));
        for id in ["goldfish", "bowl", "water", "fish"] {
            let key = format!("id=\"{id}\"");
            let all: Vec<usize> = svg.match_indices(&key).map(|(i, _)| i).collect();
            assert!(!all.is_empty(), "{f}: no element with id {id}: Claude Code's head is a glass dome with a goldfish for a brain");
            for at in all {
                assert!(s < at && at < e, "{f}: the {id} stands outside the terminal: the glass is part of Claude Code's head, never a bowl beside it");
            }
        }
    }
}

fn svgs_under(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                svgs_under(&p, out);
            } else if p.extension().is_some_and(|x| x == "svg") {
                out.push(p);
            }
        }
    }
}

/// The name tag's pill leaves clear space past its words, as the mark has before them: "Claude Code" in
/// bold is 6.112 em wide in Arial's metrics (Helvetica's and Liberation Sans' are the same, San Francisco's
/// a little narrower), so the pill ends at least 12 units past the words, where 188 left about 2.
#[test]
fn name_tag_pill_has_room_past_its_words() {
    let num = |s: &str, attr: &str| -> f64 {
        let k = format!(" {attr}=\"");
        let i = s.find(&k).unwrap_or_else(|| panic!("no {attr}")) + k.len();
        s[i..i + s[i..].find('"').expect("a closing quote")].parse().expect("a number")
    };
    for f in ["assets/cartoon/hero-light.svg", "assets/cartoon/hero-dark.svg"] {
        let svg = fs::read_to_string(root().join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        let tag = &svg[svg.find("<g id=\"name-tag\">").unwrap_or_else(|| panic!("{f}: no name tag"))..];
        let (rect, text) = (&tag[tag.find("<rect").expect("the pill")..], &tag[tag.find("<text").expect("the words")..]);
        let clear = num(rect, "x") + num(rect, "width") - (num(text, "x") + 6.112 * num(text, "font-size"));
        assert!(clear >= 12.0, "{f}: the name tag's pill ends {clear:.1} units past its words, not 12 or more");
    }
}

fn is_number(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') && s.parse::<f64>().is_ok()
}

/// "translate(X Y) scale(K)": one translate and one uniform scale, K a single positive number.
fn is_translate_scale(t: &str) -> bool {
    let Some(rest) = t.strip_prefix("translate(") else { return false };
    let Some((xy, rest)) = rest.split_once(") scale(") else { return false };
    let Some(k) = rest.strip_suffix(')') else { return false };
    let xy: Vec<&str> = xy.split(' ').collect();
    xy.len() == 2 && xy.iter().all(|v| is_number(v)) && is_number(k) && k.parse::<f64>().is_ok_and(|k| k > 0.0)
}

#[test]
fn anthropic_mark_is_only_a_name_tag_as_anthropic_made_it() {
    assert_eq!(MARK_D.chars().count(), 1499, "the mark's path is the 1,499 characters Anthropic ships");
    let root = root();
    let mut files = Vec::new();
    svgs_under(&root.join("assets"), &mut files);
    svgs_under(&root.join("site/assets"), &mut files);
    assert!(!files.is_empty(), "the pictures under assets/ are there");
    for p in files {
        let f = p.display().to_string();
        let svg = fs::read_to_string(&p).unwrap_or_else(|e| panic!("{f}: {e}"));
        let tags = svg.matches("id=\"anthropic-mark\"").count();
        if tags == 0 {
            assert!(!svg.contains(MARK_D), "{f}: Anthropic's mark outside a name tag");
            continue;
        }
        assert_eq!(tags, 1, "{f}: one name tag, not {tags}");
        let (s, e) = group_span(&svg, "anthropic-mark").unwrap_or_else(|| panic!("{f}: anthropic-mark is not a g element"));
        let group = &svg[s..e];
        let open_end = group.find('>').expect("the group's tag closes") + 1;
        let open = &group[..open_end];
        let t = open.split_once("transform=\"").and_then(|(_, r)| r.split_once('"')).map(|(t, _)| t).unwrap_or_else(|| panic!("{f}: the mark's group has no transform"));
        assert!(is_translate_scale(t), "{f}: the mark's transform is one translate and one scale with a single number, not {t}");
        assert_eq!(open, format!("<g id=\"anthropic-mark\" transform=\"{t}\">"), "{f}: the mark's group has its id and its transform, nothing else");
        let inner = group[open_end..group.len() - "</g>".len()].trim();
        assert_eq!(inner, format!("<path d=\"{MARK_D}\" fill=\"{MARK_FILL}\"/>"), "{f}: the mark's group holds the one path, its d and its fill as Anthropic made them, nothing else");
        assert_eq!(svg.matches(MARK_D).count(), 1, "{f}: Anthropic's mark outside its name tag");
        let after = svg[e..].trim_start();
        assert!(after.starts_with("<text"), "{f}: the words stand right after the mark");
        let words = after.split_once('>').and_then(|(_, r)| r.split_once("</text>")).map(|(w, _)| w);
        assert_eq!(words, Some("Claude Code"), "{f}: the words beside the mark are Claude Code");
        if let Some((ts, te)) = group_span(&svg, "terminal") {
            assert!(!(ts < s && s < te), "{f}: the name tag is on or in the character");
        }
    }
}
