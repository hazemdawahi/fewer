"""pick_check.py SEARCH PACK WORK [BEFORE]: PICK on the benchmark's own helper jobs. PICK is off
unless Fewer's config says `pick = on`; with it a helper that only reads gets, of the files its
job names, the lines that hold the job's terms (pick.rs, ahead.rs pick_ahead). The benchmark's
project is made here (../bench/bench.py make_project, the long tasks' files too) and each job
goes through `fewer hook agent-job`, as Claude Code hands a helper's job to fewer, once with the
switch off and once with it on:
- with the switch on, every line a scored fact is read from is in the job, under its file's own
  line and its own number, for T9's wording as an Explore helper, M1's four helpers
  (general-purpose, five modules each), M2's four agents (workflow-subagent, five modules each)
  and A1's review part as an Explore helper. A task's scored facts (bench.py facts): each
  function that divides unchecked and each that checks first (naming one of those counts
  against the answer), every line of it; and what the task's questions ask: MAX_BATCH's line,
  the first line of retry_policy() and of settle_batch(), the function that calls archive(),
  l04's RATE and l12's OWNER;
- a job that changes files (A1 whole) is byte for byte the same with the switch on and off;
- a job that asks for its files whole and gets the commands that read them all in one step
  (ahead.rs whole_line, 1.3: M2's agents' when their five modules are past one output) has them
  as its last line, and with `whole_reads = off` it has none;
- with BEFORE (a fewer built before PICK), every job with the switch off and `whole_reads = off`
  (1.3's commands left out) is byte for byte what BEFORE gives (the benchmark's jobs name no
  file a Read rule refuses), but for the one thing
  two programs in two places differ in: PATH finds neither here, so each names itself in a
  command by its own whole path (savers.rs me), and that path is read as the word `fewer`.
It prints the characters of each job after the hook, with the switch off and with it on: a job
that PICK makes bigger is said so there, and is no failure (the numbers decide the switch).
Then review jobs (ahead.rs change_asked; 1.3: a workflow's agent's, without the `review_jobs`
line; `review_jobs = off` turns that off): M2's four agents' jobs as a main chat often ends them,
"Do not edit any file.", "Write one line per finding.", "Do not change any files." or "Change
no files.". With `review_jobs = off` such a job counts as one that changes files and gets
Fewer's recipe and no text of its files, with `pick = on` too (with BEFORE, and `whole_reads =
off` too: what the program before PICK gives);
without the line, the parts with the job's terms, and with `pick = on` PICK's lines, every line
of every scored fact in them; `review_jobs = on` gives a workflow's agent what no line gives. The
benchmark's own jobs, and a job that changes files, are byte for byte the same with
`review_jobs` on, off and without its line.
Every process gets a made-up HOME and agents' folders (safe_env.py); WORK is a new scratch folder.
"""
import importlib.util, json, os, subprocess, sys

if len(sys.argv) not in (4, 5):
    raise SystemExit(__doc__)
SEARCH, PACK, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
BEFORE = os.path.abspath(sys.argv[4]) if len(sys.argv) == 5 else None
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("mcpc", os.path.join(HERE, "mcpc.py"))
mcpc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mcpc)
spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safe_env)
spec = importlib.util.spec_from_file_location("bench", os.path.join(HERE, "..", "..", "bench", "bench.py"))
bench = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bench)
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
# (a store for each program: the one before PICK never reads what this one wrote)
PROJ, HOME, HOME_B = WORK + "/proj", WORK + "/store", WORK + "/store-before"
facts = bench.make_project(PROJ, long=True)
os.makedirs(HOME)
os.makedirs(HOME_B)
fails = []


def ok(cond, what):
    if not cond:
        fails.append(what)
        print("FAIL: " + what, flush=True)


def job_of(prompt, kind, config, program=SEARCH, home=HOME):
    """A helper's job after `program hook agent-job` (the Agent tool's call, as Claude Code
    sends it before the helper starts) under `config`, the whole of Fewer's config file: the
    hook's output as it is, and the job in it (the job as it was when the hook says nothing)."""
    with open(home + "/config", "w") as f:
        f.write(config)
    call = dict(tool_name="Agent", permission_mode="default", tool_input=dict(description="review", prompt=prompt, subagent_type=kind))
    env = safe.env(FEWER_HOME=home, FEWER_PROJECT=PROJ, FEWER_TEST_NO_PACK="1", FEWER_PACK_BIN=PACK)
    r = subprocess.run([program, "hook", "agent-job"], input=json.dumps(call).encode(), cwd=PROJ, env=env, capture_output=True)
    try:
        job = json.loads(r.stdout)["hookSpecificOutput"]["updatedInput"]["prompt"] if r.stdout else prompt
    except (ValueError, KeyError, TypeError):
        job = None
    ok(r.returncode == 0 and job is not None, "hook agent-job gives a %s helper's job (%r): exit %d, %r %r" % (kind, prompt[:50], r.returncode, r.stdout[:200], r.stderr[:300]))
    return r.stdout, job or prompt


