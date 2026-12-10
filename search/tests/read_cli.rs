//! `fewer read` end to end: the secret shapes of the store's config are hidden in a view as
//! in a run's output. The store lives in the target folder's tmp/
//! (CARGO_TARGET_TMPDIR), never the home folder; the command gets an environment built from
//! nothing, with HOME a folder there.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_fewer");

/// What a program needs on Windows even in an environment built from nothing (its system
/// folder, for the network too, and the temporary folder); nothing on Mac and Linux.
fn windows_keep() -> Vec<(&'static str, std::ffi::OsString)> {
    if !cfg!(windows) {
        return Vec::new();
    }
    ["SystemRoot", "TEMP", "TMP"].iter().filter_map(|k| std::env::var_os(k).map(|v| (*k, v))).collect()
}

/// The PATH of the system's own folders: /usr/bin:/bin (Windows: the PATH as given, which holds
/// its system folders, and Git's).
fn sys_path() -> std::ffi::OsString {
    if cfg!(windows) { std::env::var_os("PATH").unwrap_or_default() } else { "/usr/bin:/bin".into() }
}

/// How the program under test names itself in a line it prints: `fewer` when the PATH these
/// tests give it finds this very program (on Windows cargo puts the build's own folder on PATH,
/// GitHub's Windows check 48473523089), else the path it was started by.
fn named() -> String {
    let same = |p: &std::path::Path| fs::canonicalize(p).ok().zip(fs::canonicalize(BIN).ok()).is_some_and(|(a, b)| a == b);
    let on_path = std::env::split_paths(&sys_path()).filter(|d| d.is_absolute()).map(|d| d.join(format!("fewer{}", std::env::consts::EXE_SUFFIX))).find(|p| p.is_file());
    if on_path.is_some_and(|p| same(&p)) { "fewer".to_string() } else { BIN.to_string() }
}

