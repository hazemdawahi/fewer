#!/usr/bin/env python3
"""Count one SlopCodeBench run of .github/workflows/scbench.yml, as downloaded (gh run download):
each checkpoint's tokens from Claude Code's own chat records, both sides.

    python3 -I bench/scb/count.py RUN_FOLDER [--run ID] [--first N] [--json FILE]

RUN_FOLDER holds scb-alone/ and scb-fewer/, each with outputs/<model>/<one folder>/:
checkpoint_results.jsonl (the harness's line a checkpoint) and <problem>/checkpoint_N/agent/workspace/
projects/ (the chat's records of that checkpoint, *.jsonl).

Tokens: every assistant message id once (the last record of it), its usage's input_tokens +
cache_creation_input_tokens + cache_read_input_tokens; output_tokens apart. Files whose name holds
"fewer-plugin-log" are Fewer's own log, not a chat: skipped. Dollars (cost) and tests (passed_tests,
total_tests) come from checkpoint_results.jsonl. The login comes from each side's run.txt, by name (its
line `login: key`, an API key, or `login: token`, the plan's; none named: the plan's token): the table
and the summary say it where it is named, and two sides of different logins are not counted at all (a
key's cache writes are priced at the five-minute price, the plan's at the one-hour price).

Fewer's own model runs, on the Fewer side only (`fewer look`, `fewer web`, a helper's, a workflow's):
each starts a Claude Code of its own, which logs in only with an API key (Claude Code gives a key to
the commands it runs, and the plan's token to none), and writes one line into the store's
helpers.jsonl; bench/scb/base/claude-fewer carries that file out beside the chat's records
(fewer-helpers-log/helpers-N.log). Each line of a run that spent something adds its dollars to its
checkpoint's (they are in no total of the main chat's, so not in the harness's), and, where its run left
no chat file among the records (`look` and `web` leave none), its tokens, its output and one reply; a
run whose chat file is there (a helper's, a workflow's: named by the line's session) is counted there
already and not again. A note says how many such runs there were and their dollars. A line that is not
one Fewer writes is not counted, and a note says how many. With no such run, every number, the table
and the summary are what they were before.

Why the chat records: the harness's own token fields (input + cache_read + cache_write) count only
part of a checkpoint it continued, while its dollars are the whole chat's. Wherever the two counts
differ (before Fewer's own runs are added), a note says so, and the summary (--json) holds both.

Prints a Markdown table (a checkpoint a line, both sides, then the totals) and the percent fewer;
--first N adds a line for checkpoints 1 to N. The downloaded folders are data: run this with -I.
"""
import glob, json, math, os, sys

SIDES = (("alone", "scb-alone", "Alone"), ("fewer", "scb-fewer", "Fewer"))
SKIP = "fewer-plugin-log"
# Fewer's own model runs: the kinds of the line a run writes into the store's helpers.jsonl
# (search/src/ondemand.rs usage_line), and the most one run's tokens and dollars are taken to be (the
# downloaded folder is data: a bigger number is not a run's)
RUNS = "fewer-helpers-log"
RUN_KINDS = ("look", "web", "helper", "workflow")
RUN_MOST, RUN_USD_MOST = 10 ** 12, 10 ** 6


def run_of(line):
    """One line of helpers.jsonl as Fewer writes it, or None: a line is taken only when its kind is one
    Fewer writes, its tokens and output are whole numbers of zero or more, its dollars a number of zero or
    more, none bigger than one run's can be, and its session a text."""
    try:
        j = json.loads(line)
    except ValueError:
        return None
    whole = lambda v: isinstance(v, int) and not isinstance(v, bool) and 0 <= v <= RUN_MOST
    if not isinstance(j, dict) or j.get("kind") not in RUN_KINDS or not whole(j.get("tokens")) or not whole(j.get("output")) or not isinstance(j.get("session"), str):
        return None
    c = j.get("cost_usd")
    if isinstance(c, bool) or not isinstance(c, (int, float)) or not 0 <= c <= RUN_USD_MOST:
        return None
    return j