def by_name(out, program):
    """A hook's output with the word `fewer` where `program` names itself in a command by its
    own whole path, quoted when the path needs it (PATH finds no fewer here: savers.rs me)."""
    text = out.decode()
    for own in ("'%s'" % program, program):
        text = text.replace(own, "fewer")
    return text


# the benchmark's helper jobs. T9's wording is a job as it stands; M1's main chat and M2's
# workflow hand each of four helpers five modules, with the task's own words for the report;
# A1's helper gets the whole job, and its review part alone is a job that only reads
T9, m1, m2, a1 = (bench.TASKS[t] for t in ("T9", "M1", "M2", "A1"))
m1_report = m1[m1.index("every function in them"):m1.index(" Then give")]
m2_report = m2[m2.index("every function in them"):m2.index(" Then give")]
a1_job = a1[a1.index("The job: ") + len("The job: "):]
a1_review = a1[a1.index("review ledger/l01.py"):].replace("(3) ", "", 1)
a1_review = a1_review[0].upper() + a1_review[1:]
FIVES = ((1, 5), (6, 10), (11, 15), (16, 20))
# (a job's name here, its words, the helper's kind, the task whose scored facts it is checked
# against (none: a job that changes files), the modules it reads)
JOBS = [("T9 as Explore", T9, "Explore", "T9", ["calc/n%02d.py" % i for i in range(1, 21)])]
for a, b in FIVES:
    JOBS.append(("M1 helper n%02d-n%02d" % (a, b), "Read calc/n%02d.py to calc/n%02d.py whole (not with grep) and report %s" % (a, b, m1_report), "general-purpose", "M1",
                 ["calc/n%02d.py" % i for i in range(a, b + 1)]))
for a, b in FIVES:
    JOBS.append(("M2 agent l%02d-l%02d" % (a, b), "Read ledger/l%02d.py to ledger/l%02d.py whole (not with grep) and report %s" % (a, b, m2_report), "workflow-subagent", "M2",
                 ["ledger/l%02d.py" % i for i in range(a, b + 1)]))
# (A1's report is scored as L1's last message: bench.py score)
JOBS.append(("A1's review as Explore", a1_review, "Explore", "L1", ["ledger/l%02d.py" % i for i in range(1, bench.LONG_FILES + 1)]))
JOBS.append(("A1 whole (it changes)", a1_job, "general-purpose", None, []))


def numbered(file, first, last=None):
    """The lines of a project file from its line `first` to the next line `last` (`first` alone
    without one), each as a view shows it: its number, a space, its text."""
    with open(os.path.join(PROJ, file)) as f:
        lines = f.read().split("\n")
    a = lines.index(first)
    b = lines.index(last, a) if last else a
    return ["%d %s" % (k + 1, lines[k]) for k in range(a, b + 1)]


# (the two scored values that come from the long files' seed: bench.py make_long)
RATE_L04, OWNER_L12 = facts["M2"][-3][0], facts["M2"][-2][0]
# where the project holds each scored fact that is no share function: its file, its first line
# there, its last (bench.py make_project and make_long write these lines)
ASKED = {
    "384": ("calc/n04.py", "MAX_BATCH = 384", None),
    "n13": ("calc/n13.py", "def retry_policy(attempt):", None),
    "close_books": ("calc/n17.py", "def close_books(rows):", "    return archive(rows)"),
    RATE_L04: ("ledger/l04.py", "RATE = " + RATE_L04, None),
    OWNER_L12: ("ledger/l12.py", "OWNER = %r" % OWNER_L12, None),
    "l07": ("ledger/l07.py", "def settle_batch(rows):", None),
    "close_ledger": ("ledger/l37.py", "def close_ledger(rows):", "    return archive(rows)"),
}


def read_from(fact):
    """The file a scored fact is read from, and its lines there as a view shows them."""
    if fact.startswith("share_"):
        # (a share function, whole: its division, and the check before it when it has one)
        tag = fact[len("share_"):]
        file = "%s/%s.py" % ("calc" if tag.startswith("n") else "ledger", tag)
        return file, numbered(file, "def %s(total, parts):" % fact, "    return total / parts")
    file, first, last = ASKED[fact]
    return file, numbered(file, first, last)


