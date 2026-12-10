#!/usr/bin/env python3
"""The free check of the login's wiring, before any paid run: two steps of the benchmark's workflow
(.github/workflows/benchmark.yml: "Run the benchmark" and "The results without the login", their
scripts as the file has them) run here, with a made-up login and Claude Code pointed at a made-up API
on this machine (ANTHROPIC_BASE_URL), once as `login: key` and once as `login: token`. No real login
is used or read, and nothing of your own Claude Code or Fewer: HOME and the runs' folder are made-up
folders of the check's own, deleted at the end (kept with --keep).

    python3 bench/login_wiring.py [key | token] [--task T1] [--keep]     (both logins unless one is named)

Needs what a run needs: claude (the version the workflow names) and fewer, with fewer-pack beside it,
on PATH; bash; python3. One task (T1 unless named), one run, the setups claude and fewer. It shows:
 1. Claude Code was given the login asked for and not the other one: every request the made-up API got
    carried the key as x-api-key and no Authorization (key), or the token as Authorization: Bearer and
    no x-api-key (token);
 2. setup.json names the login by its name only (key, token);
 3. the cut runs before anything could be uploaded: a file planted in the results with the login (as it
    is, in base64, a piece of each) comes out without it, no file of the folder the upload takes holds
    the login or a piece of it of 16 characters or more, and no step printed it.
Prints a line for each, then "wiring: all as it must be" (exit 0), or what is not (exit 1). The answers
of the made-up API are no answers to the task: the runs' tokens, dollars and scores mean nothing.
SlopCodeBench's run (bench/scb/run.sh) needs Docker and its harness and is not run here; its login's
lines are held by search/tests/scb_runner.rs."""
import base64, http.server, json, os, shutil, subprocess, sys, tempfile, threading

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
FLOW = os.path.join(ROOT, ".github", "workflows", "benchmark.yml")
# (made up, and no login anywhere: long enough to have pieces of 16 characters)
MADE_UP = dict(key=("ANTHROPIC_API_KEY", "sk-ant-api03-bench-wiring-not-a-key-0123456789abcdefghijklmnopqrstuvwxyzABCD"),
               token=("CLAUDE_CODE_OAUTH_TOKEN", "sk-ant-oat01-bench-wiring-not-a-token-zyxwvutsrqponmlkjihgfedcba9876543210WXYZ"))
LOCK = threading.Lock()
REQS = []
NOW = dict(key=None, token=None)


def sse(model, usage):
    ev = [
        ("message_start", dict(type="message_start", message=dict(id="msg_benchwiring_%04d" % len(REQS), type="message", role="assistant", model=model, content=[],
                                                                  stop_reason=None, stop_sequence=None, usage=dict(usage, output_tokens=1)))),
        ("content_block_start", dict(type="content_block_start", index=0, content_block=dict(type="text", text=""))),
        ("content_block_delta", dict(type="content_block_delta", index=0, delta=dict(type="text_delta", text="ok"))),
        ("content_block_stop", dict(type="content_block_stop", index=0)),
        ("message_delta", dict(type="message_delta", delta=dict(stop_reason="end_turn", stop_sequence=None), usage=usage)),
        ("message_stop", dict(type="message_stop")),
    ]
    return "".join("event: %s\ndata: %s\n\n" % (name, json.dumps(d)) for name, d in ev).encode()


