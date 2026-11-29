"""fewer_test_check.py SEARCH PACK WORK: `fewer test` on made-up projects:
- Python with unittest and no pytest (python3 has no pytest, or the project does not use it): a
  failing test file run as its module and the whole suite discovered in tests/; the view shows the
  failure, the exit status is the test's, the output is saved as a run, and the code the failure
  points at follows (the test's lines and the function its line calls), nothing for a passing run;
- a deny rule on the command fewer test finds: not run, one line with the plain command, exit 2;
  an ask rule: the same, saying Claude Code asks; that line runs as it is in bash and zsh: from a
  folder inside the project after cd to the folder it runs in, a word with | or [ ] quoted (go's,
  run with a stand-in go that prints its words);
- `-- COMMAND`: run as given, its exit status kept;
- nothing to run: one line that says how to give the command, exit 2;
- cargo: a tiny crate with one failing test (a scratch CARGO_TARGET_DIR): the panic's place and
  the function its line calls; npm (a test script whose test throws) and go only when they are
  installed, else a line says they are skipped.
Every process gets a made-up HOME and agents' folders (safe_env.py); the programs a project runs
(cargo, rustc, npm, node, go) are linked into a folder of WORK, on its PATH. WORK is a new scratch
folder.
"""
import importlib.util, json, os, shlex, shutil, subprocess, sys

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
SEARCH, PACK, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("mcpc", os.path.join(HERE, "mcpc.py"))
mcpc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mcpc)
spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safe_env)
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
HOME = WORK + "/store"
TOOLS = WORK + "/tools"
os.makedirs(HOME)
os.makedirs(TOOLS)
with open(HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = off\n")
fails = []


def ok(cond, what):
    if not cond:
        fails.append(what)
        print("FAIL: " + what, flush=True)


def link(name):
    """The caller's program `name`, linked into TOOLS (on the check's PATH): whether it is there."""
    found = shutil.which(name, path=safe.caller.get("PATH", ""))
    if not found:
        return False
    if not os.path.lexists(os.path.join(TOOLS, name)):
        os.symlink(os.path.realpath(found), os.path.join(TOOLS, name))
    return True


def project(name, files):
    root = os.path.join(WORK, name)
    for rel, text in files.items():
        p = os.path.join(root, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w") as f:
            f.write(text)
    return root


def env_for(root, **more):
    return safe.env(FEWER_HOME=HOME, FEWER_PROJECT=root, FEWER_TEST_NO_PACK="1", FEWER_PACK_BIN=PACK, PATH=":".join(safe_env.SYSTEM_PATH + [TOOLS]), **more)


def test(root, *args, cwd=None, timeout=300, **more):
    r = subprocess.run([SEARCH, "test", *args], cwd=cwd or root, env=env_for(root, **more), capture_output=True, timeout=timeout)
    return r.returncode, r.stdout.decode(), r.stderr.decode()


def runs(root):
    """The runs saved for a project (none yet: 0)."""
    n = 0
    for d in os.listdir(HOME + "/projects") if os.path.isdir(HOME + "/projects") else []:
        p = os.path.join(HOME, "projects", d, "runs.jsonl")
        if os.path.exists(p):
            n += sum(1 for l in open(p) if json.loads(l).get("cwd", "").startswith(os.path.realpath(root)))
    return n


# Python with unittest: python3 on the safe PATH, with no pytest used
PRICE = "TAX = 0.08\n\n\ndef total(p):\n    return round(p * (1 + TAX), 2)\n"
TEST = "import unittest\nfrom calc.price import total\n\n\nclass T(unittest.TestCase):\n    def test_total(self):\n        self.assertEqual(total(10), 10.9)\n\n    def test_zero(self):\n        self.assertEqual(total(0), 0)\n"
py = project("py", {"calc/__init__.py": "", "calc/price.py": PRICE, "tests/__init__.py": "", "tests/test_price.py": TEST})
has_pytest = subprocess.run(["python3", "-c", "import pytest"], env=env_for(py), capture_output=True).returncode == 0
print("python3 %s pytest; the project does not use it" % ("has" if has_pytest else "has no"), flush=True)
code, out, err = test(py, "tests/test_price.py")
print(out)
ok(code == 1 and out.startswith("python3 -m unittest -v tests.test_price: exit 1 after ") and "FAIL: test_total" in out and "AssertionError: 10.8 != 10.9" in out,
   "a failing test file runs as its module, with the test's exit status: %r %r" % (code, out[:300] + err[-300:]))
ok("\nthe code the failures point at (3 lines around each place, and the functions a failing line calls):\n== tests/test_price.py:7\n4\n5 class T(unittest.TestCase):\n6     def test_total(self):\n7         self.assertEqual(total(10), 10.9)\n" in out
   and "\n== calc/price.py:4 total, which tests/test_price.py:7 calls\n4 def total(p):\n5     return round(p * (1 + TAX), 2)\n" in out, "the code the failure points at follows the view: %r" % out[-700:])
ok(runs(py) == 1, "the run is saved: %d" % runs(py))
code, out, err = test(py)
ok(code == 1 and out.startswith("python3 -m unittest discover -s tests -v: exit 1 after ") and "test_zero" in out and "== tests/test_price.py:7" in out, "fewer test alone: the whole suite, discovered in tests/: %r" % out[:300])
code, out, err = test(py, "tests.test_price.T.test_zero")
ok(code == 0 and out.startswith("python3 -m unittest -v tests.test_price.T.test_zero: exit 0 after ") and "the code the failures point at" not in out, "a passing test: exit 0, no code: %r" % out[:300])
code, out, err = test(py, "test_total", cwd=py + "/tests")
ok(code == 1 and out.startswith("in %s:\npython3 -m unittest discover -s tests -v -k test_total: exit 1 " % os.path.realpath(py)), "a test's name from a folder inside: matched by name, run in the project's root, said: %r %r" % (out[:300], err[-200:]))
# the permission rules: a deny rule and an ask rule on the command fewer test finds
os.makedirs(py + "/.claude")
before = runs(py)
for kind, rule, said in (("deny", "Bash(python3 -m unittest:*)", "denies this command: python3 -m unittest -v tests.test_price"),
                         ("ask", "Bash(python3:*)", "says Claude Code asks you first; run the command itself, so that it asks: python3 -m unittest -v tests.test_price")):
    with open(py + "/.claude/settings.local.json", "w") as f:
        json.dump({"permissions": {kind: [rule], "allow": ["Bash(fewer:*)"]}}, f)
    code, out, err = test(py, "tests/test_price.py")
    ok(code == 2 and out == "" and err.startswith("fewer test: not run: your permission rule %s (in " % rule) and err.rstrip("\n").endswith(said) and err.count("\n") == 1,
       "a %s rule: not run, one line with the plain command: %r %r" % (kind, code, err))
# that line, run as it is in bash and zsh: from tests/, after cd to the root it runs in (in tests/
# the command alone failed: "Start directory is not importable")
shells = [sh for sh in ("/bin/bash", "/bin/zsh") if os.path.exists(sh)]
code, out, err = test(py, "test_total", cwd=py + "/tests")
line = err.rstrip("\n").split("so that it asks: ")[-1]
ok(code == 2 and line == "cd %s && python3 -m unittest discover -s tests -v -k test_total" % shlex.quote(os.path.realpath(py)), "an ask rule, from tests/: the command after cd to the root: %r" % err)
for sh in shells:
    r = subprocess.run([sh, "-c", line], cwd=py + "/tests", env=env_for(py), capture_output=True)
    ok(r.returncode == 1 and "FAIL: test_total" in r.stderr.decode() and "Ran 1 test" in r.stderr.decode(), "%s runs that line in tests/: %r" % (sh, r.stderr.decode()[-300:]))
ok(runs(py) == before, "nothing run under a deny or ask rule")
# a word with | or [ ] quoted (bash and zsh took TestA|TestB for a pipe): go's, never run here, its
# line run with a stand-in go that prints its words
stub = WORK + "/stub"
os.makedirs(stub)
with open(stub + "/go", "w") as f:
    f.write("#!/bin/sh\nprintf '%s\\n' \"$@\"\n")
os.chmod(stub + "/go", 0o755)
gq = project("goq", {"go.mod": "module example.com/m\n\ngo 1.21\n", "add_test.go": "package m\n", ".claude/settings.local.json": json.dumps({"permissions": {"ask": ["Bash(go test:*)"]}})})
code, out, err = test(gq, "TestA", "TestB/[1]")
line = err.rstrip("\n").split("so that it asks: ")[-1]
ok(code == 2 and line == "go test -run 'TestA|TestB/[1]' ./...", "an ask rule on go test: the test names in one quoted word: %r" % err)
for sh in shells:
    r = subprocess.run([sh, "-c", line], cwd=gq, env=dict(env_for(gq), PATH=":".join([stub] + safe_env.SYSTEM_PATH)), capture_output=True)
    ok(r.returncode == 0 and r.stdout.decode() == "test\n-run\nTestA|TestB/[1]\n./...\n", "%s runs that line as it is: %r %r" % (sh, r.stdout.decode(), r.stderr.decode()[-200:]))
os.remove(py + "/.claude/settings.local.json")
# -- COMMAND: as given
code, out, err = test(py, "--", "python3", "-c", "print('made up'); raise SystemExit(3)")
ok(code == 3 and out.startswith("python3 -c print('made up'); raise SystemExit(3): exit 3 after ") and "\nmade up" in out, "-- COMMAND runs as given: %r %r" % (code, out[:300]))
# nothing to run
empty = project("empty", {"README.md": "# notes\n"})
code, out, err = test(empty)
ok(code == 2 and out == "" and err.startswith("fewer test: found no tests to run in ") and err.rstrip("\n").endswith(" test -- COMMAND") and err.count("\n") == 1, "nothing found: one line, exit 2: %r" % err)
# cargo: a crate with one failing test (its own target folder in WORK)
if link("cargo") and link("rustc"):
    crate = project("crate", {"Cargo.toml": "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
                              "src/lib.rs": "pub fn add(a: i32, b: i32) -> i32 {\n    a - b\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn adds() {\n        assert_eq!(add(1, 2), 3);\n    }\n}\n"})
    more = dict(CARGO_TARGET_DIR=WORK + "/cargo-target", CARGO_HOME=WORK + "/cargo-home")
    for k in ("RUSTUP_HOME", "RUSTUP_TOOLCHAIN"):
        if safe.caller.get(k):
            more[k] = safe.caller[k]
    if "RUSTUP_HOME" not in more and os.path.isdir(os.path.join(safe_env.REAL_HOME, ".rustup")):
        more["RUSTUP_HOME"] = os.path.join(safe_env.REAL_HOME, ".rustup")
    code, out, err = test(crate, **more)
    print(out)
    ok(code == 101 and out.startswith("cargo test: exit 101 after ") and "panicked at src/lib.rs:11:9" in out, "cargo: the failing test, cargo's exit status: %r %r" % (code, out[-600:] + err[-300:]))
    ok("\n== src/lib.rs:11\n8\n9     #[test]\n10     fn adds() {\n11         assert_eq!(add(1, 2), 3);\n12     }\n13 }\n" in out
       and "\n== src/lib.rs:1 add, which src/lib.rs:11 calls\n1 pub fn add(a: i32, b: i32) -> i32 {\n2     a - b\n3 }\n" in out, "cargo: the panic's place and the function it calls: %r" % out[-500:])
    code, out, err = test(crate, "adds", **more)
    ok(code == 101 and out.startswith("cargo test adds: exit 101 "), "cargo: a test's name as cargo's filter: %r" % out[:200])
else:
    print("cargo: skipped (not installed)")
# npm: a test script whose test throws (no network: no packages)
if link("npm") and link("node"):
    js = project("js", {"package.json": json.dumps({"name": "t", "version": "1.0.0", "scripts": {"test": "node test.js"}}),
                        "sum.js": "function sum(a, b) {\n  return a - b;\n}\nmodule.exports = { sum };\n",
                        "test.js": "const { sum } = require('./sum');\nfunction check() {\n  if (sum(1, 2) !== 3) throw new Error('sum(1, 2) is ' + sum(1, 2));\n}\ncheck();\n"})
    code, out, err = test(js, npm_config_cache=WORK + "/npm-cache", npm_config_update_notifier="false")
    print(out)
    ok(code == 1 and out.startswith("npm test: exit 1 after ") and "Error: sum(1, 2) is -1" in out, "npm: the test script fails with its status: %r %r" % (code, out[:400] + err[-300:]))
    ok("\n== test.js:3,5\n1 const { sum } = require('./sum');\n" in out and "\n== sum.js:1 sum, which test.js:3 calls\n1 function sum(a, b) {\n2   return a - b;\n3 }\n" in out, "npm: the stack's places and the function the line calls: %r" % out[-600:])
else:
    print("npm: skipped (not installed)")
if link("go"):
    gp = project("go", {"go.mod": "module example.com/m\n\ngo 1.21\n", "add.go": "package m\n\nfunc Add(a, b int) int {\n\treturn a - b\n}\n",
                        "add_test.go": "package m\n\nimport \"testing\"\n\nfunc TestAdd(t *testing.T) {\n\tif got := Add(1, 2); got != 3 {\n\t\tt.Errorf(\"Add(1, 2) = %d, want 3\", got)\n\t}\n}\n"})
    code, out, err = test(gp, GOCACHE=WORK + "/go-cache", GOPATH=WORK + "/go-path", GOFLAGS="-mod=mod", GOTOOLCHAIN="local")
    print(out)
    ok(code == 1 and out.startswith("go test ./...: exit 1 after ") and "\n== add_test.go:7" in out and "\n== add.go:3 Add, which add_test.go:6 calls" in out, "go: the failing test's place and the function it calls: %r %r" % (out[-600:], err[-300:]))
else:
    print("go: skipped (not installed)")
print("FAILED: %d" % len(fails) if fails else "ALL PASSED")
sys.exit(1 if fails else 0)
