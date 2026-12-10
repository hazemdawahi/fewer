//! The machine line and a message about a table alone (1.3; ahead.rs data_named_in, machine.rs):
//! `fewer hook ahead`, as Claude Code runs it for a person's message, on a made-up machine (a
//! PATH of one made-up folder outside the project, which the hook may look at in
//! bypassPermissions mode only).
//! - Bench T5's question (bench/bench.py's own text) about a made-up data/sales.csv gets the
//!   table's summary and no machine line: byte for byte what it gets with `machine_line = off`
//!   in Fewer's config. `fewer table`'s summary answers it in one reply, and the line was 267
//!   characters more in a job that is measured.
//! - So does every message about the table alone that does not surely order a change: the
//!   questions of the review of 2026-12-10, each with a word of change in another sense ("Add up
//!   the totals", "the percent change", a table named data/updates.csv), and the jobs Fewer
//!   cannot tell from a question by their words ("Write clean.py that loads ...", "Plot ... with
//!   matplotlib").
//! - A message that surely orders a change to the table ("Fix the dates in data/sales.csv: ...")
//!   gets the line after what is read ahead, and with `machine_line = off` the same text without
//!   it.
//! - `machine_line = tables`: every message that names the table gets the line, T5's too.
//! - A question that names a spreadsheet or a PDF (data by their first bytes) gets the line as
//!   before, alone or beside the table.
//! - In default mode, where no rule lets the hook look outside the project, nobody gets it. But
//!   for cargo's target folder in Claude Code's own folder for a session's files (/tmp/claude-UID),
//!   which the Read rules leave free to read: the made-up machine is there too, and the line comes
//!   as in bypassPermissions mode.
//!
//! Everything is made in the target folder's tmp/ (CARGO_TARGET_TMPDIR); the hook runs with an
//! environment built from nothing, its HOME, Claude Code's folder and Fewer's store made up there.
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");

/// How the machine line begins.
const MARK: &str = "fewer's hook looked at this machine as this message came in (it ran nothing): ";

/// The machine line on the made-up machine: no python3, one of the ten programs.
const LINE: &str = "fewer's hook looked at this machine as this message came in (it ran nothing): no python3 on the hook's PATH\nprograms on the hook's PATH: ffmpeg; not on it: pdftotext, pdfinfo, qpdf, tesseract, soffice, libreoffice, tshark, tcpdump, fc-list\n";

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// bench/bench.py's own text of the job `id` (its line `    "ID": "TEXT",`; a text with no
/// backslash or double quote in it, as T5's).
fn bench_job(id: &str) -> String {
    let b = fs::read_to_string(root().join("bench/bench.py")).unwrap();
    let lead = format!("    \"{id}\": \"");
    let line = b.lines().find(|l| l.starts_with(&lead)).unwrap_or_else(|| panic!("no job {id} in bench/bench.py"));
    let text = line[lead.len()..].strip_suffix("\",").unwrap();
    assert!(!text.contains('\\') && !text.contains('"'), "{text}");
    text.to_string()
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

fn put(p: &Path, bytes: &[u8]) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, bytes).unwrap();
}

