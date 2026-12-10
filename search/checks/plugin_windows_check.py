"""plugin_windows_check.py RELEASE CLAUDE WORK: Fewer's Claude Code plugin on a real Windows
machine, /fewer-install end to end. Windows only, as an administrator: the GitHub workflow
plugin-windows (.github/workflows/plugin-windows.yml) runs it on windows-2022.

CLAUDE: claude.exe as Claude Code's own installer put it (made with 2.1.332). RELEASE: a folder
laid out as Fewer's release for Windows, made from this checkout as release.yml makes it:
fewer-x86_64-pc-windows-msvc.zip (fewer.exe and fewer-pack.exe), install.ps1 (get.ps1) and
SHA256SUMS. WORK: a new folder for the check.

Every process gets a made-up user inside WORK: USERPROFILE, HOME, HOMEDRIVE and HOMEPATH,
APPDATA, LOCALAPPDATA, TEMP and CLAUDE_CONFIG_DIR; its %USERPROFILE%\\.local\\bin holds claude.exe
(copied there, where Claude Code's installer puts it) and is first on PATH, then only the
system's folders and Git's (Claude Code on Windows needs Git Bash). Claude Code talks to a
made-up API on 127.0.0.1 (as plugin_check.py's), so no model runs and no key is used.

Nothing comes from the internet's latest release: while the check runs, this machine's
github.com is this checkout. The plugin runs its one-line install as on any Windows computer,
`irm https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1 | iex` in
Windows PowerShell; the check points github.com at 127.0.0.1 in the hosts file and answers
there over HTTPS (with a certificate from a made-up authority this machine trusts for the
check), serving RELEASE at the release's own URLs; the hosts line and the authority are taken
out again at the end. Neither Fewer nor its plugin has a switch for this.

- the marketplace from this checkout, in the made-up home: `plugin marketplace add`, `plugin
  install fewer@fewer`, listed in plugins/installed_plugins.json and by `plugin list`, on, no
  error; a session loads fewer@fewer with no error and lists /fewer-install, and with no Fewer
  the plugin's line says "Fewer is not installed: /fewer-install";
- /fewer-install with no one to answer (claude -p): runs nothing and says how to install;
- its question shows the one-line install for PowerShell; a No changes nothing: no program in
  .local\\bin, no store, Claude Code's settings.json, agents, commands and MCP servers as they
  were, the user's PATH as it was, nothing asked of github.com, no model request;
- a Yes runs the install line: github.com is asked for install.ps1 (this checkout's get.ps1),
  the zip and SHA256SUMS, nothing else; fewer.exe in .local\\bin is the one built here and says
  this checkout's version; Fewer's store says it is on, installed from the release into
  .local\\bin; in the made-up Claude Code folder, settings.json has Fewer's hooks (this fewer.exe)
  and lean agent, Fewer's agents' files are there and the MCP server fewer is registered; the
  plugin says Fewer is installed and to open a new chat; no model request;
- a new chat: the plugin's line is the line Fewer wrote (Fewer's start hook counts it); the parts
  of its first request and their sizes are printed (the start on Windows: nothing is checked there);
- /fewer-install again: Fewer is installed already, it names fewer update, asks nothing and
  runs nothing;
- the benchmark's allowed tools on Windows (bench/bench.py, as its runs pass them): the made-up
  model's PowerShell call, which a `claude -p` with no rule for it refuses, goes through with
  them: `fewer --version` with a Fewer setup's settings file (it says this checkout's version),
  `git init` with the other setups' --allowedTools (the folder is made).
It prints the Claude Code version it ran and how long the Yes took.
"""
import ctypes, datetime, hashlib, http.server, importlib.util, json, os, queue, re, shutil, socket, ssl, subprocess, sys, threading, time, traceback, zipfile

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
if sys.platform != "win32":
    raise SystemExit("plugin_windows_check: Windows only (.github/workflows/plugin-windows.yml runs it)")
import winreg  # noqa: E402

# (Fewer's install prints check marks; a GitHub log on Windows is not UTF-8 by itself)
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
RELEASE, CLAUDE_SRC, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
if not ctypes.windll.shell32.IsUserAnAdmin():
    raise SystemExit("plugin_windows_check: run it as an administrator (it points this machine's github.com at itself)")
if os.path.exists(WORK) and os.listdir(WORK):
    raise SystemExit("plugin_windows_check: WORK must be a new folder: %s" % WORK)

PS1_URL = "https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1"
PS_LINE = '$env:FEWER_YES = "1"; irm ' + PS1_URL + " | iex"
DOWNLOAD = "/hazemdawahi/fewer/releases/latest/download/"
ZIP = "fewer-x86_64-pc-windows-msvc.zip"
YES = "Yes, install Fewer"
NOT_INSTALLED = "Fewer is not installed: /fewer-install"
INSTALLED = "Fewer is installed. Open a new chat to use it: a chat keeps the setup it began with."
fewer_version = re.search(r'^version = "([^"]+)"', open(os.path.join(REPO, "search", "Cargo.toml")).read(), re.M).group(1)
plugin_version = json.load(open(os.path.join(REPO, "plugin", ".claude-plugin", "plugin.json"))).get("version", "")
fails = []
checks = 0


class Stop(Exception):
    """The check cannot go on (said with the failures)."""


def ok(cond, what):
    global checks
    checks += 1
    if not cond:
        fails.append(what)