def own_runs(folder):
    """Fewer's own model runs of one checkpoint, from the store's lines that claude-fewer carried out
    (a folder fewer-helpers-log's helpers-N.log under FOLDER): (runs that spent something, their dollars,
    the tokens, output and replies of those whose run left no chat file under FOLDER, lines that are not
    Fewer's). A run that spent nothing (no tokens, no dollars: with the plan's token it cannot log in, and
    writes its line all the same) is no model run."""
    chats, logs = set(), []
    for dp, dn, fn in os.walk(folder):
        dn.sort()
        for f in sorted(fn):
            if f.endswith(".jsonl") and SKIP not in f:
                chats.add(f[:-len(".jsonl")])
            elif os.path.basename(dp) == RUNS and f.startswith("helpers-") and f.endswith(".log"):
                logs.append(os.path.join(dp, f))
    runs, usd, tokens, output, replies, bad = 0, [], 0, 0, 0, 0
    for path in logs:
        with open(path, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                if not line.strip():
                    continue
                j = run_of(line)
                if j is None:
                    bad += 1
                elif j["tokens"] or j["output"] or j["cost_usd"]:
                    runs += 1
                    usd.append(j["cost_usd"])
                    if not (j["session"] and j["session"] in chats):
                        tokens, output, replies = tokens + j["tokens"], output + j["output"], replies + 1
    return runs, math.fsum(usd), tokens, output, replies, bad


def chat_count(folder):
    """(tokens, output tokens, replies) of the chat's records under folder: each assistant message id once."""
    last = dict()
    for dp, dn, fn in os.walk(folder):
        dn.sort()
        for f in sorted(fn):
            if not f.endswith(".jsonl") or SKIP in f:
                continue
            path = os.path.join(dp, f)
            with open(path, encoding="utf-8") as fh:
                for i, line in enumerate(fh):
                    line = line.strip()
                    if not line:
                        continue
                    try:
                        d = json.loads(line)
                    except ValueError:
                        continue
                    if not isinstance(d, dict) or d.get("type") != "assistant":
                        continue
                    m = d.get("message") or dict()
                    u = m.get("usage")
                    if not isinstance(u, dict):
                        continue
                    last[m.get("id") or "%s:%d" % (path, i)] = u
    tokens = sum(int(u.get("input_tokens") or 0) + int(u.get("cache_creation_input_tokens") or 0) + int(u.get("cache_read_input_tokens") or 0)
                 for u in last.values())
    output = sum(int(u.get("output_tokens") or 0) for u in last.values())
    return tokens, output, len(last)


def side(run_folder, sub, own=False):
    """One side's counts, a list a field, in the checkpoints' order. OWN: the Fewer side, whose own model
    runs are added (own_runs), a checkpoint each: how many, their dollars and the tokens added are in
    `own_runs`, which a side without such a run does not have."""
    found = sorted(glob.glob(os.path.join(run_folder, sub, "outputs", "*", "*", "checkpoint_results.jsonl")))
    if len(found) != 1:
        raise SystemExit("%s: expected one outputs/<model>/<folder>/checkpoint_results.jsonl, found %d" % (os.path.join(run_folder, sub), len(found)))
    base = os.path.dirname(found[0])
    lines = []
    with open(found[0], encoding="utf-8") as fh:
        for line in fh:
            if line.strip():
                lines.append(json.loads(line))
    lines.sort(key=lambda d: int(d["idx"]))
    out = dict(model=os.path.basename(os.path.dirname(base)), folder=os.path.basename(base), problem=lines[0]["problem"] if lines else "",
               checkpoint=[], tokens=[], harness_tokens=[], output=[], harness_output=[], usd=[], passed=[], total=[], replies=[])
    mine = dict(runs=[], usd=[], tokens=[], not_fewers=0)
    for d in lines:
        chat = os.path.join(base, d["problem"], d["checkpoint"], "agent", "workspace", "projects")
        tokens, output, replies = chat_count(chat)
        runs, run_usd, more, more_output, more_replies, bad = own_runs(chat) if own else (0, 0.0, 0, 0, 0, 0)
        mine["runs"].append(runs)
        mine["usd"].append(round(run_usd, 6))
        mine["tokens"].append(more)
        mine["not_fewers"] += bad
        out["checkpoint"].append(int(d["idx"]))
        out["tokens"].append(tokens + more)
        out["harness_tokens"].append(int(d.get("input") or 0) + int(d.get("cache_read") or 0) + int(d.get("cache_write") or 0))
        out["output"].append(output + more_output)
        out["harness_output"].append(int(d.get("output") or 0))
        out["usd"].append(float(d.get("cost") or 0) + run_usd if runs else float(d.get("cost") or 0))
        out["passed"].append(int(d.get("passed_tests") or 0))
        out["total"].append(int(d.get("total_tests") or 0))
        out["replies"].append(replies + more_replies)
    if sum(mine["runs"]) or mine["not_fewers"]:
        out["own_runs"] = mine
    return out


LOGIN_SAY = dict(key=" Login: an API key (ANTHROPIC_API_KEY): real dollars on the key's account, cache writes at the five-minute price.",
                 token=" Login: the plan's token (CLAUDE_CODE_OAUTH_TOKEN).")


def login_of(run_folder, sub):
    """The login one side's run was made with, by name, as its run.txt says it (bench/scb/run.sh's line
    `login: key` or `login: token`); None where run.txt names none (a run from before it did: the plan's
    token) or is not there. Any other word is no name: the downloaded folder is data, and nothing of it but
    one of these two names is taken."""
    p = os.path.join(run_folder, sub, "run.txt")
    if not os.path.isfile(p):
        return None
    with open(p, encoding="utf-8", errors="replace") as fh:
        named = [line.split(":", 1)[1].strip() for line in fh if line.startswith("login:")]
    if not named:
        return None
    if len(named) != 1 or named[0] not in LOGIN_SAY:
        raise SystemExit("%s: its login line must name key or token, once" % p)
    return named[0]


def totals(s, n=None):
    """The sums of the first n checkpoints (all when None), and the tests at the last of them."""
    n = len(s["tokens"]) if n is None else n
    return dict(tokens=sum(s["tokens"][:n]), harness_tokens=sum(s["harness_tokens"][:n]), output=sum(s["output"][:n]),
                usd=round(sum(s["usd"][:n]), 6), replies=sum(s["replies"][:n]),
                passed_last=s["passed"][n - 1] if n else 0, total_last=s["total"][n - 1] if n else 0)


def less(alone, mine):
    """Percent less (negative: more), one decimal."""
    return round(100 * (1 - mine / alone), 1) if alone else None


def less_say(p, what):
    """'53.7% fewer tokens', '21.6% less in dollars', '2.7% MORE in dollars'."""
    if what == "dollars":
        return "%.1f%% less in dollars" % p if p >= 0 else "%.1f%% MORE in dollars" % -p
    return "%.1f%% fewer %s" % (p, what) if p >= 0 else "%.1f%% MORE %s" % (-p, what)


def count(run_folder, run=None):
    sides = dict((k, side(run_folder, sub, k == "fewer")) for k, sub, _ in SIDES)
    a, f = sides["alone"], sides["fewer"]
    if a["checkpoint"] != f["checkpoint"]:
        raise SystemExit("the two sides ran other checkpoints: %s against %s" % (a["checkpoint"], f["checkpoint"]))
    # (the login, by name: an API key's dollars and the plan's are priced apart, so the two sides of one
    # table are of one login; a side whose run.txt names none counts as the plan's token)
    logins = [login_of(run_folder, sub) for _, sub, _ in SIDES]
    if (logins[0] or "token") != (logins[1] or "token"):
        raise SystemExit("the two sides were logged in differently (alone: %s, with Fewer: %s): an API key's cache writes are priced at the five-minute price "
                         "and the plan's at the one-hour price, so the two are never in one table" % tuple(x or "token" for x in logins))
    notes = []
    for k, _, label in SIDES:
        s = sides[k]
        # (Fewer's own model runs: the chat's records are compared with the harness's before they are added)
        mine = s.get("own_runs") or dict(runs=[], usd=[0] * len(s["checkpoint"]), tokens=[0] * len(s["checkpoint"]), not_fewers=0)
        for i, c in enumerate(s["checkpoint"]):
            if s["tokens"][i] - mine["tokens"][i] != s["harness_tokens"][i]:
                notes.append("%s, checkpoint %d: %s tokens in the chat's records, %s in checkpoint_results.jsonl (input + cache_read + cache_write); "
                             "this table takes the chat's records, the dollars ($%.2f) are the harness's" % (label, c, "{:,}".format(s["tokens"][i] - mine["tokens"][i]),
                                                                                                         "{:,}".format(s["harness_tokens"][i]), s["usd"][i] - mine["usd"][i]))
        if sum(mine["runs"]):
            notes.append("%s: %d of Fewer's own model runs (`fewer look`, `fewer web`, a helper's, a workflow's: each a Claude Code of its own, which logs in only with an API key), "
                         "$%.2f in all, added to this side's dollars; the %s tokens of those that left no chat file are added to its tokens (a checkpoint each: %s runs)" % (
                             label, sum(mine["runs"]), math.fsum(mine["usd"]), "{:,}".format(sum(mine["tokens"])), ", ".join(str(n) for n in mine["runs"])))
        if mine["not_fewers"]:
            notes.append("%s: %d line%s of the store's helpers.jsonl not counted: not a line Fewer writes" % (label, mine["not_fewers"], "" if mine["not_fewers"] == 1 else "s"))
    for s in sides.values():
        s["totals"] = totals(s)
    c = dict(run=run or os.path.basename(os.path.abspath(run_folder)), benchmark="SlopCodeBench", problem=a["problem"], model=a["model"],
             checkpoints=len(a["checkpoint"]),
             counted="tokens: every assistant message id once in the chat's records (input + cache write + cache read), output apart; "
                     "dollars and tests: checkpoint_results.jsonl" + ("; Fewer's own model runs (the store's helpers.jsonl): their dollars, and the tokens of those "
                                                                     "that left no chat file" if sum((f.get("own_runs") or dict(runs=[]))["runs"]) else ""),
             alone=a, fewer=f, tokens_less=less(a["totals"]["tokens"], f["totals"]["tokens"]),
             usd_less=less(a["totals"]["usd"], f["totals"]["usd"]), notes=notes)
    # (named only where a run.txt names it: the summary of a run from before is as it was)
    if logins[0] or logins[1]:
        c["login"] = logins[0] or logins[1]
    return c


def table(c, first=None):
    a, f = c["alone"], c["fewer"]
    head = ["| Checkpoint | Alone: tokens | Alone: dollars | Alone: tests | Fewer: tokens | Fewer: dollars | Fewer: tests |",
            "|---|---:|---:|---:|---:|---:|---:|"]
    row = lambda name, x, y: "| %s | %s | $%.2f | %d of %d | %s | $%.2f | %d of %d |" % (
        name, "{:,}".format(x["tokens"]), x["usd"], x["passed_last"], x["total_last"], "{:,}".format(y["tokens"]), y["usd"], y["passed_last"], y["total_last"])
    lines = list(head)
    for i, n in enumerate(a["checkpoint"]):
        one = lambda s: dict(tokens=s["tokens"][i], usd=s["usd"][i], passed_last=s["passed"][i], total_last=s["total"][i])
        lines.append(row(str(n), one(a), one(f)))
    sums = []
    if first and first < len(a["checkpoint"]):
        x, y = totals(a, first), totals(f, first)
        lines.append(row("**1 to %d**" % first, x, y))
        sums.append((first, x, y))
    lines.append(row("**All %d**" % len(a["checkpoint"]), a["totals"], f["totals"]))
    sums.append((len(a["checkpoint"]), a["totals"], f["totals"]))
    said = []
    for n, x, y in sums:
        said.append("Checkpoints 1 to %d: %s, %s; output tokens apart: %s alone, %s with Fewer; tests at checkpoint %d: %d of %d alone, %d of %d with Fewer." % (
            n, less_say(less(x["tokens"], y["tokens"]), "tokens"), less_say(less(x["usd"], y["usd"]), "dollars"),
            "{:,}".format(x["output"]), "{:,}".format(y["output"]), n, x["passed_last"], x["total_last"], y["passed_last"], y["total_last"]))
    out = "Run %s, %s, %s: tokens from the chat's records, dollars and tests from the harness.%s\n\n%s\n\n%s\n" % (
        c["run"], c["problem"], c["model"], LOGIN_SAY.get(c.get("login"), ""), "\n".join(lines), "\n".join(said))
    for n in c["notes"]:
        out += "\nNote: %s.\n" % n
    return out


def main(argv):
    args = list(argv)
    opt = lambda name: args[args.index(name) + 1] if name in args else None
    run, first, dump = opt("--run"), opt("--first"), opt("--json")
    rest = [x for i, x in enumerate(args) if not x.startswith("--") and (i == 0 or args[i - 1] not in ("--run", "--first", "--json"))]
    if len(rest) != 1:
        print(__doc__.strip().splitlines()[2].strip(), file=sys.stderr)
        return 2
    c = count(rest[0], run)
    print(table(c, int(first) if first else None), end="")
    if dump:
        with open(dump, "w", encoding="utf-8") as fh:
            json.dump(c, fh, indent=1, sort_keys=True)
            fh.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
