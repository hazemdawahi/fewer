"""The trials of one step of the skillsbench workflow, as GitHub's matrix (one job a trial, the
two sides of a task next to each other so a pair starts together):
    SKB_STEP=ten SKB_EFFORT=low SKB_MODEL=claude-sonnet-5 SKB_TASKS= SKB_LOGIN=key python3 plan.py
prints `matrix=JSON` and `warmup=TASK` (for $GITHUB_OUTPUT: the task of the first trial, whose
container the two sides' warm-ups run in); refuses a wrong input with `::error::` and exit 1.
The steps: oracle (each task's own solution, no model), ten (ten.txt once on each side), ten3
(the same ten three times), pass (every task once on each side). SKB_TASKS, when not blank: the
tasks instead of the step's own list (names of tasks.txt, split by spaces). SKB_ARMS, when not
blank: arms (names split by spaces, each a file bench/skb/arms/NAME.conf): one more side a task and
run, `fewer+NAME` (the Fewer side with the file's lines in Fewer's config), next to plain and fewer;
a bad name, a name with no file, a file with a line that is not `key = value`, a key `fewer
install` reads or a key the plugin under test does not read (plugin/hooks/fewer.mjs of this
checkout) is refused before anything else. With SKB_ARMS blank the output is what it was before
arms, byte for byte. The trials and their dollars ($0.44 a trial at low effort on claude-sonnet-5,
JetBrains' bills: our own runs paid less), by side, go to the standard error (the run's log), never
into $GITHUB_OUTPUT.
    python3 plan.py arm NAME      (the arm's lines, one a line, or `::error::` and exit 1)"""

import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
STEPS = ("oracle", "ten", "ten3", "pass")
# the arms' files (an arm: lines put in Fewer's config after `fewer install --yes`, read by the
# plugin as each session starts)
ARMS = os.path.join(HERE, "arms")
ARM_NAME = re.compile(r"[a-z0-9_-]+")
# a line of an arm: `key = value`, one space each side of the =, the value starting and ending with
# no space (so the line is what every reader of the config reads), nothing that a shell reads
ARM_LINE = re.compile(r"[a-z0-9_]+ = [A-Za-z0-9_,](?:[A-Za-z0-9_, ]*[A-Za-z0-9_,])?")
# keys `fewer install` itself writes or reads to write its files (search/src/install.rs, and the
# switches of savers.rs it reads to write the agents' files and the start: helper_model,
# helper_window, tools, one_message, one_copy, skills): an arm's lines go in after the install, so
# an arm of these would not be what it says
INSTALL_KEYS = ("sessions", "claude_md", "subagents_claude_md", "helper_model", "helper_window", "tools", "one_message", "one_copy", "skills", "autoclear")
# keys `fewer install` names but that an arm may still set after the install: defer_tools.
# install.rs's defer_for writes the line the plugin needs beside it (savers.defer: the tools the
# person's chats never called) at a FIRST install whatever the switch says, and every trial is a
# first install in a fresh container; the switch itself is read by the plugin as each chat starts.
# (On a machine installed before the switch was set, `fewer on` writes that line: not a trial's case.)
# defer_list, the second key of the arm defer-nolist, is in neither list and needs none: `fewer
# install` does not name it, and the plugin alone reads it, as each chat starts, beside defer_tools.
AFTER_INSTALL = ("defer_tools",)
# the plugin of this checkout, the one run.sh copies into the Fewer side's tree (the build under
# test), and how it reads a key of Fewer's config as a session runs: setting(cfg, 'KEY'). An arm
# may set only a key it reads: else the arm's trials would be Fewer as shipped, counted as the arm.
PLUGIN = os.path.join(HERE, "..", "..", "plugin", "hooks", "fewer.mjs")
READ = re.compile(r"\bsetting\(\s*\w+\s*,\s*'([a-z0-9_]+)'\s*\)")
# dollars a trial at low effort on claude-sonnet-5: JetBrains' bills ($26 over the 60 trials of
# ten3, $76 over the 174 of pass, at today's Sonnet 5 prices), above our own runs of 2026-12-10
# ($8.02 and $7.02 over 20 trials each: $0.40 and $0.35), so an estimate that errs high
MEASURED = dict(effort="low", model="claude-sonnet-5", dollars=0.44)


def plugin_keys():
    """The keys of Fewer's config the plugin under test reads (`setting(cfg, 'KEY')` in its
    hooks/fewer.mjs); none when the file cannot be read."""
    try:
        with open(PLUGIN, encoding="utf-8") as f:
            return set(READ.findall(f.read()))
    except (OSError, ValueError):
        return set()