def step(what):
    print("plugin_windows_check: %s" % what, flush=True)


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def load(path):
    try:
        return json.loads(read(path))
    except ValueError:
        return None


def said(text):
    """A command's text as the plugin wrote it (Claude Code may put the plugin's name first)."""
    text = text or ""
    return text[len("fewer: "):] if text.startswith("fewer: ") else text


def sha(data):
    return hashlib.sha256(data).hexdigest()


# ---------------------------------------------------------------------------- a made-up API
# (plugin_check.py's, without its sizes and helpers: every reply says "ok", but a message that
# begins with PS_CALL, whose first reply is one call of the PowerShell tool with the command
# that follows it)
REQS = []
PS_CALL = "Run this in the PowerShell tool: "


def parts_sizes(req):
    """The parts of a request, each with its size in characters and in tokens estimated as
    characters / 3.6 (an estimate: the API counts them): each system block, each tool (its
    description and its input schema; deferred if it says so), each block of each message.
    Printed only, for the start's sizes on Windows; it checks nothing."""
    def est(n):
        return "%d chars, ~%d tokens est." % (n, n / 3.6)
    system = req.get("system") or []
    system = [dict(text=system)] if isinstance(system, str) else system
    lines = []
    for i, s in enumerate(system):
        t = s.get("text", "") if isinstance(s, dict) else ""
        lines.append("system block %d: %s: %s" % (i + 1, est(len(t)), json.dumps(t[:60])))
    for t in req.get("tools") or []:
        d, schema = t.get("description", ""), json.dumps(t.get("input_schema"), separators=(",", ":"), ensure_ascii=False)
        lines.append("tool %s: description %d chars, input schema %d chars; %s%s" % (t.get("name"), len(d), len(schema), est(len(json.dumps(t, separators=(",", ":"), ensure_ascii=False))), "; deferred" if t.get("defer_loading") else ""))
    for i, m in enumerate(req.get("messages") or []):
        c = m.get("content")
        for k, b in enumerate([dict(type="text", text=c)] if isinstance(c, str) else c or []):
            t = b.get("text", "") if b.get("type") == "text" else json.dumps(b)
            lines.append("message %d block %d (%s): %s: %s" % (i + 1, k + 1, m.get("role"), est(len(t)), json.dumps(t[:60])))
    total = sum(len(s.get("text", "")) for s in system if isinstance(s, dict)) + len(json.dumps(req.get("tools") or [], separators=(",", ":"), ensure_ascii=False))
    lines.append("system and tools together: %s" % est(total))
    return lines


def reply_to(req):
    names = [t.get("name") for t in req.get("tools") or []]
    msgs = json.dumps(req.get("messages"))
    m = re.search(re.escape(PS_CALL) + r'([^"\\]+)', msgs)
    if m and "PowerShell" in names and '"tool_result"' not in msgs:
        # (an id as the API makes them, each its own)
        return dict(type="tool_use", id="toolu_01WindowsPowerShellCall%04d" % len(REQS), name="PowerShell", input=dict(command=m.group(1), description="the check's call")), "tool_use"
    return dict(type="text", text="ok"), "end_turn"


def sse(model, block, stop):
    usage = dict(input_tokens=1, output_tokens=1)
    tool = block["type"] == "tool_use"
    ev = [
        ("message_start", dict(type="message_start", message=dict(id="msg_windows_%04d" % len(REQS), type="message", role="assistant", model=model, content=[], stop_reason=None, stop_sequence=None, usage=usage))),
        ("content_block_start", dict(type="content_block_start", index=0, content_block=dict(block, input=dict()) if tool else dict(type="text", text=""))),
        ("content_block_delta", dict(type="content_block_delta", index=0, delta=dict(type="input_json_delta", partial_json=json.dumps(block["input"])) if tool else dict(type="text_delta", text=block["text"]))),
        ("content_block_stop", dict(type="content_block_stop", index=0)),
        ("message_delta", dict(type="message_delta", delta=dict(stop_reason=stop, stop_sequence=None), usage=dict(output_tokens=1))),
        ("message_stop", dict(type="message_stop")),
    ]
    return "".join("event: %s\ndata: %s\n\n" % (n, json.dumps(d)) for n, d in ev).encode()


class Quiet(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def answer(self, code, kind, data):
        self.send_response(code)
        self.send_header("content-type", kind)
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(data)


class Api(Quiet):
    def do_GET(self):
        self.answer(404, "application/json", b"{}")

    def do_POST(self):
        n = int(self.headers.get("content-length") or 0)
        body = self.rfile.read(n).decode("utf-8", "replace")
        if self.path.split("?")[0].endswith("/count_tokens"):
            return self.answer(200, "application/json", json.dumps(dict(input_tokens=1)).encode())
        try:
            req = json.loads(body)
        except ValueError:
            req = dict()
        block, stop = reply_to(req)
        REQS.append(req)
        model = req.get("model", "m")
        if req.get("stream"):
            return self.answer(200, "text/event-stream", sse(model, block, stop))
        msg = dict(id="msg_windows_%04d" % len(REQS), type="message", role="assistant", model=model, content=[block], stop_reason=stop, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1))
        self.answer(200, "application/json", json.dumps(msg).encode())


api = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Api)
threading.Thread(target=api.serve_forever, daemon=True).start()