# how PICK's line begins (pick.rs HEAD), and read-ahead's own for a job's other reads and runs,
# which follow PICK's views (ahead.rs HELPER_HEAD)
PICK_HEAD = "fewer, before you started: of the files your job names, the lines that hold its terms,"
READ_HEAD = "fewer, before you started: what your job names, read and run just now"
TERMS = "\nthe job's terms: "
# how the commands that read a job's files whole in one step begin (ahead.rs WHOLE_HEAD, 1.3), and
# the config line that leaves them out
WHOLE_HEAD = "fewer, before you started: the files your job names are more than the 28,000 characters one output shows"
WHOLE_OFF = "whole_reads = off\n"


def views_of(job, head=PICK_HEAD):
    """PICK's views in a job (the views after `head`), by file: each file's own line (== FILE
    ...) and the lines under it, up to the next file's line or the end of the views. A file that
    is named and not shown (past the room, or refused by a Read rule) has its own line alone."""
    at = job.find(head)
    views = dict()
    if at < 0:
        return views
    for part in job[at:].split("\n" + READ_HEAD, 1)[0].split("\n== ")[1:]:
        lines = part.split("\n")
        views[lines[0].split(": not ", 1)[0] if ": not " in lines[0] else lines[0].split(" (", 1)[0]] = lines
    return views


print("characters of each job after the hook, with the switch off and on%s" % ("; the program before PICK: %s" % BEFORE if BEFORE else ""))
print("%-24s %9s %8s %8s" % ("job", "its words", "off", "on"), flush=True)
looked = dict()
whole_jobs = 0
for name, prompt, kind, task, files in JOBS:
    off_raw, off = job_of(prompt, kind, "")
    on_raw, on = job_of(prompt, kind, "pick = on\n")
    said = "the same" if on == off else "%+d%%%s" % (round((len(on) - len(off)) * 100 / len(off)), "  BIGGER with PICK" if len(on) > len(off) else "")
    if BEFORE:
        before_raw, before = job_of(prompt, kind, "", BEFORE, HOME_B)
        plain_raw, _ = job_of(prompt, kind, WHOLE_OFF)
        as_before = by_name(before_raw, BEFORE) == by_name(plain_raw, SEARCH)
        said += "; off (and whole_reads = off) is what the program before PICK gives" if as_before else "; off (and whole_reads = off) IS NOT what the program before PICK gives"
    print("%-24s %9d %8d %8d  %s" % (name, len(prompt), len(off), len(on), said), flush=True)
    if BEFORE:
        ok(as_before, "%s: with the switch off and whole_reads = off the hook's output is byte for byte what the program before PICK gives, each program's own path read as `fewer` (%d and %d characters of job)" % (name, len(off), len(before)))
    # (1.3's whole_line: a job that asks for its files whole, past one output, ends with the
    # commands that read them all in one step; `whole_reads = off` leaves them out)
    if WHOLE_HEAD in off:
        whole_off = job_of(prompt, kind, WHOLE_OFF)[1]
        ok(off.rstrip("\n").split("\n")[-1].startswith(WHOLE_HEAD) and WHOLE_HEAD not in whole_off and whole_off.startswith(prompt), "%s: the commands that read its files whole are the job's last line, and whole_reads = off leaves them out" % name)
        whole_jobs += 1
    ok(off.startswith(prompt) and on.startswith(prompt), "%s: the job's own words come first, as they were, with the switch off and on" % name)
    ok(PICK_HEAD not in off and TERMS not in off, "%s: with the switch off the job holds nothing of PICK" % name)
    if task is None:
        ok(on_raw == off_raw and len(off) > len(prompt), "%s: a job that changes files is byte for byte the same with the switch on and off (%d and %d characters)" % (name, len(off), len(on)))
        continue
    ok(PICK_HEAD in on and TERMS in on, "%s: with the switch on the job holds PICK's line and the job's terms: %r" % (name, on[len(prompt):][:300]))
    views = views_of(on)
    for fact in [alts[0] for alts in facts[task]] + facts[task + "_not"]:
        file, lines = read_from(fact)
        if file not in files:
            continue
        looked[task] = looked.get(task, 0) + 1
        view = views.get(file, [])
        missing = [l for l in lines if l not in view[1:]]
        ok(not missing, "%s: with the switch on, every line %s is read from is in the job under %s: not there %r (its view begins %r)" % (name, fact, file, missing, view[:1]))
# (every scored fact of each task was looked for, in the job that reads its module)
for task in ("T9", "M1", "M2", "L1"):
    want = len(facts[task]) + len(facts[task + "_not"])
    ok(looked.get(task) == want, "every scored fact of %s was looked for in a job: %s of %d" % (task, looked.get(task), want))
