#!/usr/bin/env bash
# SkillsBench (github.com/benchflow-ai/skillsbench), the JetBrains-style test: one trial, one task
# run once in its own Docker container by the Harbor harness (github.com/harbor-framework/harbor),
# with Claude Code plain (SIDE plain), with Fewer as shipped from this checkout (SIDE fewer:
# fewer_agent.py), or with the task's own solution and no model at all (SIDE oracle: whether the
# task builds and passes on this machine).
#   bash bench/skb/run.sh SIDE TASK [RUN]      (RUN: the trial's number, 1 to 9; 1 unless given)
#   bash bench/skb/run.sh SIDE TASK warmup     (the side's warm-up: the trial's very start, but the
#                                               task's instruction is one line that asks for one
#                                               word, and no tests: one request that writes the
#                                               side's start to the cache before the trials, all
#                                               of Fewer's, plain's only for the tasks in this
#                                               task's working folder; its record keeps the
#                                               numbers only: collect.py)
# From the environment: SKB_MODEL (claude-sonnet-5 unless given), SKB_EFFORT (low, medium or high;
# low unless given), SKB_STEP (the step the trial is of, written into its record: oracle, ten,
# ten3 or pass; pass unless given), SKB_SKILLS (on: the task's skills given to both sides alike,
# one `--skill` of Harbor's for each folder of the task's environment/skills/ that holds a SKILL.md,
# by name; off: none, the run as it was before 2026-12-10; on unless given; the oracle gets none,
# as Harbor gives skills to an agent only), FEWER_BIN (the Fewer side: a folder with Fewer's two programs,
# Linux's: they run in the container) and the login (plain and fewer): ANTHROPIC_API_KEY or
# CLAUDE_CODE_OAUTH_TOKEN, as Harbor takes them (with both, the key).
# Needs Docker, uv, git, python3. Both sides: Claude Code 2.1.332, the same model, effort and flags.
# The harness and the tasks are fetched at pinned commits; the tasks are never kept in this
# repository. Results in $WORK/out: what was run (run.txt), the end of the harness's log
# (run.log), the job's folder as the harness left it (jobs/) and the trial's record, one JSON
# line (record.json, collect.py).
set -euo pipefail
side=${1:-}
task=${2:-}
run=${3:-1}
model=${SKB_MODEL:-claude-sonnet-5}
effort=${SKB_EFFORT:-low}
step=${SKB_STEP:-pass}
skills=${SKB_SKILLS:-on}
here=$(cd "$(dirname "$0")" && pwd)
case "$side" in plain | fewer | oracle) ;; *) echo "side: plain, fewer or oracle" >&2; exit 2 ;; esac
case "$task" in "" | \#*) echo "task: one of the 87 names in bench/skb/tasks.txt" >&2; exit 2 ;; esac
grep -qxF -- "$task" "$here/tasks.txt" || { echo "task: one of the 87 names in bench/skb/tasks.txt" >&2; exit 2; }
case "$run" in [1-9] | warmup) ;; *) echo "run: 1 to 9, or warmup" >&2; exit 2 ;; esac
[ "$side" != oracle ] || [ "$run" != warmup ] || { echo "the oracle has no warm-up: no model" >&2; exit 2; }
case "$effort" in low | medium | high) ;; *) echo "effort: low, medium or high" >&2; exit 2 ;; esac
case "$model" in claude-*[!a-z0-9.-]*) echo "model: a Claude model's name (claude-sonnet-5)" >&2; exit 2 ;; claude-?*) ;; *) echo "model: a Claude model's name (claude-sonnet-5)" >&2; exit 2 ;; esac
case "$step" in oracle | ten | ten3 | pass) ;; *) echo "step: oracle, ten, ten3 or pass" >&2; exit 2 ;; esac
case "$skills" in on | off) ;; *) echo "skills: on or off (SKB_SKILLS: the task's skills given to both sides, or none)" >&2; exit 2 ;; esac
if [ "$side" = oracle ] || [ "$step" = oracle ]; then
  [ "$side" = oracle ] && [ "$step" = oracle ] || { echo "step oracle and side oracle go together" >&2; exit 2; }
fi
# (Harbor's oracle agent takes no skills: it refuses a trial that names any, trial.py)
[ "$side" != oracle ] || skills=off
work=${WORK:-${RUNNER_TEMP:-/tmp}/skb}
harbor_commit=5e117052dfa4a6262c93fc5d5655473b0ce38969
tasks_commit=14f3396760786d4ec9ea28e7b865f2ce4d199fdf
claude_code=2.1.332
if [ "$side" = fewer ]; then
  : "${FEWER_BIN:?the folder that holds fewer and fewer-pack, built for Linux}"
  [ -f "$FEWER_BIN/fewer" ] && [ -f "$FEWER_BIN/fewer-pack" ] || { echo "FEWER_BIN: no fewer and fewer-pack in $FEWER_BIN" >&2; exit 2; }
fi
# (a login given empty is no login: Harbor is never handed an empty key)
[ -n "${ANTHROPIC_API_KEY:-}" ] || unset ANTHROPIC_API_KEY
[ -n "${CLAUDE_CODE_OAUTH_TOKEN:-}" ] || unset CLAUDE_CODE_OAUTH_TOKEN
if [ "$side" = oracle ]; then
  # (the oracle runs the task's own solution: no model, so no login anywhere near it)
  unset ANTHROPIC_API_KEY CLAUDE_CODE_OAUTH_TOKEN