def arm_lines(name):
    """The lines of the arm NAME (bench/skb/arms/NAME.conf), as they go into Fewer's config; a
    ValueError for a bad name, no file, or a line that is not an arm's."""
    if not ARM_NAME.fullmatch(name or ""):
        raise ValueError("an arm's name is small letters, digits, - and _ (not %s)" % name[:40])
    path = os.path.join(ARMS, name + ".conf")
    if not os.path.isfile(path):
        raise ValueError("arm %s: no file bench/skb/arms/%s.conf" % (name, name))
    with open(path, "rb") as f:
        data = f.read()
    try:
        lines = data.decode("ascii").split("\n")
    except UnicodeDecodeError:
        raise ValueError("arm %s: its file is not plain ASCII" % name) from None
    if lines[-1] == "":
        lines.pop()
    if not lines:
        raise ValueError("arm %s: its file has no line" % name)
    keys, read = [], plugin_keys()
    for i, line in enumerate(lines, 1):
        if not ARM_LINE.fullmatch(line):
            raise ValueError("arm %s, line %d: not `key = value` (a key of small letters, digits and _; a value of letters, digits, _, comma and space)" % (name, i))
        key = line.split(" = ", 1)[0]
        if key in INSTALL_KEYS:
            raise ValueError("arm %s, line %d: %s is a key `fewer install` writes or reads, and an arm's lines go in after it" % (name, i, key))
        if key not in read:
            raise ValueError("arm %s, line %d: the plugin under test reads no %s (no setting(cfg, '%s') in plugin/hooks/fewer.mjs): the arm would be Fewer as shipped" % (name, i, key, key))
        if key in keys:
            raise ValueError("arm %s: the key %s twice" % (name, key))
        keys.append(key)
    return lines


def names(file):
    with open(os.path.join(HERE, file), encoding="utf-8") as f:
        return [line.strip() for line in f if line.strip() and not line.startswith("#")]


def plan(env):
    step, effort, model, login = (env.get(k, "") for k in ("SKB_STEP", "SKB_EFFORT", "SKB_MODEL", "SKB_LOGIN"))
    arms = env.get("SKB_ARMS", "")
    # (as run.sh reads them: split by spaces only, so a tab or a line break between names is
    # refused here as there, not taken as a split)
    if re.search(r"\s", arms.replace(" ", "")):
        raise ValueError("arms (SKB_ARMS): names split by spaces only (no tab or line break), as run.sh splits them")
    arms = [a for a in arms.split(" ") if a]
    for name in arms:
        arm_lines(name)
    if len(set(arms)) != len(arms):
        raise ValueError("an arm is named twice")
    if arms and step == "oracle":
        raise ValueError("the oracle step has no arms (no model, no Fewer)")
    if step not in STEPS:
        raise ValueError("step must be oracle, ten, ten3 or pass")
    if effort not in ("low", "medium", "high"):
        raise ValueError("effort must be low, medium or high")
    if not re.fullmatch(r"claude-[a-z0-9.-]+", model):
        raise ValueError("model must be a Claude model's name (claude-sonnet-5)")
    if login not in ("key", "token"):
        raise ValueError("login must be key or token")
    known = names("tasks.txt")
    tasks = env.get("SKB_TASKS", "").split()
    unknown = [t for t in tasks if t not in known]
    if unknown:
        raise ValueError("not tasks of bench/skb/tasks.txt: " + " ".join(unknown))
    if len(set(tasks)) != len(tasks):
        raise ValueError("a task is named twice")
    if not tasks:
        tasks = names("ten.txt") if step in ("ten", "ten3") else known
    sides = ("oracle",) if step == "oracle" else ("plain", "fewer") + tuple("fewer+" + a for a in arms)
    runs = (1, 2, 3) if step == "ten3" else (1,)
    include = [dict(task=t, side=s, run=r) for t in tasks for r in runs for s in sides]
    if len(include) > 256:
        raise ValueError("%d trials: GitHub runs at most 256 jobs from one matrix" % len(include))
    return dict(include=include)


def warmup(matrix):
    """The task the warm-ups run in: the first trial's."""
    return matrix["include"][0]["task"]


def dollars(matrix, env):
    """What the plan costs, said before the run: the trials by side, and at the measured dollars a
    trial (low effort on claude-sonnet-5 only: no other is measured) the dollars by side."""
    sides = []
    for t in matrix["include"]:
        if t["side"] not in sides:
            sides.append(t["side"])
    n = dict((s, sum(1 for t in matrix["include"] if t["side"] == s)) for s in sides)
    trials = "plan: %d trials of step %s (%s)" % (len(matrix["include"]), env.get("SKB_STEP", ""), ", ".join("%s %d" % (s, n[s]) for s in sides))
    if sides == ["oracle"]:
        return trials + "; no model: $0"
    if (env.get("SKB_EFFORT"), env.get("SKB_MODEL")) != (MEASURED["effort"], MEASURED["model"]):
        return trials + "; dollars known at low effort on claude-sonnet-5 only: not said for effort %s on %s" % (env.get("SKB_EFFORT"), env.get("SKB_MODEL"))
    a = MEASURED["dollars"]
    return trials + "; at $%.2f a trial (JetBrains' bills at low effort on claude-sonnet-5; our runs of 2026-12-10 paid $0.40 and $0.35): about $%.2f (%s)" % (
        a, a * len(matrix["include"]), ", ".join("%s $%.2f" % (s, a * n[s]) for s in sides))


def main():
    if sys.argv[1:2] == ["arm"]:
        try:
            print("\n".join(arm_lines(sys.argv[2] if len(sys.argv) == 3 else "")))
        except ValueError as e:
            print("::error::%s" % e)
            sys.exit(1)
        return
    try:
        matrix = plan(os.environ)
    except ValueError as e:
        print("::error::%s" % e)
        sys.exit(1)
    print("matrix=" + json.dumps(matrix, separators=(",", ":")))
    print("warmup=" + warmup(matrix))
    print(dollars(matrix, os.environ), file=sys.stderr)


if __name__ == "__main__":
    main()