# ---------------------------------------------------------------------------- github.com, this checkout
# (what it was asked, each (method, path, status); TLS handshakes that failed)
GH = []
TLS_ERRORS = []
SERVED = dict()
for name in (ZIP, "install.ps1", "SHA256SUMS"):
    with open(os.path.join(RELEASE, name), "rb") as f:
        SERVED[name] = f.read()
with open(os.path.join(REPO, "get.ps1"), "rb") as f:
    GET_PS1 = f.read()


class GitHub(Quiet):
    """The release's downloads, as github.com serves them (application/octet-stream)."""

    def reply(self):
        path = self.path.split("?")[0]
        data = SERVED.get(path[len(DOWNLOAD):]) if path.startswith(DOWNLOAD) and self.command == "GET" else None
        GH.append((self.command, self.path, 404 if data is None else 200))
        if data is None:
            return self.answer(404, "text/plain", b"Not Found")
        self.answer(200, "application/octet-stream", data)

    do_GET = do_HEAD = do_POST = reply


class Tls(http.server.ThreadingHTTPServer):
    """An HTTPS server whose handshake runs in each connection's own thread."""

    context = None

    def finish_request(self, request, client_address):
        request.settimeout(60)
        try:
            conn = self.context.wrap_socket(request, server_side=True)
        except OSError as e:
            TLS_ERRORS.append(str(e))
            return
        try:
            self.RequestHandlerClass(conn, client_address, self)
        except OSError as e:
            TLS_ERRORS.append(str(e))
        finally:
            try:
                conn.close()
            except OSError:
                pass


def made_up_authority(folder):
    """A certificate authority made for the check, and github.com's certificate signed by it:
    (the authority's certificate file, the chain and key files for the server, its SHA-1)."""
    from cryptography import x509
    from cryptography.hazmat.primitives import hashes, serialization
    from cryptography.hazmat.primitives.asymmetric import rsa
    from cryptography.x509.oid import ExtendedKeyUsageOID, NameOID

    os.makedirs(folder)
    now = datetime.datetime.now(datetime.timezone.utc)
    start, end = now - datetime.timedelta(hours=1), now + datetime.timedelta(days=1)
    usage = dict(content_commitment=False, data_encipherment=False, key_agreement=False, encipher_only=False, decipher_only=False)
    ca_key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    ca_name = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, "Fewer plugin_windows_check (made up for the check)")])
    ca = (x509.CertificateBuilder().subject_name(ca_name).issuer_name(ca_name).public_key(ca_key.public_key())
          .serial_number(x509.random_serial_number()).not_valid_before(start).not_valid_after(end)
          .add_extension(x509.BasicConstraints(ca=True, path_length=0), critical=True)
          .add_extension(x509.KeyUsage(digital_signature=True, key_encipherment=False, key_cert_sign=True, crl_sign=True, **usage), critical=True)
          .add_extension(x509.SubjectKeyIdentifier.from_public_key(ca_key.public_key()), critical=False)
          .sign(ca_key, hashes.SHA256()))
    key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    leaf = (x509.CertificateBuilder().subject_name(x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, "github.com")])).issuer_name(ca_name)
            .public_key(key.public_key()).serial_number(x509.random_serial_number()).not_valid_before(start).not_valid_after(end)
            .add_extension(x509.SubjectAlternativeName([x509.DNSName("github.com")]), critical=False)
            .add_extension(x509.BasicConstraints(ca=False, path_length=None), critical=True)
            .add_extension(x509.KeyUsage(digital_signature=True, key_encipherment=True, key_cert_sign=False, crl_sign=False, **usage), critical=True)
            .add_extension(x509.ExtendedKeyUsage([ExtendedKeyUsageOID.SERVER_AUTH]), critical=False)
            .add_extension(x509.AuthorityKeyIdentifier.from_issuer_public_key(ca_key.public_key()), critical=False)
            .sign(ca_key, hashes.SHA256()))
    ca_file, chain, key_file = (os.path.join(folder, n) for n in ("authority.cer", "github.pem", "github.key"))
    with open(ca_file, "wb") as f:
        f.write(ca.public_bytes(serialization.Encoding.DER))
    with open(chain, "wb") as f:
        f.write(leaf.public_bytes(serialization.Encoding.PEM) + ca.public_bytes(serialization.Encoding.PEM))
    with open(key_file, "wb") as f:
        f.write(key.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.TraditionalOpenSSL, serialization.NoEncryption()))
    return ca_file, chain, key_file, ca.fingerprint(hashes.SHA1()).hex()


HOSTS = os.path.join(os.environ["SYSTEMROOT"], "System32", "drivers", "etc", "hosts")
HOSTS_LINE = b"127.0.0.1 github.com # plugin_windows_check: this checkout's release, for the check only"


def flush_dns():
    subprocess.run(["ipconfig", "/flushdns"], stdin=subprocess.DEVNULL, capture_output=True)


# ---------------------------------------------------------------------------- the made-up user
home = os.path.join(WORK, "home")
local_bin = os.path.join(home, ".local", "bin")
claude_dir = os.path.join(home, ".claude")
store = os.path.join(home, ".fewer")
appdata, localappdata = os.path.join(home, "AppData", "Roaming"), os.path.join(home, "AppData", "Local")
tmp = os.path.join(WORK, "tmp")
proj = os.path.join(WORK, "proj")
for d in (local_bin, claude_dir, appdata, localappdata, tmp, proj):
    os.makedirs(d)
