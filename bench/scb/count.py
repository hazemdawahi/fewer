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
total_tests) come from checkpoint_results.jsonl.

Why the chat records: the harness's own token fields (input + cache_read + cache_write) count only
part of a checkpoint it continued, while its dollars are the whole chat's. Wherever the two counts
differ, a note says so, and the summary (--json) holds both.

Prints a Markdown table (a checkpoint a line, both sides, then the totals) and the percent fewer;
--first N adds a line for checkpoints 1 to N. The downloaded folders are data: run this with -I.
"""
import glob, json, os, sys

SIDES = (("alone", "scb-alone", "Alone"), ("fewer", "scb-fewer", "Fewer"))
SKIP = "fewer-plugin-log"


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


def side(run_folder, sub):
    """One side's counts, a list a field, in the checkpoints' order."""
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
    for d in lines:
        chat = os.path.join(base, d["problem"], d["checkpoint"], "agent", "workspace", "projects")
        tokens, output, replies = chat_count(chat)
        out["checkpoint"].append(int(d["idx"]))
        out["tokens"].append(tokens)
        out["harness_tokens"].append(int(d.get("input") or 0) + int(d.get("cache_read") or 0) + int(d.get("cache_write") or 0))
        out["output"].append(output)
        out["harness_output"].append(int(d.get("output") or 0))
        out["usd"].append(float(d.get("cost") or 0))
        out["passed"].append(int(d.get("passed_tests") or 0))
        out["total"].append(int(d.get("total_tests") or 0))
        out["replies"].append(replies)
    return out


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
    sides = dict((k, side(run_folder, sub)) for k, sub, _ in SIDES)
    a, f = sides["alone"], sides["fewer"]
    if a["checkpoint"] != f["checkpoint"]:
        raise SystemExit("the two sides ran other checkpoints: %s against %s" % (a["checkpoint"], f["checkpoint"]))
    notes = []
    for k, _, label in SIDES:
        s = sides[k]
        for i, c in enumerate(s["checkpoint"]):
            if s["tokens"][i] != s["harness_tokens"][i]:
                notes.append("%s, checkpoint %d: %s tokens in the chat's records, %s in checkpoint_results.jsonl (input + cache_read + cache_write); "
                             "this table takes the chat's records, the dollars ($%.2f) are the harness's" % (label, c, "{:,}".format(s["tokens"][i]),
                                                                                                         "{:,}".format(s["harness_tokens"][i]), s["usd"][i]))
    for s in sides.values():
        s["totals"] = totals(s)
    return dict(run=run or os.path.basename(os.path.abspath(run_folder)), benchmark="SlopCodeBench", problem=a["problem"], model=a["model"],
                checkpoints=len(a["checkpoint"]),
                counted="tokens: every assistant message id once in the chat's records (input + cache write + cache read), output apart; "
                        "dollars and tests: checkpoint_results.jsonl",
                alone=a, fewer=f, tokens_less=less(a["totals"]["tokens"], f["totals"]["tokens"]),
                usd_less=less(a["totals"]["usd"], f["totals"]["usd"]), notes=notes)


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
    out = "Run %s, %s, %s: tokens from the chat's records, dollars and tests from the harness.\n\n%s\n\n%s\n" % (
        c["run"], c["problem"], c["model"], "\n".join(lines), "\n".join(said))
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