#[test]
fn the_configs_secret_shapes_are_hidden() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-{}-config", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (home, store) = (base.join("home"), base.join("store"));
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&store).unwrap();
    // (a byte that is not UTF-8 before it, a Latin-1 note: the shapes still read, R5-1)
    fs::write(store.join("config"), b"# caf\xe9 notes\nsecret = acme_ alnum 20\n").unwrap();
    let value = "acme_Q7wErTy9uIoP1aSdF2gH";
    let file = base.join("app.env");
    fs::write(&file, format!("NAME=demo\nORDER_REF={value}\n")).unwrap();
    let read = |with_store: bool| {
        let mut c = Command::new(BIN);
        c.env_clear().envs(windows_keep()).env("FEWER_DEV", "1").env("HOME", &home).env("PATH", sys_path()).arg("read").arg(&file);
        if with_store {
            c.env("FEWER_HOME", &store);
        }
        let o = c.output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap()
    };
    let v = read(true);
    assert!(!v.contains(value) && v.contains("2 ORDER_REF=[hidden: acme_]\n") && v.contains("(2 lines, 1 secret hidden)"), "{v}");
    // without a store, only the built-in shapes (this one is none of them)
    assert!(read(false).contains(value));
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn several_files_with_a_line_cut_get_the_outline() {
    // R5-5: several files read at 10,000 characters, a line of one cut in that view: the outline,
    // which names --max, not the cut view
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-{}-outline", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("home")).unwrap();
    let (a, b) = (base.join("a.json"), base.join("b.txt"));
    fs::write(&a, format!("{{\"k\":\"{}\"}}\n", "v".repeat(9_900))).unwrap();
    fs::write(&b, "small\n").unwrap();
    let o = Command::new(BIN).env_clear().envs(windows_keep()).env("FEWER_DEV", "1").env("HOME", base.join("home")).env("PATH", sys_path()).arg("read").arg(&a).arg(&b).output().unwrap();
    let v = String::from_utf8(o.stdout).unwrap();
    assert!(v.starts_with("2 files,") && v.contains("--max 28000") && !v.contains("shown up to character"), "{v}");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn files_that_are_not_text_in_one_line_unless_the_switch_is_off() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-{}-not-text", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let store = base.join("store");
    fs::create_dir_all(base.join("home")).unwrap();
    fs::create_dir_all(&store).unwrap();
    fs::write(base.join("a.txt"), "one\n").unwrap();
    fs::write(base.join("1.jpg"), [0u8; 10]).unwrap();
    fs::write(base.join("2.jpg"), [0u8; 20]).unwrap();
    let read = || {
        let o = Command::new(BIN).env_clear().envs(windows_keep()).env("FEWER_DEV", "1").env("HOME", base.join("home")).env("FEWER_HOME", &store).env("PATH", sys_path()).current_dir(&base).args(["read", "1.jpg", "a.txt", "2.jpg"]).output().unwrap();
        String::from_utf8(o.stdout).unwrap()
    };
    // (fewer names itself as a command would start it: `fewer` where PATH finds it, else its path)
    let me = named();
    assert_eq!(read(), format!("== 2 files that are not text, not shown (2 .jpg, 30 bytes: 1.jpg and 2.jpg): {me} look FILE \"question\" reads one\n== a.txt (1 line)\n1 one\n"));
    fs::write(store.join("config"), "fold_not_text = off\n").unwrap();
    assert_eq!(read(), "== 1.jpg: not text (10 bytes), not shown\n== a.txt (1 line)\n1 one\n== 2.jpg: not text (20 bytes), not shown\n");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn the_first_reply_gives_whole_a_file_that_fits_unless_the_switch_is_off() {
    // (SkillsBench glm-lake-mendota, 2026-12-09: glm3.nml came as its first lines among big files)
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-{}-fit-whole", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let store = base.join("store");
    let proj = base.join("proj");
    fs::create_dir_all(base.join("home/.claude")).unwrap();
    fs::create_dir_all(&store).unwrap();
    fs::create_dir_all(&proj).unwrap();
    // (keys in letters: lines that differ only in their numbers would fold)
    let w = |i: usize| format!("{}{}", (b'a' + (i / 26) as u8) as char, (b'a' + (i % 26) as u8) as char);
    for k in 1..=3 {
        let rows: String = (0..4_000).map(|i| format!("station {} {} reading {i}\n", w(k), w(i % 500))).collect();
        fs::write(proj.join(format!("met{k}.txt")), rows).unwrap();
    }
    let nml: String = (0..125).map(|i| format!("   {}_depth = {}.5\n", w(i), i * 3)).collect();
    fs::write(proj.join("glm3.nml"), nml).unwrap();
    let input = format!(
        r#"{{"session_id":"s","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"UserPromptSubmit","permission_mode":"default","prompt":"Run the model from met1.txt, met2.txt, met3.txt and glm3.nml please"}}"#,
        proj.display().to_string().replace('\\', "\\\\")
    );
    let ahead = || {
        let mut c = Command::new(BIN)
            .env_clear()
            .envs(windows_keep())
            .env("FEWER_DEV", "1")
            .env("HOME", base.join("home"))
            .env("FEWER_CLAUDE_DIR", base.join("home/.claude"))
            .env("FEWER_HOME", &store)
            .env("PATH", sys_path())
            .current_dir(&proj)
            .args(["hook", "ahead"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write;
        c.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        String::from_utf8(c.wait_with_output().unwrap().stdout).unwrap()
    };
    // (the hook's JSON writes a line end as \n)
    let last = r"125    eu_depth = 372.5\n";
    let on = ahead();
    assert!(on.contains("glm3.nml (125 lines)") && on.contains(last) && on.contains("met3.txt (4,000 lines): "), "{on}");
    fs::write(store.join("config"), "ahead_fit_whole = off\n").unwrap();
    let off = ahead();
    assert!(off.contains("glm3.nml (125 lines): ") && !off.contains(last), "{off}");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn files_past_one_output_listed_to_send_together_and_a_denied_one_refused() {
    // a workflow agent's 5 modules past one output (2026-12-03, M2): the first that fit, then the
    // rest as commands to send in one message; a file a Read deny rule blocks gets its refusal
    // line and is in none of the commands
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-{}-together", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let proj = base.join("proj");
    fs::create_dir_all(base.join("home")).unwrap();
    fs::create_dir_all(proj.join(".claude")).unwrap();
    fs::create_dir_all(proj.join("ledger")).unwrap();
    fs::write(proj.join(".claude").join("settings.json"), r#"{"permissions":{"deny":["Read(./ledger/l03.py)"]}}"#).unwrap();
    for k in 1..=5usize {
        // (about 15,000 characters each: the 4 not refused take 4 outputs)
        let text: String = (0..250)
            .map(|i| {
                let w: String = (0..9).map(|j| (b'a' + ((i * 7 + j * 13 + k * 5 + i / 26) % 26) as u8) as char).collect();
                format!("{w} = settle('{w}', rate=RATE) # owner {w}\n")
            })
            .collect();
        fs::write(proj.join("ledger").join(format!("l{k:02}.py")), text).unwrap();
    }
    let names: Vec<String> = (1..=5).map(|k| format!("ledger/l{k:02}.py")).collect();
    let read = |max: bool| {
        let mut c = Command::new(BIN);
        c.env_clear().envs(windows_keep()).env("FEWER_DEV", "1").env("HOME", base.join("home")).env("PATH", sys_path()).current_dir(&proj).arg("read");
        if max {
            c.args(["--max", "28000"]);
        }
        String::from_utf8(c.args(&names).output().unwrap().stdout).unwrap()
    };
    let v = read(true);
    let tail = v.lines().last().unwrap();
    assert!(v.len() <= 28_000 && v.starts_with("== ledger/l03.py: not read: your permission rule Read(./ledger/l03.py)"), "{}", &v[..300.min(v.len())]);
    assert!(tail.contains("more files did not fit in this output: read them with these ") && tail.contains("sent together in one message") && !tail.contains("l03"), "{tail}");
    for n in ["l02", "l04", "l05"] {
        assert!(tail.contains(&format!("ledger/{n}.py")), "{n}: {tail}");
    }
    // the outline of the 5 (no --max) names the same commands, without the refused one
    let o = read(false);
    let at = o.find("sent together in one message").expect("the commands");
    assert!(!o[at..].contains("l03") && o[at..].contains("ledger/l01.py"), "{}", &o[at..]);
    let _ = fs::remove_dir_all(&base);
}

/// The read-ahead's text (the hook's additionalContext, unescaped) for `prompt` in `proj`, with
/// fewer's store `store` and a made-up home in `base`.
fn ahead_text(base: &std::path::Path, proj: &std::path::Path, store: &std::path::Path, prompt: &str) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let input = format!(
        r#"{{"session_id":"s","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"UserPromptSubmit","permission_mode":"default","prompt":"{}"}}"#,
        esc(&proj.display().to_string()),
        esc(prompt)
    );
    let mut c = Command::new(BIN)
        .env_clear()
        .envs(windows_keep())
        .env("FEWER_DEV", "1")
        .env("HOME", base.join("home"))
        .env("FEWER_CLAUDE_DIR", base.join("home/.claude"))
        .env("FEWER_HOME", store)
        .env("PATH", sys_path())
        .current_dir(proj)
        .args(["hook", "ahead"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    c.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let raw = String::from_utf8(c.wait_with_output().unwrap().stdout).unwrap();
    let Some(at) = raw.find(r#""additionalContext":""#) else { return String::new() };
    let mut out = String::new();
    let mut chars = raw[at + 21..].chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => break,
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap_or('?'));
                }
                Some(o) => out.push(o),
                None => break,
            },
            _ => out.push(ch),
        }
    }
    out
}

/// A made-up data project: big.csv (a table of 63 long-named columns, past the read-ahead's room),
/// desc.csv (its 62 columns described, 5 KB), big.txt (60 KB of lines), notes.md, t1.csv to
/// t6.csv (tables of 2 KB to 3 KB each), secret.csv and hidden/ (denied by the project's Read
/// rules), data.csv (a zip by its first bytes) and paper1.pdf to paper3.pdf.
fn data_project(base: &std::path::Path) -> PathBuf {
    let proj = base.join("proj");
    fs::create_dir_all(base.join("home/.claude")).unwrap();
    fs::create_dir_all(proj.join(".claude")).unwrap();
    fs::create_dir_all(proj.join("hidden")).unwrap();
    fs::write(proj.join(".claude/settings.json"), r#"{"permissions":{"deny":["Read(./secret.csv)","Read(./hidden/**)"]}}"#).unwrap();
    let cols: Vec<String> = (1..=62).map(|i| format!("Serum_Measure_{i:02}_in_milligrams_per_decilitre_measured_after_twelve_hours_of_fasting_at_rest")).collect();
    let mut big = format!("patient_id,{}\n", cols.join(","));
    for r in 0..400 {
        let row: Vec<String> = (1..=62).map(|i| format!("{}.{}", (r * 7 + i * 13) % 97, (r + i) % 10)).collect();
        big.push_str(&format!("{r},{}\n", row.join(",")));
    }
    fs::write(proj.join("big.csv"), big).unwrap();
    // (names in letters: rows that differ only in their numbers would fold in `fewer read`)
    let w = |i: usize| format!("{}{}", (b'a' + (i / 26) as u8) as char, (b'a' + (i % 26) as u8) as char);
    let desc: String = std::iter::once("Key,Name,Description\n".to_string()).chain((0..cols.len()).map(|i| format!("M{:02},Measure {},What the lab reports as {} of the panel\n", i + 1, w(i), w(i)))).collect();
    assert!(desc.len() < 8_192);
    fs::write(proj.join("desc.csv"), desc).unwrap();
    let text: String = (0..1_500).map(|i| format!("line {i}: the {} reading of station {}\n", ["first", "second", "third"][i % 3], i * 7 % 101)).collect();
    fs::write(proj.join("big.txt"), text).unwrap();
    fs::write(proj.join("notes.md"), "# notes\nunits differ by lab\n").unwrap();
    for k in 1..=6 {
        let head: Vec<String> = (1..=24).map(|i| format!("value_{k}_{i:02}_named_long")).collect();
        let rows: String = (0..20).map(|r| format!("{}\n", (1..=24).map(|i| ((r * i + k) % 89).to_string()).collect::<Vec<_>>().join(","))).collect();
        fs::write(proj.join(format!("t{k}.csv")), format!("{}\n{rows}", head.join(","))).unwrap();
    }
    fs::write(proj.join("secret.csv"), "a,b\n1,2\n").unwrap();
    fs::write(proj.join("hidden/a.md"), "# a\n").unwrap();
    fs::write(proj.join("hidden/b.md"), "# b\n").unwrap();
    fs::write(proj.join("data.csv"), b"PK\x03\x04\x14\x00\x00\x00\x08\x00rest of a zip").unwrap();
    for k in 1..=3 {
        fs::write(proj.join(format!("paper{k}.pdf")), format!("%PDF-1.5\n%\u{e2}\n\0 paper {k}")).unwrap();
    }
    proj
}

#[test]
fn a_small_named_table_comes_whole_before_a_big_ones_table_only_with_the_switch_on() {
    // (SkillsBench lab-unit-harmonization, 2026-12-09: the table of a 1.2 MB CSV took the room and
    // the 5.9 KB file of its column names was left out with no line; off by default since the
    // review of 2026-12-09: its second pass pushed out the code and the test run a reply needs)
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-{}-small-first", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let store = base.join("store");
    fs::create_dir_all(&store).unwrap();
    let proj = data_project(&base);
    let p = "Harmonize the units in `big.csv`; its columns are described in `desc.csv`.";
    let last = "M62,Measure cj,What the lab reports as cj of the panel";
    // (the program's name as it gives it itself: `fewer` where PATH finds it, as on Windows, where
    // GitHub's check 48493200687 failed on this test's first line with the build's whole path)
    let me = named();
    for config in ["", "ahead_small_first = off\n"] {
        fs::write(store.join("config"), config).unwrap();
        let off = ahead_text(&base, &proj, &store, p);
        assert!(off.contains(&format!("$ {me} table desc.csv\n")) && !off.contains(last), "{config}{off}");
    }
    fs::write(store.join("config"), "ahead_small_first = on\n").unwrap();
    let on = ahead_text(&base, &proj, &store, p);
    assert!(on.contains(&format!("$ {me} read desc.csv\n")) && on.contains(last) && on.contains(&format!("$ {me} table big.csv: left out, ")), "{on}");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn every_named_file_is_given_or_said_left_out() {
    // HEAD: "nothing left out unless a line says so": each file a message names is in the
    // read-ahead's text, given or on a line that says why not; within the 10,000 characters
    // Claude Code gives a hook's text
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-{}-left-out", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let store = base.join("store");
    fs::create_dir_all(&store).unwrap();
    let proj = data_project(&base);
    // (a message whose named files are all refused gets no read-ahead, as before 1.3: the review
    // of 2026-12-09)
    let none = ahead_text(&base, &proj, &store, "Read hidden/a.md and hidden/b.md.");
    assert!(!none.starts_with("fewer, before your first reply"), "{none}");
    let cases: [(&str, &[&str]); 8] = [
        ("Harmonize big.csv; see desc.csv and notes.md.", &["big.csv", "desc.csv", "notes.md"]),
        ("Read big.txt, then load t1.csv and t2.csv.", &["big.txt", "t1.csv", "t2.csv"]),
        ("Compare t1.csv, t2.csv, t3.csv, t4.csv, t5.csv and t6.csv.", &["t1.csv", "t2.csv", "t3.csv", "t4.csv", "t5.csv", "t6.csv"]),
        ("Load big.csv then t1.csv t2.csv t3.csv t4.csv t5.csv t6.csv", &["big.csv", "t1.csv", "t2.csv", "t3.csv", "t4.csv", "t5.csv", "t6.csv"]),
        ("Check secret.csv against notes.md.", &["secret.csv", "notes.md"]),
        ("Read hidden/a.md and hidden/b.md, then notes.md.", &["hidden/a.md", "hidden/b.md", "notes.md"]),
        ("Load data.csv and big.txt.", &["data.csv", "big.txt"]),
        ("Anonymize `paper{1-3}.pdf` into redacted/.", &["paper1.pdf", "paper2.pdf", "paper3.pdf"]),
    ];
    for config in ["", "ahead_small_first = on\n"] {
        fs::write(store.join("config"), config).unwrap();
        for (p, named) in &cases {
            let got = ahead_text(&base, &proj, &store, p);
            assert!(got.starts_with("fewer, before your first reply") && got.len() <= 10_000, "{p}: {} characters", got.len());
            for f in *named {
                assert!(got.contains(f), "{config}{p}: {f} not in\n{got}");
            }
        }
    }
    // (a table whose first bytes are not text: never tabled, said as a file that is not text)
    let got = ahead_text(&base, &proj, &store, "Load data.csv please");
    assert!(got.contains("== data.csv: not text (") && !got.contains("table data.csv"), "{got}");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn a_table_that_is_not_text_is_refused_in_one_line() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-{}-table-not-text", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("home")).unwrap();
    let files: [(&str, &[u8], &str); 6] = [
        ("data.xlsx", b"PK\x03\x04\x14\x00\x06\x00rest", "a zip archive by its first bytes, as an Excel workbook (.xlsx) is: it holds no table fewer table can read; read its sheets with python3 (openpyxl, or pandas.read_excel)"),
        ("deck.pptx", b"PK\x03\x04\x14\x00\x06\x00rest", "a zip archive by its first bytes, as a PowerPoint deck (.pptx) is: it holds no table fewer table can read; read it with python3 (python-pptx)"),
        ("paper.pdf", b"%PDF-1.7\n%\xe2\xe3\n1 0 obj", "a PDF by its first bytes: it holds no table fewer table can read; read it with Claude Code's own Read tool"),
        ("pic.png", b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR", "a picture (PNG) by its first bytes: it holds no table fewer table can read; read it with Claude Code's own Read tool"),
        ("rows.csv", b"a,b\n1,\x002\n", "not text: a NUL byte in its first 9 bytes: it holds no table fewer table can read; read it with python3"),
        ("ok.csv", b"a,b\n1,2\n", ""),
    ];
    for (name, bytes, line) in files {
        fs::write(base.join(name), bytes).unwrap();
        let o = Command::new(BIN).env_clear().envs(windows_keep()).env("FEWER_DEV", "1").env("HOME", base.join("home")).env("FEWER_HOME", base.join("store")).env("PATH", sys_path()).current_dir(&base).args(["table", name]).output().unwrap();
        let out = String::from_utf8(o.stdout).unwrap();
        if line.is_empty() {
            assert!(o.status.success() && out.starts_with("== ok.csv: 1 row, 2 columns"), "{out}");
        } else {
            // (the code of fewer table's other refusals)
            assert_eq!((o.status.code(), out), (Some(1), format!("== {name}: {line}\n")));
        }
    }
    // (the review of 2026-12-09: one stray NUL in a CSV of 51 rows, or a log's leading NULs left
    // by log rotation, is tabled as before)
    let mut stray = b"a,b\n".to_vec();
    for k in 0..51 {
        stray.extend_from_slice(format!("{k},row {k}\n").as_bytes());
    }
    stray.insert(300, 0);
    let mut rotated = vec![0u8; 4096];
    rotated.extend_from_slice(b"2026-12-09 10:00:00 INFO started\n2026-12-09 10:00:01 ERROR db down\n");
    for (name, bytes) in [("stray.csv", stray), ("rotated.log", rotated)] {
        fs::write(base.join(name), bytes).unwrap();
        let o = Command::new(BIN).env_clear().envs(windows_keep()).env("FEWER_DEV", "1").env("HOME", base.join("home")).env("FEWER_HOME", base.join("store")).env("PATH", sys_path()).current_dir(&base).args(["table", name]).output().unwrap();
        let out = String::from_utf8_lossy(&o.stdout).into_owned();
        assert!(o.status.success() && !out.contains("not text"), "{name}: {out}");
    }
    let _ = fs::remove_dir_all(&base);
}