claude = os.path.join(local_bin, "claude.exe")
shutil.copy2(CLAUDE_SRC, claude)
root = os.environ["SYSTEMROOT"]
SYSTEM = ["SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "COMSPEC", "PATHEXT", "OS", "PROCESSOR_ARCHITECTURE", "PROCESSOR_IDENTIFIER", "PROCESSOR_LEVEL",
          "PROCESSOR_REVISION", "NUMBER_OF_PROCESSORS", "PROGRAMDATA", "PROGRAMFILES", "PROGRAMFILES(X86)", "PROGRAMW6432", "COMMONPROGRAMFILES",
          "COMMONPROGRAMFILES(X86)", "COMMONPROGRAMW6432", "ALLUSERSPROFILE", "PUBLIC", "USERNAME", "USERDOMAIN", "COMPUTERNAME"]
PATH = [local_bin, os.path.join(root, "System32"), root, os.path.join(root, "System32", "Wbem"), os.path.join(root, "System32", "WindowsPowerShell", "v1.0"),
        os.path.join(root, "System32", "OpenSSH"), os.path.join(os.environ.get("PROGRAMFILES", r"C:\Program Files"), "Git", "cmd")]
drive, rest = os.path.splitdrive(home)
ENV = {k: os.environ[k] for k in SYSTEM if k in os.environ}
ENV.update(USERPROFILE=home, HOME=home, HOMEDRIVE=drive, HOMEPATH=rest, APPDATA=appdata, LOCALAPPDATA=localappdata, TEMP=tmp, TMP=tmp, PATH=";".join(PATH),
           CLAUDE_CONFIG_DIR=claude_dir, ANTHROPIC_API_KEY="made-up-key-for-the-made-up-api", ANTHROPIC_BASE_URL="http://127.0.0.1:%d" % api.server_address[1],
           CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1", DISABLE_ERROR_REPORTING="1")


def run_claude(args, timeout=300, **more):
    n = len(REQS)
    r = subprocess.run([claude, *args], cwd=proj, env=dict(ENV, **more), stdin=subprocess.DEVNULL, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=timeout)
    return r.returncode, r.stdout, r.stderr, len(REQS) - n


# (the band asked for as the VS Code extension asks for it: plugin_check.py's)
BAND_PROPS = dict(hasSurvey=False, isCollapsed=False, isWorking=False, maxRows=10, bodyColumns=95, scroll=dict(offset=0, bodyRows=10), view=dict())


def shown(tree):
    """The texts a drawing shows: each element's string children, joined."""
    if isinstance(tree, list):
        return [t for v in tree for t in shown(v)]
    if not isinstance(tree, dict):
        return []
    kids = tree.get("children")
    own = "".join(k for k in kids if isinstance(k, str)) if isinstance(kids, list) else ""
    return ([own] if own.strip() else []) + [t for v in tree.values() for t in shown(v)]


class Session:
    """A session the way the VS Code extension and the Agent SDK run Claude Code (plugin_check.py's
    sdk() and Chat): stream-json in and out, its questions sent here (--permission-prompt-tool
    stdio); each AskUserQuestion answered with `answer` (None: refused), any other tool refused."""

    def __init__(self, name, answer=None, seconds=300):
        self.debug = os.path.join(WORK, "debug-%s.txt" % name)
        self.errf = open(os.path.join(WORK, "stderr-%s.txt" % name), "w+b")
        self.answer = answer
        self.asked = []
        self.invalidates = 0
        self.rid = 0
        self.p = subprocess.Popen([claude, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--permission-prompt-tool", "stdio", "--debug-file", self.debug],
                                  cwd=proj, env=ENV, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errf)
        self.timer = threading.Timer(seconds, self.p.kill)
        self.timer.start()
        self.out = queue.Queue()
        threading.Thread(target=self.reader, daemon=True).start()

    def reader(self):
        for line in self.p.stdout:
            self.out.put(line.decode("utf-8", "replace"))
        self.out.put(None)

    def send(self, o):
        self.p.stdin.write((json.dumps(o) + "\n").encode())
        self.p.stdin.flush()

    def wait(self, want, seconds):
        """The next message `want` is true of; None once the session ended, or after `seconds`."""
        end = time.time() + seconds
        while True:
            try:
                line = self.out.get(timeout=max(0.01, end - time.time()))
            except queue.Empty:
                return None
            if line is None:
                return None
            try:
                j = json.loads(line)
            except ValueError:
                continue
            req = j.get("request") or {}
            if j.get("type") == "system" and j.get("subtype") == "ui_invalidate":
                self.invalidates += 1
            elif j.get("type") == "control_request" and req.get("subtype") == "can_use_tool":
                inp = dict(req.get("input") or {})
                questions = inp.get("questions") or []
                resp = dict(behavior="deny", message="not now")
                if req.get("tool_name") == "AskUserQuestion":
                    self.asked += [q.get("question", "") for q in questions]
                    if self.answer is not None:
                        inp["answers"] = dict((q.get("question", ""), self.answer) for q in questions)
                        resp = dict(behavior="allow", updatedInput=inp)
                self.send(dict(type="control_response", response=dict(subtype="success", request_id=j.get("request_id"), response=resp)))
            elif want(j):
                return j

    def started(self, seconds=90):
        """Waits for the plugin's session.start hook to settle (the debug log's line)."""
        end = time.time() + seconds
        while time.time() < end and "hooks module fewer@fewer session.start settled" not in read(self.debug):
            time.sleep(0.2)

    def prompt(self, text, seconds=300):
        self.send(dict(type="user", message=dict(role="user", content=[dict(type="text", text=text)])))
        return self.wait(lambda j: j.get("type") == "result", seconds) or dict()

    def band(self):
        self.rid += 1
        rid = "band-%d" % self.rid
        self.send(dict(type="control_request", request_id=rid, request=dict(subtype="ui_render", surface="vscode", component="AbovePrompt", instance_id=rid, props=BAND_PROPS)))
        j = self.wait(lambda j: j.get("type") == "control_response" and (j.get("response") or {}).get("request_id") == rid, 60)
        r = (j or {}).get("response") or {}
        return shown((r.get("response") or {}).get("tree")) if r.get("subtype") == "success" else ["no answer: %r" % (r or j)]

    def close(self):
        try:
            self.p.stdin.close()
        except OSError:
            pass
        self.wait(lambda j: False, 120)
        try:
            self.p.wait(timeout=60)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()
        self.timer.cancel()
        self.errf.seek(0)
        err = self.errf.read().decode("utf-8", "replace")
        self.errf.close()
        return self.p.returncode, err


def fewer_install(name, answer, seconds=300):
    """/fewer-install in a session: what it asked, what it said, and what it asked of the API and
    of github.com."""
    n, g = len(REQS), len(GH)
    t0 = time.time()
    s = Session(name, answer, seconds + 180)
    r = s.prompt("/fewer-install", seconds)
    code, err = s.close()
    return dict(asked=s.asked, result=r.get("result"), subtype=r.get("subtype"), code=code, err=err[-800:], requests=len(REQS) - n, github=fewers(g), took=time.time() - t0)


def fewers(since):
    """What github.com was asked for of Fewer's (hazemdawahi/fewer) since GH[since]."""
    return [g for g in GH[since:] if g[1].startswith("/hazemdawahi/")]


def problems(debug):
    """The debug log's lines that say the fewer mod failed in some way (plugin_check.py's)."""
    text = read(debug)
    mine = [l for l in text.splitlines() if re.search(r"fewer@inline|fewer@fewer|\(fewer\)|fewer \(user|\] fewer: ", l)]
    return text, [l for l in mine if re.search(r"skipped|threw|refused|timed out|did not load|not loaded|crash|withheld|no implementation|fail|error", l, re.I)]


def user_path():
    """The user's own PATH, as Windows keeps it."""
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Environment") as k:
            return winreg.QueryValueEx(k, "Path")[0]
    except OSError:
        return None


def listing(folder):
    return sorted(os.listdir(folder)) if os.path.isdir(folder) else []


def fewer_state():
    """What Fewer's install changes, as it is now."""
    cj = load(os.path.join(claude_dir, ".claude.json")) or dict()
    return dict(programs=[n for n in listing(local_bin) if n.lower() != "claude.exe"], store=os.path.exists(store),
                settings=read(os.path.join(claude_dir, "settings.json")), agents=listing(os.path.join(claude_dir, "agents")),
                commands=listing(os.path.join(claude_dir, "commands")), mcp=json.dumps(cj.get("mcpServers"), sort_keys=True), user_path=user_path())


def hook_commands(settings):
    hooks = (settings or {}).get("hooks") or {}
    return [h.get("command", "") for entries in hooks.values() if isinstance(entries, list) for e in entries if isinstance(e, dict)
            for h in e.get("hooks") or [] if isinstance(h, dict)]


def same_path(a, b):
    return os.path.normcase(os.path.normpath(a or "")) == os.path.normcase(os.path.normpath(b or ""))


# ---------------------------------------------------------------------------- Claude Code and the plugin
code, out, err, _ = run_claude(["--version"])
version = out.strip()
ok(code == 0 and version, "claude --version: %d %r %r" % (code, out, err[-300:]))
step("Claude Code %s, in the made-up home %s" % (version, home))
code, out, err, _ = run_claude(["plugin", "marketplace", "add", REPO])
ok(code == 0, "plugin marketplace add (this checkout): %d %r %r" % (code, out[-500:], err[-500:]))
code, out, err, _ = run_claude(["plugin", "install", "fewer@fewer"])
ok(code == 0, "plugin install fewer@fewer: %d %r %r" % (code, out[-500:], err[-500:]))
registry = read(os.path.join(claude_dir, "plugins", "installed_plugins.json"))
ok('"fewer@fewer"' in registry, "plugin install lists fewer@fewer in the made-up Claude Code folder's plugins/installed_plugins.json: %r" % registry[:300])
code, out, err, _ = run_claude(["plugin", "list", "--json"])
try:
    listed = json.loads(out)
except ValueError:
    listed = []
mine = [p for p in (listed if isinstance(listed, list) else listed.get("plugins", [])) if isinstance(p, dict) and p.get("id") == "fewer@fewer"]
ok(len(mine) == 1 and plugin_version in (mine[0].get("version"), mine[0].get("folderVersion")) and mine[0].get("enabled") is True and not mine[0].get("errors"),
   "plugin list: fewer@fewer, version %s, on, no error: %r" % (plugin_version, mine or out[-500:]))
step("the plugin added from this checkout (plugin marketplace add, plugin install fewer@fewer)")

# ---------------------------------------------------------------------------- github.com here
with open(HOSTS, "rb") as f:
    hosts_was = f.read()
path_was = user_path()
trusted = False
gh = None
took = None
try:
    ca_file, chain, key_file, thumb = made_up_authority(os.path.join(WORK, "authority"))
    r = subprocess.run(["certutil", "-addstore", "-f", "Root", ca_file], stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace")
    trusted = r.returncode == 0
    ok(trusted, "certutil -addstore Root (the made-up authority): %d %r" % (r.returncode, (r.stdout + r.stderr)[-400:]))
    with open(HOSTS, "wb") as f:
        f.write(hosts_was.rstrip(b"\r\n") + b"\r\n" + HOSTS_LINE + b"\r\n")
    flush_dns()
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.maximum_version = ssl.TLSVersion.TLSv1_2
    ctx.load_cert_chain(chain, key_file)
    Tls.context = ctx
    gh = Tls(("127.0.0.1", 443), GitHub)
    threading.Thread(target=gh.serve_forever, daemon=True).start()
    addresses = sorted(set(a[4][0] for a in socket.getaddrinfo("github.com", 443, proto=socket.IPPROTO_TCP)))
    here = addresses == ["127.0.0.1"]
    ok(here, "github.com is 127.0.0.1 on this machine for the check: %r" % addresses)
    ok(SERVED["install.ps1"] == GET_PS1, "the release's install.ps1 is this checkout's get.ps1")
    with zipfile.ZipFile(os.path.join(RELEASE, ZIP)) as z:
        zipped = dict((n, sha(z.read(n))) for n in z.namelist())
    ok(sorted(zipped) == ["fewer-pack.exe", "fewer.exe"], "the release's zip holds fewer.exe and fewer-pack.exe: %r" % sorted(zipped))
    sums = SERVED["SHA256SUMS"].decode()
    ok("%s  %s" % (sha(SERVED[ZIP]), ZIP) in sums, "SHA256SUMS has the zip's own sum: %r" % sums)
    # (Windows PowerShell's irm, as the plugin's line runs it, gets this checkout's install.ps1)
    probe_env = dict(ENV, PSModulePath="%s\\WindowsPowerShell\\Modules;%s\\System32\\WindowsPowerShell\\v1.0\\Modules" % (ENV.get("PROGRAMFILES", r"C:\Program Files"), root))
    r = subprocess.run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", "[Console]::Out.Write((irm %s))" % PS1_URL], cwd=proj, env=probe_env,
                       stdin=subprocess.DEVNULL, capture_output=True, timeout=120)
    probe = r.stdout.decode("utf-8", "replace").replace("\r\n", "\n").strip()
    ready = here and probe == GET_PS1.decode("utf-8", "replace").replace("\r\n", "\n").strip()
    ok(ready, "Windows PowerShell's irm %s gets this checkout's get.ps1: exit %d, %d characters, %r; TLS: %r" % (PS1_URL, r.returncode, len(probe), r.stderr.decode("utf-8", "replace")[-600:], TLS_ERRORS[-3:]))
    if not ready:
        raise Stop("github.com is not this checkout here, so /fewer-install's Yes could reach the internet: the check stopped before /fewer-install")
    probed = len(GH)
    step("github.com is this checkout on this machine (hosts line, made-up authority trusted): irm %s gets get.ps1" % PS1_URL)

    # ------------------------------------------------------------------------ before: no Fewer
    s = Session("first")
    s.started()
    before_band = s.band()
    r = s.prompt("hi")
    code, err = s.close()
    text, bad = problems(s.debug)
    ok("hooks module fewer@fewer loaded" in text, "a session loaded the plugin's mod, fewer@fewer (debug log)")
    ok("$.command.register (fewer): /fewer-install listed" in text, "a session lists /fewer-install (debug log)")
    ok(not bad, "no error of the plugin in the debug log: %r" % bad[:5])
    ok(before_band == [NOT_INSTALLED], "no Fewer: the plugin's line says %r: %r" % (NOT_INSTALLED, before_band))
    ok(r.get("result") == "ok" and code == 0, "a chat with the plugin, the made-up API answering: %r %d %r" % (r.get("result"), code, err[-300:]))
    step("before: the plugin's line says %r" % before_band)

    state = fewer_state()
    code, out, err, n = run_claude(["-p", "/fewer-install"])
    ok(code == 0 and "Nothing was installed" in out and PS_LINE in out and n == 0, "/fewer-install with no one to answer (claude -p): runs nothing, says how: %d %r %r %d requests" % (code, out[-500:], err[-300:], n))
    ok(fewer_state() == state and not fewers(probed), "/fewer-install with no one to answer changed nothing and asked nothing of github.com: %r" % fewers(probed))
    step("/fewer-install with no one to answer: %r" % said(out.strip())[:120])

    # ------------------------------------------------------------------------ a No
    r = fewer_install("no", "No")
    asked = (r["asked"] or [""])[0]
    ok(len(r["asked"]) == 1 and PS_LINE in asked and asked.endswith("?"), "/fewer-install asks once, showing the one-line install for PowerShell: %r" % r["asked"])
    ok(all(w in asked for w in ("in Windows PowerShell", "%USERPROFILE%\\.local\\bin", "Fewer's hooks", "saves your Claude Code chats")), "its question says where it runs and what it changes: %r" % asked)
    ok(said(r["result"]) == "Nothing was installed. To install Fewer yourself, run in PowerShell:\n  " + PS_LINE, "a No: nothing installed, and the line to run: %r" % r["result"])
    after_no = fewer_state()
    ok(after_no == state, "a No changes nothing (programs, store, Claude Code's settings, agents, commands, MCP servers, the user's PATH): %r" % dict((k, (state[k], after_no[k])) for k in state if state[k] != after_no[k]))
    ok(not r["github"] and r["requests"] == 0 and r["code"] == 0, "a No: nothing asked of github.com, no model request: %r" % dict((k, r[k]) for k in ("github", "requests", "code", "err")))
    step("a No: asked once, %r" % said(r["result"]).split("\n")[0])

    # ------------------------------------------------------------------------ a Yes
    r = fewer_install("yes", YES, seconds=900)
    took = r["took"]
    result = said(r["result"])
    want = [("GET", DOWNLOAD + n) for n in ("install.ps1", ZIP, "SHA256SUMS")]
    got = [(m, p) for m, p, _ in r["github"]]
    ok(len(r["asked"]) == 1 and got == want and all(st == 200 for _, _, st in r["github"]), "a Yes runs the install line: github.com asked for install.ps1, the zip and SHA256SUMS: %r" % r["github"])
    ok(result.endswith("\n\n" + INSTALLED), "a Yes: the plugin says Fewer is installed and to open a new chat: %r" % (r["result"] or "")[-1500:])
    ok(r["requests"] == 0 and r["code"] == 0, "a Yes: no model request: %r" % dict((k, r[k]) for k in ("requests", "code", "err")))
    fewer_exe = os.path.join(local_bin, "fewer.exe")
    v = subprocess.run([fewer_exe, "--version"], cwd=proj, env=ENV, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace") if os.path.isfile(fewer_exe) else None
    ok(v is not None and v.returncode == 0 and v.stdout.strip() == "fewer " + fewer_version, "fewer.exe --version in .local\\bin: fewer %s: %r" % (fewer_version, v and (v.returncode, v.stdout, v.stderr[-300:])))
    for n in ("fewer.exe", "fewer-pack.exe"):
        p = os.path.join(local_bin, n)
        ok(os.path.isfile(p) and sha(open(p, "rb").read()) == zipped.get(n), "%s in .local\\bin is the one built here (the release's zip)" % n)
    cfg = read(os.path.join(store, "config"))
    setting = lambda k: (re.search(r"^\s*%s\s*=[ \t]*(.*?)\s*$" % re.escape(k), cfg, re.M) or [None, None])[1]
    ok(setting("savers.on") and not setting("savers.off") and setting("install.from") == "release" and same_path(setting("install.bin"), local_bin),
       "Fewer's store: on, installed from the release into .local\\bin: %r" % cfg[-600:])
    settings = load(os.path.join(claude_dir, "settings.json"))
    cmds = hook_commands(settings)
    this_fewer = os.path.normcase(os.path.join(local_bin, "fewer"))
    ours = [c for c in cmds if this_fewer in os.path.normcase(c.replace('"', "").replace("'", ""))]
    ok((settings or {}).get("agent") == "fewer-lean" and any(c.endswith(" hook start") for c in ours) and len(ours) >= 4,
       "the made-up Claude Code folder's settings.json: Fewer's lean agent and Fewer's hooks (this fewer.exe): %r" % dict(agent=(settings or {}).get("agent"), hooks=cmds))
    agents = listing(os.path.join(claude_dir, "agents"))
    ok(all(a in agents for a in ("fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md")), "Fewer's agents' files in the made-up Claude Code folder: %r" % agents)
    server = ((load(os.path.join(claude_dir, ".claude.json")) or {}).get("mcpServers") or {}).get("fewer") or {}
    ok(same_path(server.get("command"), fewer_exe) and server.get("args") == ["mcp"], "the MCP server fewer registered in the made-up Claude Code folder's .claude.json: %r" % server)
    step("a Yes: the install line ran in %.0f s; %s; the plugin said %r" % (took, v and v.stdout.strip(), result.split("\n")[-1]))

    # ------------------------------------------------------------------------ a new chat: the plugin's line
    first = len(REQS)
    s = Session("after")
    s.started()
    r = s.prompt("hi")
    line_file = os.path.join(store, "line.json")
    band, end = [], time.time() + 150
    # (Fewer's start hook counts the line in the background; the plugin looks every 30 seconds)
    while time.time() < end:
        band = s.band()
        written = (load(line_file) or {}).get("text")
        if written and band == [written]:
            break
        time.sleep(3)
    code, err = s.close()
    written = (load(line_file) or {}).get("text")
    ok(r.get("result") == "ok", "a new chat with Fewer on, the made-up API answering: %r %r" % (r.get("result"), err[-300:]))
    ok(written and written.startswith("Fewer") and written != NOT_INSTALLED and band == [written], "a new chat: the plugin's line is the line Fewer wrote: %r, line.json %r" % (band, read(line_file)[:300]))
    text, bad = problems(s.debug)
    ok(not bad, "no error of the plugin in the new chat's debug log: %r" % bad[:5])
    step("a new chat: the plugin's line says %r" % band)
    # (the start's sizes on Windows, printed: the new chat's first request that carries tools)
    start = next((q for q in REQS[first:] if q.get("tools")), None)
    for line in parts_sizes(start) if start else ["no request with tools"]:
        step("the new chat's first request, %s" % line)

    # ------------------------------------------------------------------------ again: installed already
    r = fewer_install("again", YES)
    ok(not r["asked"] and not r["github"] and said(r["result"]) == "Fewer is installed already (fewer %s). To get the newest version, run in PowerShell:\n  fewer update" % fewer_version,
       "/fewer-install again: installed already, names fewer update, asks nothing, runs nothing: %r" % dict((k, r[k]) for k in ("asked", "result", "github")))
    step("again: %r" % said(r["result"]).split("\n")[0])

    # ------------------------------------------------------------------------ the benchmark's allowed tools
    # (bench/bench.py's rules on Windows, passed as its runs pass them, with its setting sources:
    # a Fewer setup's in a settings file, the other setups' as --allowedTools)
    spec = importlib.util.spec_from_file_location("bench", os.path.join(REPO, "bench", "bench.py"))
    bench = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bench)

    def powershell_call(command, *more):
        """One `claude -p` whose model calls the PowerShell tool once: whether the tool was offered,
        the tools refused, the call's result. (With Git Bash there, 2.1.332 offers its PowerShell
        tool, a preview, when CLAUDE_CODE_USE_POWERSHELL_TOOL=1 or when Anthropic's flag for the
        account says so, as it did in the benchmark's Windows runs; a made-up API has no flags)"""
        n = len(REQS)
        code, out, err, _ = run_claude(["-p", PS_CALL + command, "--output-format", "json", "--setting-sources", "project,local", *more], CLAUDE_CODE_USE_POWERSHELL_TOOL="1")
        try:
            res = json.loads(out)
        except ValueError:
            res = dict()
        offered = any("PowerShell" in [t.get("name") for t in q.get("tools") or []] for q in REQS[n:])
        results = [b for q in REQS[n:] for m in q.get("messages") or [] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        return dict(code=code, offered=offered, refused=[d.get("tool_name") for d in res.get("permission_denials") or []], result=json.dumps(results[-1].get("content")) if results else "", err=err[-300:])

    with open(os.path.join(WORK, "bench-fewer-settings.json"), "w") as f:
        json.dump(bench.fewer_settings(windows=True), f)
    for side, command, rules, done in (
            ("a Fewer setup's settings file", "fewer --version", ["--settings", os.path.join(WORK, "bench-fewer-settings.json")], lambda r: ("fewer " + fewer_version) in r["result"]),
            ("the other setups' --allowedTools", "git init -q bench-probe", ["--allowedTools", *bench.alone_allow("T6", windows=True)], lambda r: os.path.isdir(os.path.join(proj, "bench-probe", ".git")))):
        r = powershell_call(command)
        ok(r["offered"] and r["refused"] == ["PowerShell"] and not done(r), "with no rule, `claude -p` refuses the PowerShell call %r: %r" % (command, r))
        r = powershell_call(command, *rules)
        ok(r["offered"] and r["refused"] == [] and done(r), "bench.py's rules on Windows (%s) let the PowerShell call %r through: %r" % (side, command, r))
        step("bench.py's rules on Windows, %s: PowerShell %r refused %r, said %r" % (side, command, r["refused"], r["result"][:120]))
    # (the rule's other form, for the record: printed, not checked)
    with open(os.path.join(WORK, "bench-space-settings.json"), "w") as f:
        json.dump(dict(permissions=dict(allow=["PowerShell(fewer *)"])), f)
    r = powershell_call("fewer --version", "--settings", os.path.join(WORK, "bench-space-settings.json"))
    step("(PowerShell(fewer *) alone: refused %r, said %r)" % (r["refused"], r["result"][:120]))
except Stop as e:
    fails.append(str(e))
except Exception:
    fails.append("the check stopped: %s" % traceback.format_exc()[-2500:])
finally:
    # (the machine as it was: github.com, the trusted authorities, the user's PATH)
    if gh:
        gh.shutdown()
    with open(HOSTS, "wb") as f:
        f.write(hosts_was)
    flush_dns()
    if trusted:
        subprocess.run(["certutil", "-delstore", "Root", thumb], stdin=subprocess.DEVNULL, capture_output=True)
    if path_was is not None and user_path() != path_was:
        step("(the user's PATH put back as it was: %r)" % user_path())
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Environment", 0, winreg.KEY_SET_VALUE) as k:
            winreg.SetValueEx(k, "Path", 0, winreg.REG_EXPAND_SZ, path_was)
    shutil.rmtree(os.path.join(WORK, "authority"), ignore_errors=True)
    others = sorted(set(p for _, p, _ in GH if not p.startswith("/hazemdawahi/")))
    if others:
        step("(github.com was also asked, not for Fewer: %r)" % others[:10])
    if TLS_ERRORS:
        step("(TLS handshakes that failed: %r)" % TLS_ERRORS[:5])
    api.shutdown()

print("plugin_windows_check: Claude Code %s; Fewer %s; the Yes took %s" % (version, fewer_version, "%.0f s" % took if took is not None else "(not run)"))
if fails:
    print("\n".join("FAIL: " + f for f in fails))
    print("plugin_windows_check: %d of %d checks FAILED" % (len(fails), checks))
    sys.exit(1)
print("plugin_windows_check: all passed (%d checks)" % checks)