class Api(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def answer(self, code, kind, data):
        self.send_response(code)
        self.send_header("content-type", kind)
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def seen(self):
        # (what a request carried, as yes or no only: no header's own text is kept or printed)
        key, bearer = self.headers.get("x-api-key"), self.headers.get("authorization")
        with LOCK:
            REQS.append(dict(path=self.path.split("?")[0], has_key=key is not None, key_is_ours=key is not None and key == NOW["key"],
                             has_bearer=bearer is not None, bearer_is_ours=bearer is not None and bearer == "Bearer %s" % NOW["token"]))
        return REQS[-1]["path"]

    def do_GET(self):
        self.seen()
        self.answer(404, "application/json", b"{}")

    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0)).decode("utf-8", "replace")
        path = self.seen()
        try:
            req = json.loads(body)
        except ValueError:
            req = dict()
        if path.endswith("/count_tokens"):
            return self.answer(200, "application/json", b'{"input_tokens": 1}')
        if not path.endswith("/messages"):
            return self.answer(404, "application/json", b"{}")
        usage = dict(input_tokens=10, cache_creation_input_tokens=0, cache_read_input_tokens=0, output_tokens=1)
        model = req.get("model", "m") if isinstance(req, dict) else "m"
        if isinstance(req, dict) and req.get("stream"):
            return self.answer(200, "text/event-stream", sse(model, usage))
        msg = dict(id="msg_benchwiring_%04d" % len(REQS), type="message", role="assistant", model=model, content=[dict(type="text", text="ok")],
                   stop_reason="end_turn", stop_sequence=None, usage=usage)
        self.answer(200, "application/json", json.dumps(msg).encode())


def step(name):
    """The script (run: |) of the workflow's step NAME, as the file has it."""
    text = open(FLOW, encoding="utf-8").read()
    at = text.index("      - name: %s\n" % name)
    end = text.find("\n      - ", at + 1)
    block = text[at:end if end > 0 else len(text)]
    mark = "        run: |\n"
    return "\n".join(line[10:] for line in block[block.index(mark) + len(mark):].split("\n")) + "\n"


def bash(script, env, where):
    """One step as GitHub starts it (bash -e FILE): (exit code, what it printed)."""
    path = os.path.join(where, "step.sh")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(script)
    p = subprocess.run(["bash", "-e", path], cwd=ROOT, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=3600)
    return p.returncode, p.stdout.decode("utf-8", "replace")


def pieces(text, n=16):
    return [text[i:i + n] for i in range(len(text) - n + 1)]


