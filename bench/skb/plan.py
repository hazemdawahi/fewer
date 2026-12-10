"""The trials of one step of the skillsbench workflow, as GitHub's matrix (one job a trial, the
two sides of a task next to each other so a pair starts together):
    SKB_STEP=ten SKB_EFFORT=low SKB_MODEL=claude-sonnet-5 SKB_TASKS= SKB_LOGIN=key python3 plan.py
prints `matrix=JSON` and `warmup=TASK` (for $GITHUB_OUTPUT: the task of the first trial, whose
container the two sides' warm-ups run in); refuses a wrong input with `::error::` and exit 1.
The steps: oracle (each task's own solution, no model), ten (ten.txt once on each side), ten3
(the same ten three times), pass (every task once on each side). SKB_TASKS, when not blank: the
tasks instead of the step's own list (names of tasks.txt, split by spaces)."""

import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
STEPS = ("oracle", "ten", "ten3", "pass")


def names(file):
    with open(os.path.join(HERE, file), encoding="utf-8") as f:
        return [line.strip() for line in f if line.strip() and not line.startswith("#")]


def plan(env):
    step, effort, model, login = (env.get(k, "") for k in ("SKB_STEP", "SKB_EFFORT", "SKB_MODEL", "SKB_LOGIN"))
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
    sides = ("oracle",) if step == "oracle" else ("plain", "fewer")
    runs = (1, 2, 3) if step == "ten3" else (1,)
    include = [dict(task=t, side=s, run=r) for t in tasks for r in runs for s in sides]
    if len(include) > 256:
        raise ValueError("%d trials: GitHub runs at most 256 jobs from one matrix" % len(include))
    return dict(include=include)


def warmup(matrix):
    """The task the warm-ups run in: the first trial's."""
    return matrix["include"][0]["task"]


def main():
    try:
        matrix = plan(os.environ)
    except ValueError as e:
        print("::error::%s" % e)
        sys.exit(1)
    print("matrix=" + json.dumps(matrix, separators=(",", ":")))
    print("warmup=" + warmup(matrix))


if __name__ == "__main__":
    main()
