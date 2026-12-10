//! The login of the paid runs on GitHub that Fewer's own benchmark and SlopCodeBench make
//! (.github/workflows/benchmark.yml, scbench.yml): the plan's token unless a key is asked for,
//! never both, given only to the step that starts Claude Code and to the step that cuts it out of
//! the results; every file read and cut before the one upload; the token's run as it was before
//! the key came (each step's text against the file of commit 98ab062, by its FNV-1a number).
//! Nothing here starts a run or uses a real login.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SYSTEM_PATH: &str = "/usr/bin:/bin";
const KEY: &str = "ANTHROPIC_API_KEY: ${{ inputs.login == 'key' && secrets.SKB_ANTHROPIC_API_KEY || '' }}";
const TOKEN: &str = "CLAUDE_CODE_OAUTH_TOKEN: ${{ inputs.login == 'token' && secrets.CLAUDE_CODE_OAUTH_TOKEN || '' }}";
/// A made-up key, as long as real ones are (skb_runner.rs's own, with its base64 below).
const LONG_KEY: &str = "made-up-long-key-of-this-test-0123456789-ABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join(path)
}

fn read(path: &str) -> String {
    fs::read_to_string(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn names(folder: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

/// The steps of a workflow's one job: each from its "      - " line to the next step's.
fn steps(flow: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in flow.split_once("\n    steps:\n").unwrap().1.lines() {
        if line.starts_with("      - ") || out.is_empty() {
            out.push(String::new());
        }
        let last = out.last_mut().unwrap();
        last.push_str(line);
        last.push('\n');
    }
    out
}

/// A step's script, as GitHub hands it to bash (its block, ten spaces in).
fn script(step: &str) -> String {
    step.split_once("        run: |\n").unwrap().1.lines().map(|l| format!("{}\n", l.strip_prefix("          ").unwrap_or(l))).collect()
}

fn heredoc(flow: &str) -> &str {
    let at = flow.find("<<'EOF'\n").unwrap() + "<<'EOF'\n".len();
    &flow[at..at + flow[at..].find("\n          EOF\n").unwrap()]
}

fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

fn bash(script: &str, env: &[(&str, &str)]) -> Output {
    let mut c = Command::new("/bin/bash");
    c.args(["--noprofile", "--norc", "-e", "-o", "pipefail", "-c", script]).env_clear().env("PATH", SYSTEM_PATH).stdin(Stdio::null());
    for (k, v) in env {
        c.env(k, v);
    }
    c.output().unwrap()
}

#[test]
fn the_login_is_one_and_reaches_only_the_run_and_the_cut() {
    let cut = heredoc(&read(".github/workflows/skillsbench.yml")).to_string();
    for (path, p, runs) in [(".github/workflows/benchmark.yml", "BENCH", "python3 bench/bench.py \"$@\"\n"), (".github/workflows/scbench.yml", "SCB", "run: bash bench/scb/run.sh ")] {
        let flow = read(path);
        // by hand only, and the login an input: the plan's token unless a key is asked for
        let on: Vec<&str> = flow.lines().skip_while(|l| *l != "on:").skip(1).take_while(|l| l.starts_with(' ')).filter(|l| !l.starts_with("   ")).collect();
        assert_eq!(on, ["  workflow_dispatch:"], "{path}");
        assert!(flow.contains("\n      login:\n") && flow.contains("\n        type: choice\n        options:\n          - token\n          - key\n        default: token\n"), "{path}");
        // no login in the job's or the workflow's own settings; the secrets are named in the
        // check (whether each is set, never the secret), the run and the cut, and nowhere else
        assert!(!flow.lines().any(|l| l == "env:" || l == "    env:"), "{path}");
        let (key_set, token_set) = (format!("{p}_KEY_SET: ${{{{ secrets.SKB_ANTHROPIC_API_KEY != '' }}}}"), format!("{p}_TOKEN_SET: ${{{{ secrets.CLAUDE_CODE_OAUTH_TOKEN != '' }}}}"));
        let named: Vec<&str> = flow.lines().filter(|l| l.contains("secrets.")).map(str::trim).collect();
        assert_eq!(named, [key_set.as_str(), token_set.as_str(), KEY, TOKEN, KEY, TOKEN], "{path}");
        let steps = steps(&flow);
        let with: Vec<usize> = (0..steps.len()).filter(|i| steps[*i].contains(KEY) || steps[*i].contains(TOKEN)).collect();
        assert_eq!(with.len(), 2, "{path}");
        let (run, clean, upload) = (&steps[with[0]], &steps[with[1]], steps.last().unwrap());
        assert!(run.contains(runs) && run.contains(KEY) && run.contains(TOKEN) && with[1] == steps.len() - 2, "{path}");
        // the cut: skillsbench.yml's own, word for word (skb_runner.rs runs it on a login whole,
        // in pieces, in base64, in a name, in a compressed file and behind a link), with the same
        // login as the run, before the one upload, which waits for it
        assert!(clean.starts_with("      - name: The results without the login\n        id: clean\n") && clean.contains(TOKEN) && heredoc(&flow) == cut, "{path}");
        // the cut is given the key exactly when the first step lets a key's run through: while a
        // key is refused the cut still runs (after a failure) and must not be handed the secret,
        // and a key's run that starts must have its key cut out
        assert!(clean.contains(KEY) != steps[0].contains("::error::login key is switched off"), "{path}");
        assert!(upload.starts_with("      - uses: actions/upload-artifact@v4\n        if: ") && upload.contains("steps.clean.outcome == 'success'\n"), "{path}");
        assert_eq!((flow.matches("upload-artifact").count(), flow.matches("id: clean").count()), (1, 1), "{path}");
        // nothing prints the login: no trace, no dump of the environment, and no script that
        // writes either variable out (run.sh only asks whether each is set)
        for file in [path, "bench/bench.py", "bench/scb/run.sh", "bench/scb/base/claude-fewer"] {
            let t = read(file);
            for bad in ["set -x", "xtrace", "printenv", "$ANTHROPIC_API_KEY", "${ANTHROPIC_API_KEY}", "$CLAUDE_CODE_OAUTH_TOKEN", "${CLAUDE_CODE_OAUTH_TOKEN}", "$env:ANTHROPIC", "$env:CLAUDE_CODE_OAUTH"] {
                assert!(!t.contains(bad), "{file}: {bad}");
            }
        }
        // the job's first step, before the checkout: the login asked for must be set (the secret
        // named), and no other name. A key's run goes through with Fewer's own setups, and with
        // one of the five other tools it stops here by that tool's name, before anything is
        // fetched (Claude Code gives a key to every program it starts, their hooks and servers
        // too), after the line that names an unset secret; SlopCodeBench has no such setup. No
        // switch of Claude Code's is set for a key. The
        // benchmark's job token can only read and its checkout does not leave it in .git/config
        // (scbench.yml's could only read before)
        let checkout = if p == "BENCH" { "      - uses: actions/checkout@v4\n        with:\n          persist-credentials: false\n" } else { "      - uses: actions/checkout@v4\n" };
        assert!(steps[0].starts_with("      - name: The login") && steps[1] == checkout && flow.contains("\npermissions:\n  contents: read\njobs:\n"), "{path}");
        let check = script(&steps[0]);
        let first = |login: &str, key: &str, token: &str, setups: &str| bash(&check, &[(&format!("{p}_LOGIN"), login), (&format!("{p}_KEY_SET"), key), (&format!("{p}_TOKEN_SET"), token), (&format!("{p}_SETUPS"), setups), ("SCB_SETUP", "default"), ("SCB_CHECKPOINTS", "8")]);
        for setups in ["claude,fewer", "claude,fewer,concise,rtk,caveman,headroom,context-mode"] {
            let o = first("token", "false", "true", setups);
            assert!(o.status.success() && o.stdout.is_empty(), "{path} token: {}{}", text(&o.stdout), text(&o.stderr));
        }
        assert!(!flow.lines().any(|l| l.trim_start().starts_with("CLAUDE_CODE_SUBPROCESS_ENV_SCRUB")) && !read("bench/bench.py").contains("CLAUDE_CODE_SUBPROCESS_ENV_SCRUB"), "{path}");
        for token in ["false", "true"] {
            for setups in ["claude,fewer", "claude,fewer,fewer-plugin,fewer-deep,fewer-norules"] {
                let o = first("key", "true", token, setups);
                assert!(o.status.success() && o.stdout.is_empty(), "{path} key {setups}: {}{}", text(&o.stdout), text(&o.stderr));
            }
            for other in ["concise", "rtk", "caveman", "headroom", "context-mode"] {
                // (in any case too: RTK, Headroom: the review of the key's path found that the
                // first step let a name in capitals through to the build)
                let caps = other.to_uppercase();
                let first_cap = format!("{}{}", &caps[..1], &other[1..]);
                for setups in [other.to_string(), format!("claude,fewer,{other}"), format!("claude, {other} ,fewer-plugin"), caps.clone(), format!("claude,fewer,{caps}"), first_cap] {
                    let o = first("key", "true", token, &setups);
                    if p == "BENCH" {
                        assert!(!o.status.success() && text(&o.stdout).starts_with(&format!("::error::login key: the setup {other} is not run with an API key (Claude Code gives a key to every hook and MCP server it starts, the other tools' own too)")), "{path} key {setups}: {}", text(&o.stdout));
                    } else {
                        assert!(o.status.success() && o.stdout.is_empty(), "{path} key {setups}: {}{}", text(&o.stdout), text(&o.stderr));
                    }
                }
            }
        }
        for (login, key, token, said) in [("key", "false", "true", "::error::login key: set the repository secret SKB_ANTHROPIC_API_KEY first"), ("key", "", "true", "SKB_ANTHROPIC_API_KEY"), ("token", "true", "false", "::error::Set the repository secret CLAUDE_CODE_OAUTH_TOKEN first"), ("", "true", "true", "::error::login must be token or key"), ("both", "true", "true", "::error::login must be token or key")] {
            let o = first(login, key, token, "claude,fewer");
            assert!(!o.status.success() && text(&o.stdout).starts_with(said) || text(&o.stdout).contains(said) && !o.status.success(), "{path} {login}: {}", text(&o.stdout));
        }
    }
}

#[test]
fn the_tokens_run_is_the_run_before_the_key() {
    // benchmark.yml: the job as it was but for its own `env:` (the token for every step, gone);
    // the checkout and the ten steps up to the run, and the table: each as it was, but that the
    // checkout no longer leaves the job's token in .git/config (its two lines, taken out here)
    let flow = read(".github/workflows/benchmark.yml");
    assert_eq!(flow.matches("        with:\n          persist-credentials: false\n").count(), 1);
    let head = flow.split_once("\njobs:\n").unwrap().1.split_once("    steps:\n").unwrap().0;
    assert_eq!(fnv(&head.replace("        shell: bash\n", "        shell: bash\n    env:\n      CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n")), 0xec9018a8991ade8d);
    let now: Vec<u64> = steps(&flow).iter().map(|s| fnv(&s.replace("        with:\n          persist-credentials: false\n", ""))).collect();
    let was: [u64; 12] = [0x85bf87f93fe7cc5e, 0xc821b46cda498302, 0x8e3de605411fb637, 0x13e3cb934c33f3c5, 0x7109e6195d9d7802, 0xcbc58cd4ae5aab46, 0xb42cc62e5bd4338b, 0x4239b04f22beea9b, 0xd53a2986dc2cb71a, 0x1472d07595f4c624, 0x4d361ec487bb3ff1, 0x2590c9da90c32063];
    assert_eq!([&now[1..12], &now[13..14]].concat(), was);
    assert_eq!(now.len(), 16);
    // the run: its settings and its commands as they were, and before them the login asked for
    // (with `token`: the token, as the job gave it, and the key's variable set to nothing, which
    // bench.py takes out of Claude Code's environment: bench/login_test.py)
    let run = &steps(&flow)[12];
    let lines: Vec<&str> = run.lines().collect();
    assert_eq!(&lines[4..7], ["        env:", &format!("          {KEY}"), &format!("          {TOKEN}")]);
    assert!(lines[1..4].iter().all(|l| l.starts_with("        # ")));
    let as_it_was: String = [&lines[..1], &lines[4..5], &lines[7..]].concat().iter().map(|l| format!("{l}\n")).collect();
    assert_eq!(fnv(&as_it_was), 0x117e377c2e1591e8);

    // scbench.yml: the job, the checkout, the build, uv and the upload as they were; the run as
    // it was but for the login asked for (with `token`: the token, as before) and its name
    let flow = read(".github/workflows/scbench.yml");
    let head = flow.split_once("\njobs:\n").unwrap().1.split_once("    steps:\n").unwrap().0;
    assert_eq!(fnv(head), 0x5459995d08ffeb53);
    let all = steps(&flow);
    let now: Vec<u64> = all.iter().map(|s| fnv(s)).collect();
    assert_eq!([now[1], now[2], now[3], now[6]], [0x85bf87f93fe7cc5e, 0x863fd4f89be686d1, 0x639f133d69f6f3ea, 0x2443ecac7806fb05]);
    assert_eq!(now.len(), 7);
    let as_it_was = all[4]
        .replace(&format!("          {KEY}\n"), "")
        .replace("          SCB_LOGIN: ${{ inputs.login }}\n", "")
        .replace(TOKEN, "CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}")
        .replace("the next only, and only the one asked for)", "the next only)");
    assert_eq!(fnv(&as_it_was), 0x1ca9352cd19ff368);
    // run.sh with `token` (and with no name): the harness's own name for the plan's token, the
    // one login it needs, and the same command
    let run_sh = read("bench/scb/run.sh");
    assert!(run_sh.contains("\nlogin=${SCB_LOGIN:-token}\n") && run_sh.contains("\ntoken)\n  provider=claude_code_oauth\n") && run_sh.contains("\n  : \"${CLAUDE_CODE_OAUTH_TOKEN:?the login (claude setup-token)}\"\n") && run_sh.contains("\n  --model \"$provider/opus-5.5\" \\\n"));
}

#[test]
fn the_benchmarks_upload_is_gathered_and_cut() {
    let Some(_) = ["/usr/bin/python3", "/bin/python3"].into_iter().find(|p| Path::new(p).exists()) else {
        eprintln!("no python3 in /usr/bin or /bin: the benchmark's clean step not run");
        return;
    };
    let base = std::env::temp_dir().join(format!("fewer-bench-login-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let bench = base.join("bench");
    let put = |path: PathBuf, content: &[u8]| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    };
    let (a, b) = LONG_KEY.split_at(30);
    put(bench.join("results").join("T1-fewer-1.json"), format!("{{\"env\": \"{LONG_KEY}\"}}\n").as_bytes());
    put(bench.join("results").join("split.log"), format!("{a}\n{b}\n").as_bytes());
    put(bench.join("results").join("b64.txt"), b"QU5USFJPUElDX0FQSV9LRVk9bWFkZS11cC1sb25nLWtleS1vZi10aGlzLXRlc3QtMDEyMzQ1Njc4OS1BQkNERUZHSElKS0xNTk9QUVJTVFVWV1hZWgo=\n");
    put(bench.join("results").join(format!("named-{LONG_KEY}.txt")), b"x\n");
    put(bench.join("results").join("logs.gz"), &[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 3]);
    put(base.join("outside.txt"), LONG_KEY.as_bytes());
    std::os::unix::fs::symlink(base.join("outside.txt"), bench.join("results").join("link-out")).unwrap();
    put(bench.join("setup.json"), b"{\"login\": \"key\"}\n");
    put(bench.join("facts.json"), b"{}\n");
    put(bench.join("tools").join("headroom-proxy.log"), format!("x-api-key: {LONG_KEY}\n").as_bytes());
    // (not the upload's: the fetched tools and Claude Code's own folder stay where they are)
    put(bench.join("tools").join("rtk").join("rtk"), b"a program\n");
    put(bench.join("claude-config").join(".claude.json"), LONG_KEY.as_bytes());
    let flow = read(".github/workflows/benchmark.yml");
    let clean = script(&steps(&flow)[14]);
    let o = bash(&clean, &[("RUNNER_TEMP", base.to_str().unwrap()), ("ANTHROPIC_API_KEY", LONG_KEY), ("CLAUDE_CODE_OAUTH_TOKEN", "")]);
    let said = text(&o.stdout);
    assert!(o.status.success() && !said.contains(LONG_KEY) && !text(&o.stderr).contains(LONG_KEY), "{said}{}", text(&o.stderr));
    assert!(said.contains("the login was in 4 of the results' files") && said.contains("::warning::3 of the results' files could not be checked"), "{said}");
    // the folder the upload takes, and nothing else: laid out as the upload had it before
    let out = base.join("bench-out");
    assert!(flow.contains("\n          out=\"$RUNNER_TEMP/bench-out\"\n") && flow.contains("\n          python3 -I -S - \"$out\" <<'EOF'\n") && flow.ends_with("\n          path: ${{ runner.temp }}/bench-out\n"));
    assert_eq!((names(&out), names(&out.join("results")), names(&out.join("tools"))), (vec!["facts.json".to_string(), "results".to_string(), "setup.json".to_string(), "tools".to_string()], vec!["T1-fewer-1.json".to_string(), "b64.txt".to_string(), "split.log".to_string()], vec!["headroom-proxy.log".to_string()]));
    assert_eq!(fs::read_to_string(out.join("results").join("T1-fewer-1.json")).unwrap(), "{\"env\": \"(the login)\"}\n");
    assert_eq!(fs::read_to_string(out.join("results").join("split.log")).unwrap(), "(the login)\n(the login)\n");
    assert_eq!(fs::read_to_string(out.join("results").join("b64.txt")).unwrap(), "QU5USFJPUElDX0FQSV9LRVk9(the login)go=\n");
    assert_eq!(fs::read_to_string(out.join("tools").join("headroom-proxy.log")).unwrap(), "x-api-key: (the login)\n");
    assert_eq!(fs::read_to_string(out.join("setup.json")).unwrap(), "{\"login\": \"key\"}\n");
    // a run that made nothing (it failed before its first result): the step goes through
    let empty = base.join("empty");
    fs::create_dir_all(&empty).unwrap();
    let o = bash(&clean, &[("RUNNER_TEMP", empty.to_str().unwrap()), ("ANTHROPIC_API_KEY", ""), ("CLAUDE_CODE_OAUTH_TOKEN", LONG_KEY)]);
    assert!(o.status.success() && !text(&o.stdout).contains("::warning::") && names(&empty.join("bench-out")).is_empty(), "{}{}", text(&o.stdout), text(&o.stderr));
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn the_readme_says_the_login_what_a_key_costs_and_the_free_check() {
    let readme = read("bench/README.md").split_whitespace().collect::<Vec<_>>().join(" ");
    for said in [
        "take `-f login=token` or `-f login=key`, and start by hand only",
        "`SKB_ANTHROPIC_API_KEY`, given as `ANTHROPIC_API_KEY`",
        "A run has one login, never both, and a `key` run whose secret is not set stops in its first step",
        "The login reaches only the step that starts Claude Code and the step that cuts it out of the results",
        "the dollars are not the same, and the tokens are not shown to be",
        "A `key` run is Claude Code as a person with an API key has it, with no switch set",
        "the five other tools are stopped by name in the benchmark workflow's first step, before anything is fetched, and again by `bench.py`",
        "there the key is in the environment of every program the model writes and every package it installs, as in SkillsBench",
        "gives an API key to every command, hook and MCP server it starts, and the plan's token to none",
        "The cut does not find a piece under 16 characters",
        "priced at the five-minute price (1.25 times the input price) and with the plan the main chat's at the one-hour price (2 times); its helpers' and a workflow's agents' writes stay at the five-minute price under either login",
        "a program that looks still read the whole key from Claude Code's own process",
        "refuses every Bash command that holds a `for`, `while` or `until` loop",
        "The SkillsBench workflow takes `key` by default",
        "GitHub keeps every secret a workflow names in the runner's memory, in a token's run too",
        "starts a run's own tests, which are the model's code by then, without the login",
        "a folder that names none is the plan's token",
        "refuse, changing nothing, when the rounds of one picture or number were made with both",
        "`python3 bench/login_wiring.py`",
    ] {
        assert!(readme.contains(said), "bench/README.md: {said}");
    }
    // the free check takes the workflow's own two steps, points Claude Code at a made-up API, and
    // its logins are made up; what a request carried is kept as yes or no, never the header's text
    let check = read("bench/login_wiring.py");
    for said in [
        "step(\"Run the benchmark\")",
        "step(\"The results without the login\")",
        "ANTHROPIC_BASE_URL=base",
        "bench-wiring-not-a-key",
        "bench-wiring-not-a-token",
        "has_key=key is not None",
    ] {
        assert!(check.contains(said), "bench/login_wiring.py: {said}");
    }
}

#[test]
fn bench_py_names_the_login_and_never_mixes_a_keys_runs() {
    let Some(py) = ["/usr/bin/python3", "/bin/python3"].into_iter().find(|p| Path::new(p).exists()) else {
        eprintln!("no python3 in /usr/bin or /bin: bench/login_test.py not run");
        return;
    };
    let o = Command::new(py).arg("-I").arg(repo("bench/login_test.py")).env_clear().env("PATH", SYSTEM_PATH).stdin(Stdio::null()).output().unwrap();
    assert!(o.status.success() && text(&o.stderr).contains("\nOK\n"), "{}", text(&o.stderr));
}