def one(name, base, task, keep):
    """One login's run: the lines to print, and what is not as it must be."""
    var, value = MADE_UP[name]
    other = MADE_UP["token" if name == "key" else "key"][0]
    b64 = base64.b64encode(value.encode()).decode()
    tmp = tempfile.mkdtemp(prefix="bench-login-wiring-")
    home, temp = os.path.join(tmp, "home"), os.path.join(tmp, "runner")
    os.makedirs(home)
    os.makedirs(temp)
    # (the login as the workflow gives it: the one asked for, and the other one set to nothing)
    logins = dict([(var, value), (other, "")])
    env = dict(logins, PATH=os.environ.get("PATH", ""), HOME=home, RUNNER_TEMP=temp, ANTHROPIC_BASE_URL=base, DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1",
               BENCH_RUNS="1", BENCH_TASKS=task, BENCH_SETUPS="claude,fewer")
    for k in ("TMPDIR", "LANG"):
        if os.environ.get(k):
            env[k] = os.environ[k]
    lines, bad = [], []

    def ok(cond, what):
        lines.append("  %s: %s" % ("ok" if cond else "NOT", what))
        if not cond:
            bad.append("%s: %s" % (name, what))

    with LOCK:
        NOW.update(key=MADE_UP["key"][1], token=MADE_UP["token"][1])
        start = len(REQS)
    code, said = bash(step("Run the benchmark"), env, tmp)
    with LOCK:
        reqs = [r for r in REQS[start:] if r["path"].endswith("/messages")]
    work = os.path.join(temp, "bench")
    results = os.path.join(work, "results")
    runs = sorted(os.listdir(results)) if os.path.isdir(results) else []
    lines.append("login %s: the step \"Run the benchmark\" (task %s, one run, claude and fewer): exit %d; the made-up API at %s got %d requests for a reply; results: %s"
                 % (name, task, code, base, len(reqs), ", ".join(runs) or "none"))
    ok(code == 0 and len(runs) == 2, "the step ran to its end and left a result for each of the two setups")
    mine, theirs = ("key_is_ours", "has_bearer") if name == "key" else ("bearer_is_ours", "has_key")
    ok(len(reqs) >= 2 and all(r[mine] for r in reqs), "every request carried the %s (%d of %d)" % (
        "key as x-api-key" if name == "key" else "token as Authorization: Bearer", sum(r[mine] for r in reqs), len(reqs)))
    ok(not any(r[theirs] for r in reqs), "no request carried %s (%d did)" % ("an Authorization" if name == "key" else "an x-api-key", sum(r[theirs] for r in reqs)))
    sp = os.path.join(work, "setup.json")
    setup = open(sp, encoding="utf-8").read() if os.path.exists(sp) else ""
    ok(setup and json.loads(setup).get("login") == name, "setup.json names the login: %s" % (json.loads(setup).get("login") if setup else "no setup.json"))
    ok(value not in setup and not any(p in setup for p in pieces(value)), "setup.json holds the name only, nothing of the login")
    # (the cut: a file planted with the login as it is, in base64, and a piece of each)
    planted = "planted-by-the-wiring-check.txt"
    if os.path.isdir(results):
        with open(os.path.join(results, planted), "w", encoding="utf-8") as f:
            f.write("whole: %s\nbase64: %s\na piece: %s\na piece of the base64: %s\nkept: this line stays\n" % (value, b64, value[7:31], b64[5:29]))
    code2, said2 = bash(step("The results without the login"), dict(logins, PATH=env["PATH"], HOME=home, RUNNER_TEMP=temp), tmp)
    out = os.path.join(temp, "bench-out")
    held, files = [], 0
    for folder, _, names in os.walk(out):
        for n in names:
            files += 1
            data = open(os.path.join(folder, n), "rb").read().decode("latin-1")
            if any(p in data for p in pieces(value) + pieces(b64)) or any(p in n for p in pieces(value)):
                held.append(os.path.relpath(os.path.join(folder, n), out))
    pp = os.path.join(out, "results", planted)
    after = open(pp, encoding="utf-8").read() if os.path.exists(pp) else ""
    lines.append("login %s: the step \"The results without the login\": exit %d; the folder the upload takes holds %d files" % (name, code2, files))
    ok(code2 == 0 and os.path.exists(os.path.join(out, "setup.json")) and all(os.path.exists(os.path.join(out, "results", r)) for r in runs),
       "the step ran to its end, and the folder the upload takes holds setup.json and each run's result")
    ok("kept: this line stays" in after and value not in after and b64 not in after, "the planted file came out without the login (as it is, and in base64), its other line kept")
    ok(files > 0 and not held, "no file of that folder holds the login or a piece of it of 16 characters or more%s" % (": " + ", ".join(held) if held else ""))
    ok(not any(p in said + said2 for p in pieces(value) + pieces(b64)), "neither step printed the login")
    if bad:
        mask = lambda s: s.replace(value, "(the login)").replace(b64, "(the login)")
        lines.append("  what the two steps printed, its end:\n%s" % "\n".join("    " + x for x in mask(said + said2).splitlines()[-40:]))
    if keep:
        lines.append("  kept: %s" % tmp)
    else:
        shutil.rmtree(tmp, ignore_errors=True)
    return lines, bad


def main(argv):
    names = [a for a in argv if a in MADE_UP] or ["key", "token"]
    task = argv[argv.index("--task") + 1] if "--task" in argv else "T1"
    if any(a not in MADE_UP and a not in ("--task", "--keep", task) for a in argv):
        print(__doc__.strip().splitlines()[7].strip(), file=sys.stderr)
        return 2
    for prog in ("claude", "fewer", "bash"):
        if not shutil.which(prog):
            print("%s is not on PATH: the check needs what a run needs" % prog, file=sys.stderr)
            return 2
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Api)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    base = "http://127.0.0.1:%d" % srv.server_address[1]
    bad = []
    for name in names:
        lines, b = one(name, base, task, "--keep" in argv)
        print("\n".join(lines), flush=True)
        bad += b
    srv.shutdown()
    print("wiring: all as it must be (%s)" % ", ".join("login " + n for n in names) if not bad else "wiring: NOT as it must be:\n" + "\n".join("  " + b for b in bad))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