/// `fewer hook ahead` for `prompt` in the project `t`/proj, in permission mode `mode`, with
/// Fewer's config `config` and the made-up machine's folder as the whole PATH: the context it
/// gives ("" for none).
fn ahead(t: &Path, config: &str, mode: &str, prompt: &str) -> String {
    put(&t.join("store/config"), config.as_bytes());
    let proj = t.join("proj");
    let input = format!(
        r#"{{"session_id":"s","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"UserPromptSubmit","permission_mode":"{mode}","prompt":"{}"}}"#,
        q(&proj.display().to_string()),
        q(prompt)
    );
    let mut c = Command::new(BIN)
        .args(["hook", "ahead"])
        .current_dir(&proj)
        .env_clear()
        // (a Claude Code session: the Read rules hold the hook to the project, perms.rs)
        .env("CLAUDECODE", "1")
        .env("FEWER_DEV", "1")
        .env("PATH", t.join("machine/bin"))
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

/// `text` with a line end at its end.
fn ended(text: &str) -> String {
    if text.ends_with('\n') { text.to_string() } else { format!("{text}\n") }
}

/// Whether `t` (as fs::canonicalize gives it) lies in Claude Code's own folder for a session's
/// files, /tmp/claude-UID (on macOS /private/tmp/claude-UID), for the user the made-up HOME in
/// it belongs to: the Read rules leave that folder free to read in every mode (perms.rs
/// load_files), so a made-up machine in it is one the hook may look at in default mode too.
/// Cargo's target folder is there when an agent builds in its scratch folder.
fn in_session_tmp(t: &Path) -> bool {
    let uid = fs::metadata(t.join("home")).unwrap().uid();
    ["/tmp", "/private/tmp"].iter().any(|tmp| t.starts_with(format!("{tmp}/claude-{uid}")))
}

#[test]
fn a_table_alone_gets_the_machine_line_only_for_a_sure_order_or_with_the_switch_and_an_office_file_as_before() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("machine-line-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("home/.claude")).unwrap();
    fs::create_dir_all(base.join("managed")).unwrap();
    let t = fs::canonicalize(&base).unwrap();
    // (a made-up sales table of 40 rows, a second table named with a word of change, a
    // spreadsheet and a PDF by their first bytes)
    let regions = ["east", "west", "north", "south"];
    let products = ["widget", "gadget", "sprocket"];
    let rows: String = (0..40).map(|i| format!("2026-03-{:02},{},{},{},{}.{:02}\n", i % 28 + 1, regions[i % 4], products[i % 3], i % 5 + 1, 10 + i * 3, (i * 7) % 100)).collect();
    put(&t.join("proj/data/sales.csv"), format!("date,region,product,units,amount\n{rows}").as_bytes());
    put(&t.join("proj/data/updates.csv"), b"date,row\n2026-03-02,1\n2026-03-03,7\n");
    put(&t.join("proj/data/book.xlsx"), b"PK\x03\x04\x14\0\x06\0\x08\0\0\0!\0");
    put(&t.join("proj/data/report.pdf"), b"%PDF-1.7\n\0x");
    put(&t.join("proj/notes.md"), b"# notes\n");
    // (the made-up machine, outside the project: one program of the ten, no python3)
    put(&t.join("machine/bin/ffmpeg"), b"");
    fs::set_permissions(t.join("machine/bin/ffmpeg"), fs::Permissions::from_mode(0o755)).unwrap();
    let (bypass, off, tables) = ("bypassPermissions", "machine_line = off\n", "machine_line = tables\n");

    // bench T5's question: the table, no machine line, byte for byte as with the switch off
    let t5 = bench_job("T5");
    assert!(t5.starts_with("In data/sales.csv, what is the total amount for each region") && t5.ends_with('?'), "{t5}");
    let got = ahead(&t, "", bypass, &t5);
    assert!(got.starts_with("fewer, before your first reply: what your message names") && got.contains(" table data/sales.csv") && got.contains("east"), "{got}");
    assert!(!got.contains(MARK) && !got.contains("python3"), "{got}");
    assert_eq!(got, ahead(&t, off, bypass, &t5));
    // (and what it gets in default mode, where the hook may not look at the machine)
    assert_eq!(got, ahead(&t, "", "default", &t5));

    // a table alone in a message that does not surely order a change: byte for byte as with the
    // switch off. The review's questions, each with a word of change in another sense (the first
    // is bench.py's own name for T5), then jobs Fewer cannot tell from a question by their words.
    // With `machine_line = tables` each gets the line after what is read ahead, and so does T5
    let unsure = [
        "Add up the totals in data/sales.csv",
        "Add up the amount for each region in data/sales.csv, to the cent, and tell me which product sold the most units in all.",
        "In data/sales.csv, what is the percent change in total amount between the east and the west region?",
        "How many rows of data/sales.csv were added on 2026-03-02?",
        "How many rows are in data/updates.csv?",
        "Write me the three largest amounts in data/sales.csv",
        "Write clean.py that loads data/sales.csv and saves the totals per region to out.csv",
        "Plot the monthly totals of data/sales.csv with matplotlib and save the chart as totals.png",
    ];
    for p in unsure {
        let plain = ahead(&t, off, bypass, p);
        assert!(plain.contains(" table data/") && !plain.contains(MARK), "{p}: {plain}");
        assert_eq!(ahead(&t, "", bypass, p), plain, "{p}");
        assert_eq!(ahead(&t, tables, bypass, p), format!("{}{LINE}", ended(&plain)), "{p}");
    }
    assert_eq!(ahead(&t, tables, bypass, &t5), format!("{}{LINE}", ended(&got)));

    // a message that surely orders a change to the same table: the line, after what is read
    // ahead; with the switch off the same text without it, and with `tables` nothing more
    let job = "Fix the dates in data/sales.csv: they must be ISO dates.";
    let plain = ahead(&t, off, bypass, job);
    assert!(plain.contains(" table data/sales.csv") && !plain.contains(MARK), "{plain}");
    assert_eq!(ahead(&t, "", bypass, job), format!("{}{LINE}", ended(&plain)));
    assert_eq!(ahead(&t, tables, bypass, job), format!("{}{LINE}", ended(&plain)));

    // a question that names a spreadsheet or a PDF, alone or beside the table: the line as before
    for p in ["What is the total of the amount column in data/book.xlsx?", "Summarize data/report.pdf", "In data/sales.csv and data/book.xlsx, what is the total amount for each region?", "Do the totals of data/report.pdf match data/sales.csv?"] {
        let plain = ahead(&t, off, bypass, p);
        assert!(!plain.is_empty() && !plain.contains(MARK), "{p}: {plain}");
        assert_eq!(ahead(&t, "", bypass, p), format!("{}{LINE}", ended(&plain)), "{p}");
    }

    // default mode, no Read rule: the machine's folder is outside the project, so no line for
    // anybody, as before, with the switch too. But where cargo's target folder lies in Claude
    // Code's own folder for a session's files, the made-up machine is in a folder the Read rules
    // leave free to read: there the line comes in default mode as in bypassPermissions mode
    let free = in_session_tmp(&t);
    for (config, p) in [("", job), ("", "Summarize data/report.pdf"), (tables, t5.as_str())] {
        let plain = ahead(&t, off, "default", p);
        assert!(!plain.is_empty() && !plain.contains(MARK), "{p}: {plain}");
        assert_eq!(ahead(&t, config, "default", p), if free { format!("{}{LINE}", ended(&plain)) } else { plain }, "{p}");
    }
    let _ = fs::remove_dir_all(&base);
}
