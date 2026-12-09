//! Read-ahead's card for a message that asks for a workflow (1.3; ahead.rs workflow_asked,
//! ondemand.rs WORKFLOW_AHEAD): `fewer hook ahead`, as Claude Code runs it for a person's message,
//! gives bench M2's job (bench/bench.py's own text) the card once, after what the job names; the
//! card alone to a message that asks for a workflow and names nothing; no card to a message that
//! only mentions one (GitHub's, a file); with `ahead = off` in Fewer's config nothing at all; with
//! `workflow_card = off` no card, the rest as without it.
//! The words checks/workflow_card_check.py looks for in a real Claude Code's first request (its
//! CARD_HEAD and CARD_END) are the card's.
//!
//! Everything is made in the target folder's tmp/ (CARGO_TARGET_TMPDIR); the hook runs with an
//! environment built from nothing, its HOME, Claude Code's folder and Fewer's store made up there.
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// bench/bench.py's own text of the job `id` (its line `    "ID": "TEXT",`; a text with no
/// backslash or double quote in it, as M2's).
fn bench_job(id: &str) -> String {
    let b = fs::read_to_string(root().join("bench/bench.py")).unwrap();
    let lead = format!("    \"{id}\": \"");
    let line = b.lines().find(|l| l.starts_with(&lead)).unwrap_or_else(|| panic!("no job {id} in bench/bench.py"));
    let text = line[lead.len()..].strip_suffix("\",").unwrap();
    assert!(!text.contains('\\') && !text.contains('"'), "{text}");
    text.to_string()
}

/// The words the check sets NAME to (its line `NAME = "words"`).
fn check_words(name: &str) -> String {
    let c = fs::read_to_string(root().join("search/checks/workflow_card_check.py")).unwrap();
    let lead = format!("{name} = \"");
    let line = c.lines().find(|l| l.starts_with(&lead)).unwrap_or_else(|| panic!("no {name} in the check"));
    line[lead.len()..].strip_suffix('"').unwrap().replace("\\'", "'")
}

/// A text as a JSON string's inside.
fn q(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// The JSON string after `"key":"` in `json`, as it reads.
fn str_of(json: &str, key: &str) -> String {
    let lead = format!("\"{key}\":\"");
    let rest = &json[json.find(&lead).unwrap_or_else(|| panic!("no {key} in {json}")) + lead.len()..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return out,
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.push(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or_else(|| panic!("\\u{hex} in {json}")));
                }
                Some(other) => out.push(other),
                None => break,
            },
            c => out.push(c),
        }
    }
    panic!("an open string in {json}")
}

fn put(p: &Path, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// `fewer hook ahead` for `prompt` in the project `t`/proj, with Fewer's config `config`: the
/// context it gives ("" for none).
fn ahead(t: &Path, config: &str, prompt: &str) -> String {
    put(&t.join("store/config"), config);
    let proj = t.join("proj");
    let input = format!(
        r#"{{"session_id":"s","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"UserPromptSubmit","permission_mode":"default","prompt":"{}"}}"#,
        q(&proj.display().to_string()),
        q(prompt)
    );
    let mut c = Command::new(BIN)
        .args(["hook", "ahead"])
        .current_dir(&proj)
        .env_clear()
        .env("FEWER_DEV", "1")
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", t.join("home"))
        .env("FEWER_CLAUDE_DIR", t.join("home/.claude"))
        .env("FEWER_HOME", t.join("store"))
        .env("FEWER_MANAGED_DIR", t.join("managed"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let o = c.wait_with_output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(o.status.success(), "{out}{}", String::from_utf8_lossy(&o.stderr));
    if out.trim().is_empty() { String::new() } else { str_of(&out, "additionalContext") }
}

#[test]
fn a_workflow_job_gets_the_card_once_and_no_other_message_or_ahead_off_does() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("workflow-card-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("home/.claude")).unwrap();
    fs::create_dir_all(base.join("managed")).unwrap();
    let t = fs::canonicalize(&base).unwrap();
    // (bench M2's twenty modules, together past one hook's room)
    for k in 1..=20 {
        let body: String = (0..30).map(|i| format!("def f{k}_{i}(a, b):\n    return a / b + {i}\n\n\n")).collect();
        put(&t.join(format!("proj/ledger/l{k:02}.py")), &format!("RATE = {k}\n\n\n{body}"));
    }
    put(&t.join("proj/.github/workflows/ci.yml"), "name: ci\non: push\n");
    let (head, end) = (check_words("CARD_HEAD"), check_words("CARD_END"));
    let m2 = bench_job("M2");
    assert!(m2.starts_with("Run one workflow (Claude Code's Workflow tool) of four agents"), "{m2}");
    // M2's job: what it names, then the card, once
    let got = ahead(&t, "", &m2);
    assert!(got.starts_with("fewer, before your first reply: what your message names") && got.contains("l20.py"), "{got}");
    assert!(got.matches(&head).count() == 1 && got.ends_with(&end) && got.find("l20.py") < got.find(&head), "{got}");
    assert!(got.len() < 10_000, "{} characters", got.len());
    // a workflow asked for, nothing named: the card alone
    let alone = ahead(&t, "", "Run one workflow of four agents, each on five files.");
    assert!(alone.starts_with(&head) && alone.ends_with(&end) && alone.len() < 1_200, "{alone}");
    // only mentioned: no card (what the message names, as before)
    for p in ["Read ledger/l01.py to ledger/l05.py and list each function that divides.", "Why does the GitHub workflow in .github/workflows/ci.yml fail?", "Run the CI workflow again and read ledger/l04.py", "Do not use a workflow; read ledger/l03.py and say its RATE."] {
        let got = ahead(&t, "", p);
        assert!(!got.contains(&head) && !got.contains(&end), "{p}: {got}");
    }
    assert!(ahead(&t, "", "Read ledger/l01.py to ledger/l05.py and list each function that divides.").contains("l05.py"));
    // ahead = off: nothing, card or not
    for p in [m2.as_str(), "Run one workflow of four agents, each on five files.", "Read ledger/l01.py to ledger/l05.py and list each function that divides."] {
        assert_eq!(ahead(&t, "ahead = off\n", p), "", "{p}");
    }
    // workflow_card = off: no card, what a message names as without the card (a message that
    // asks for no workflow: byte for byte what it gets with the card on)
    let plain = ahead(&t, "workflow_card = off\n", &m2);
    assert!(plain.starts_with("fewer, before your first reply: what your message names") && plain.contains("l20.py") && !plain.contains(&head) && !plain.contains(&end), "{plain}");
    assert_eq!(ahead(&t, "workflow_card = off\n", "Run one workflow of four agents, each on five files."), "");
    let p = "Read ledger/l01.py to ledger/l05.py and list each function that divides.";
    assert_eq!(ahead(&t, "workflow_card = off\n", p), ahead(&t, "", p));
    let _ = fs::remove_dir_all(&base);
}