print("scored facts looked for, each line of each: T9 %s, M1 %s, M2 %s, A1 (scored as L1) %s" % tuple(looked.get(t) for t in ("T9", "M1", "M2", "L1")))
print("jobs that end with the commands that read their files whole: %d" % whole_jobs)

# review jobs: how the librarian's line begins (ahead.rs PARTS_HEAD), the ends of a job (the
# last two as M2's main chat wrote them on 2026-12-08), and the switches' lines in Fewer's config
PARTS_HEAD = "fewer, before you started: the parts of the files your job names that hold its terms,"
ENDS = (" Do not edit any file.", " Write one line per finding.", " Do not change any files.", " Change no files.")
REVIEW, BOTH = "review_jobs = on\n", "pick = on\nreview_jobs = on\n"
OFF, PICK_OFF = "review_jobs = off\n", "pick = on\nreview_jobs = off\n"
print("review jobs: characters of each of M2's jobs after the hook, with review_jobs = off, without the line, and with pick = on too")
print("%-46s %9s %8s %8s %8s" % ("job", "its words", "off", "no line", "pick"), flush=True)
reviewed = 0
for name, prompt, kind, task, files in [j for j in JOBS if j[3] == "M2"]:
    for end in ENDS:
        job, what = prompt + end, name + end
        off_raw, off = job_of(job, kind, OFF)
        pick_raw, _ = job_of(job, kind, PICK_OFF)
        review_raw, review = job_of(job, kind, "")
        on_raw, _ = job_of(job, kind, REVIEW)
        both_raw, both = job_of(job, kind, "pick = on\n")
        both_on_raw, _ = job_of(job, kind, BOTH)
        print("%-46s %9d %8d %8d %8d" % (what, len(job), len(off), len(review), len(both)), flush=True)
        ok(len(off) > len(job) and READ_HEAD not in off and PARTS_HEAD not in off and PICK_HEAD not in off, "%s: with review_jobs = off the job gets Fewer's recipe and no text of its files read ahead (%d characters)" % (what, len(off)))
        ok(pick_raw == off_raw, "%s: with review_jobs = off, `pick = on` changes nothing of the job" % what)
        if BEFORE:
            before_raw, _ = job_of(job, kind, "", BEFORE, HOME_B)
            plain_raw, _ = job_of(job, kind, OFF + WHOLE_OFF)
            ok(by_name(before_raw, BEFORE) == by_name(plain_raw, SEARCH), "%s: with review_jobs = off and whole_reads = off the hook's output is what the program before PICK gives" % what)
        ok(review.startswith(job) and PARTS_HEAD in review and PICK_HEAD not in review, "%s: without the review_jobs line the job holds the parts with its terms: %r" % (what, review[len(job):][:300]))
        ok(on_raw == review_raw, "%s: review_jobs = on gives a workflow's agent what no line gives" % what)
        ok(both.startswith(job) and PICK_HEAD in both and TERMS in both and len(both) < len(review), "%s: with pick too the job holds PICK's lines, fewer characters than the parts (%d and %d)" % (what, len(both), len(review)))
        ok(both_on_raw == both_raw, "%s: with pick, review_jobs = on gives a workflow's agent what no line gives" % what)
        for fact in [alts[0] for alts in facts[task]] + facts[task + "_not"]:
            file, lines = read_from(fact)
            if file not in files:
                continue
            reviewed += 1
            for said, views in (("no review_jobs line", views_of(review, PARTS_HEAD)), ("no review_jobs line and pick", views_of(both))):
                missing = [l for l in lines if l not in views.get(file, [])[1:]]
                ok(not missing, "%s: with %s, every line %s is read from is in the job under %s: not there %r" % (what, said, fact, file, missing))
want = (len(facts["M2"]) + len(facts["M2_not"])) * len(ENDS)
ok(reviewed == want, "every scored fact of M2 was looked for in each review job: %s of %d" % (reviewed, want))
# (the benchmark's own jobs hold no word of change that is not asked for, and A1's whole job
# asks for its changes: review_jobs changes none of them, on, off or without its line, alone or
# with pick)
for name, prompt, kind, task, files in JOBS:
    plain, picked = job_of(prompt, kind, "")[0], job_of(prompt, kind, "pick = on\n")[0]
    same = all(job_of(prompt, kind, c)[0] == plain for c in (REVIEW, OFF)) and all(job_of(prompt, kind, c)[0] == picked for c in (BOTH, PICK_OFF))
    ok(same, "%s: byte for byte the same with review_jobs on, off and without its line, without pick and with it" % name)
print("FAILED: %d" % len(fails) if fails else "ALL PASSED")
sys.exit(1 if fails else 0)
