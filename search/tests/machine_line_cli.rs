//! The machine line and a question about a table (1.3; ahead.rs data_named, machine.rs): `fewer
//! hook ahead`, as Claude Code runs it for a person's message, on a made-up machine (a PATH of
//! one made-up folder outside the project, which the hook may look at in bypassPermissions mode
//! only).
//! - Bench T5's question (bench/bench.py's own text) about a made-up data/sales.csv gets the
//!   table's summary and no machine line: byte for byte what it gets with `machine_line = off`
//!   in Fewer's config. `fewer table`'s summary answers it in one reply, and the line was 267
//!   characters more in a job that is measured.
//! - A job that writes a program on the same table gets the line after what is read ahead, and
//!   with `machine_line = off` the same text without it.
//! - A question that names a spreadsheet or a PDF (data by their first bytes) gets the line as
//!   before, alone or beside the table.
//! - In default mode, where no rule lets the hook look outside the project, nobody gets it.
//!
//! Everything is made in the target folder's tmp/ (CARGO_TARGET_TMPDIR); the hook runs with an
//! environment built from nothing, its HOME, Claude Code's folder and Fewer's store made up there.
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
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

#[test]
fn a_question_about_a_table_gets_no_machine_line_and_a_job_on_it_or_an_office_file_does() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("machine-line-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("home/.claude")).unwrap();
    fs::create_dir_all(base.join("managed")).unwrap();
    let t = fs::canonicalize(&base).unwrap();
    // (a made-up sales table of 40 rows, a spreadsheet and a PDF by their first bytes)
    let regions = ["east", "west", "north", "south"];
    let products = ["widget", "gadget", "sprocket"];
    let rows: String = (0..40).map(|i| format!("2026-03-{:02},{},{},{},{}.{:02}\n", i % 28 + 1, regions[i % 4], products[i % 3], i % 5 + 1, 10 + i * 3, (i * 7) % 100)).collect();
    put(&t.join("proj/data/sales.csv"), format!("date,region,product,units,amount\n{rows}").as_bytes());
    put(&t.join("proj/data/book.xlsx"), b"PK\x03\x04\x14\0\x06\0\x08\0\0\0!\0");
    put(&t.join("proj/data/report.pdf"), b"%PDF-1.7\n\0x");
    put(&t.join("proj/notes.md"), b"# notes\n");
    // (the made-up machine, outside the project: one program of the ten, no python3)
    put(&t.join("machine/bin/ffmpeg"), b"");
    fs::set_permissions(t.join("machine/bin/ffmpeg"), fs::Permissions::from_mode(0o755)).unwrap();
    let (bypass, off) = ("bypassPermissions", "machine_line = off\n");

    // bench T5's question: the table, no machine line, byte for byte as with the switch off
    let t5 = bench_job("T5");
    assert!(t5.starts_with("In data/sales.csv, what is the total amount for each region") && t5.ends_with('?'), "{t5}");
    let got = ahead(&t, "", bypass, &t5);
    assert!(got.starts_with("fewer, before your first reply: what your message names") && got.contains(" table data/sales.csv") && got.contains("east"), "{got}");
    assert!(!got.contains(MARK) && !got.contains("python3"), "{got}");
    assert_eq!(got, ahead(&t, off, bypass, &t5));
    // (and what it gets in default mode, where the hook may not look at the machine)
    assert_eq!(got, ahead(&t, "", "default", &t5));

    // a job that writes a program on the same table: the line, after what is read ahead; with
    // the switch off the same text without it
    let job = "Write clean.py that loads data/sales.csv and saves the totals per region to out.csv";
    let plain = ahead(&t, off, bypass, job);
    assert!(plain.contains(" table data/sales.csv") && !plain.contains(MARK), "{plain}");
    assert_eq!(ahead(&t, "", bypass, job), format!("{}{LINE}", ended(&plain)));

    // a question that names a spreadsheet or a PDF, alone or beside the table: the line as before
    for p in ["What is the total of the amount column in data/book.xlsx?", "Summarize data/report.pdf", "In data/sales.csv and data/book.xlsx, what is the total amount for each region?", "Do the totals of data/report.pdf match data/sales.csv?"] {
        let plain = ahead(&t, off, bypass, p);
        assert!(!plain.is_empty() && !plain.contains(MARK), "{p}: {plain}");
        assert_eq!(ahead(&t, "", bypass, p), format!("{}{LINE}", ended(&plain)), "{p}");
    }

    // default mode, no Read rule: the machine's folder is outside the project, so no line for
    // anybody, as before
    for p in [job, "Summarize data/report.pdf"] {
        let got = ahead(&t, "", "default", p);
        assert!(!got.is_empty() && !got.contains(MARK), "{p}: {got}");
        assert_eq!(got, ahead(&t, off, "default", p), "{p}");
    }
    let _ = fs::remove_dir_all(&base);
}
