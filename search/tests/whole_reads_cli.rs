//! The `whole_reads` line of Fewer's config (1.3; ahead.rs whole_line): `fewer hook agent-job`, as
//! Claude Code runs it before a workflow's agent starts, ends the read-ahead of a job that asks
//! for its five files whole (past one output together) with the commands that read them all in
//! one step; `whole_reads = off` leaves them out. With `review_jobs = off` too, a job told not to
//! change any file gets nothing read ahead, as before 1.3; with `review_jobs = off` alone, the
//! commands alone. A job that does not ask for its files whole gets the same with the line and
//! without it.
//!
//! Everything is made in the target folder's tmp/ (CARGO_TARGET_TMPDIR); the hook runs with an
//! environment built from nothing, its HOME and Fewer's store made up there.
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");

/// How the commands' line begins (ahead.rs WHOLE_HEAD), the parts' (PARTS_HEAD), and any line of
/// a helper's read-ahead.
const WHOLE: &str = "the files your job names are more than the 28,000 characters one output shows";
const PARTS: &str = "the parts of the files your job names that hold its terms";
const ANY: &str = "fewer, before you started:";

/// A text as a JSON string's inside.
fn q(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// `fewer hook agent-job` for a workflow agent's `job` in `t`/proj, with Fewer's config
/// `config`: what it prints.
fn job(t: &Path, config: &str, job: &str) -> String {
    fs::write(t.join("store/config"), config).unwrap();
    let proj = t.join("proj");
    let input = format!(
        r#"{{"hook_event_name":"PreToolUse","tool_name":"Agent","permission_mode":"default","transcript_path":"/dev/null","cwd":"{}","tool_input":{{"description":"review","prompt":"{}","subagent_type":"workflow-subagent"}}}}"#,
        q(&proj.display().to_string()),
        q(job)
    );
    let mut c = Command::new(BIN)
        .args(["hook", "agent-job"])
        .current_dir(&proj)
        .env_clear()
        .env("FEWER_DEV", "1")
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", t.join("home"))
        .env("FEWER_HOME", t.join("store"))
        .env("FEWER_PROJECT", &proj)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let o = c.wait_with_output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(o.status.success(), "{out}{}", String::from_utf8_lossy(&o.stderr));
    out
}

#[test]
fn whole_reads_off_leaves_out_the_commands_and_with_review_jobs_off_gives_what_was_given_before() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("whole-reads-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    for sub in ["home", "store", "proj/wl"] {
        fs::create_dir_all(base.join(sub)).unwrap();
    }
    let t = fs::canonicalize(&base).unwrap();
    // (five modules of lines in no repeating order: each fits one output, together they do not)
    for k in 1..=5u64 {
        let mut x = k;
        let body: String = (0..300)
            .map(|_| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let (a, b) = ((x >> 33) % 9973, (x >> 20) % 97);
                match (x >> 50) % 3 {
                    0 => format!("    net_{a} = base + {b}\n"),
                    1 => format!("    label_{a} = \"tier {b}\"\n"),
                    _ => format!("    total = total * {b} - {a}\n"),
                }
            })
            .collect();
        fs::write(t.join(format!("proj/wl/m{k:02}.py")), format!("RATE = 0.{k}7\n\n\ndef close_{k}(rows):\n    return archive(rows)\n\n\ndef fill_{k}(base, rows, total):\n{body}    return total\n")).unwrap();
    }
    let review = "Read wl/m01.py to wl/m05.py whole (not with grep) and report (a) the RATE of each, (b) which function calls archive(). Do not change any files.";
    // (without the line: the parts, then the commands)
    let got = job(&t, "", review);
    assert!(got.contains(PARTS) && got.contains(WHOLE) && got.find(PARTS) < got.find(WHOLE), "{got}");
    // whole_reads = off: the parts, no commands
    let off = job(&t, "whole_reads = off\n", review);
    assert!(off.contains(PARTS) && !off.contains(WHOLE) && off.contains("RATE = 0.57"), "{off}");
    // review_jobs = off: the commands alone; with whole_reads = off too, nothing read ahead
    let alone = job(&t, "review_jobs = off\n", review);
    assert!(alone.contains(WHOLE) && !alone.contains(PARTS) && alone.matches(ANY).count() == 1, "{alone}");
    let before = job(&t, "review_jobs = off\nwhole_reads = off\n", review);
    assert!(!before.contains(ANY), "{before}");
    // a job that does not ask for its files whole: the same with the line and without it
    let plain = "Report (a) the RATE of each of wl/m01.py to wl/m05.py, (b) which function calls archive().";
    let got = job(&t, "", plain);
    assert!(got.contains(PARTS) && !got.contains(WHOLE), "{got}");
    assert_eq!(job(&t, "whole_reads = off\n", plain), got);
    let _ = fs::remove_dir_all(&base);
}