elif [ -z "${ANTHROPIC_API_KEY:-}${CLAUDE_CODE_OAUTH_TOKEN:-}" ]; then
  echo "the login: ANTHROPIC_API_KEY or CLAUDE_CODE_OAUTH_TOKEN" >&2
  exit 2
fi
# (which login, for the record: a key's cache writes all have the five-minute price, a plan's
# login gives the main chat's the one-hour one; with both, Harbor takes the key)
login=
[ "$side" = oracle ] || login=$([ -n "${ANTHROPIC_API_KEY:-}" ] && echo key || echo token)
rm -rf "$work" && mkdir -p "$work/out" && cd "$work"
commit=$(git -C "$here" rev-parse HEAD 2>/dev/null || echo unknown)
printf 'task: %s\nside: %s\nrun: %s\nstep: %s\nmodel: %s\neffort: %s\nClaude Code: %s\nharness: %s\ntasks: %s\nthis repository: %s\n' \
  "$task" "$side" "$run" "$step" "$model" "$effort" "$claude_code" "$harbor_commit" "$tasks_commit" "$commit" >out/run.txt

# a repository at one commit, never a branch that moves
fetch() {
  git init -q "$2"
  git -C "$2" fetch -q --depth 1 "$1" "$3"
  git -C "$2" checkout -q FETCH_HEAD
  [ "$(git -C "$2" rev-parse HEAD)" = "$3" ] || { echo "$2 is not at $3: nothing is run" >&2; exit 1; }
}
fetch https://github.com/harbor-framework/harbor.git harbor "$harbor_commit"
fetch https://github.com/benchflow-ai/skillsbench.git skillsbench "$tasks_commit"
(cd harbor && uv sync -q --locked)

# the task's skills, the same list on both sides: each folder of its environment/skills/ that
# holds a SKILL.md, by name in C order
skills_of() {
  for d in "$1"/environment/skills/*/; do
    if [ -f "$d/SKILL.md" ]; then basename "$d"; fi
  done | LC_ALL=C sort
}
given=
if [ "$skills" = on ]; then
  given=$(skills_of "$work/skillsbench/tasks/$task")
  [ -n "$given" ] || { echo "skills: $task has no folder with a SKILL.md in its environment/skills: nothing is run" >&2; exit 1; }
  echo "skills: on, given:" $given >>out/run.txt
else
  echo "skills: off" >>out/run.txt
fi

# the Fewer side's tree, as fewer_agent.py uploads it: Fewer's programs, its marketplace file and
# plugin from this checkout, and the script that installs them
if [ "$side" = fewer ]; then
  mkdir -p fewer-src/bin
  cp "$FEWER_BIN/fewer" "$FEWER_BIN/fewer-pack" fewer-src/bin/
  cp -R "$here/../../.claude-plugin" "$here/../../plugin" fewer-src/
  cp "$here/install-fewer.sh" fewer-src/
  cp "$here/skills-check.sh" fewer-src/
fi

# the warm-up: a copy of the task with one line for its instruction (Claude Code reads it on its
# standard input, after its start: the tools and the system prompt, Fewer's the same in every
# task, plain's with a part the task's working folder changes, bench/README.md), the same
# container, agent, model, effort, flags, skills and, on the Fewer side, install
tasks_dir="$work/skillsbench/tasks"
if [ "$run" = warmup ]; then
  tasks_dir="$work/warmup-tasks"
  mkdir -p "$tasks_dir"
  cp -R "$work/skillsbench/tasks/$task" "$tasks_dir/"
  echo "Answer with the one word ready, and nothing else: use no tool." >"$tasks_dir/$task/instruction.md"
fi

args=(run --path "$tasks_dir" --include-task-name "$task" --n-concurrent 1 --jobs-dir "$work/jobs" --job-name "$task-$side-$run")
case "$side" in
oracle) args+=(--agent oracle) ;;
plain) args+=(--agent claude-code) ;;
fewer) args+=(--agent fewer_agent:FewerClaudeCode) ;;
esac
[ "$side" = oracle ] || args+=(--model "anthropic/$model" --effort "$effort" --ak "version=$claude_code")
for name in $given; do args+=(--skill "$work/skillsbench/tasks/$task/environment/skills/$name"); done
# (the warm-up's one word is not the task's answer: its tests are not run)
[ "$run" != warmup ] || args+=(--disable-verification)
status=0
PYTHONPATH="$here" SKB_FEWER_SRC="$work/fewer-src" "$work/harbor/.venv/bin/harbor" "${args[@]}" </dev/null 2>&1 | tail -n 200 | tee "$work/out/run.log" || status=$?
# (what the harness wrote is kept when it stopped early too)
cp -R "$work/jobs" "$work/out/" 2>/dev/null || true
python3 "$here/collect.py" "$work/out/jobs" task="$task" side="$side" run="$run" step="$step" skills="$skills" model="$model" effort="$effort" \
  claude_code="$claude_code" harness="$harbor_commit" tasks="$tasks_commit" commit="$commit" ${login:+login="$login"} >"$work/out/record.json" || status=$?
cat "$work/out/record.json"
exit "$status"
