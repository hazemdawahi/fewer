#!/usr/bin/env bash
# SlopCodeBench (github.com/SprocketLab/slop-code-bench), one side of a quick look: circuit_eval's
# first STAGES checkpoints, with Claude Code alone (SIDE alone) or with Fewer (SIDE fewer).
#   bash bench/scb/run.sh SIDE STAGES
# Needs Docker, uv, git, Fewer's two programs in FEWER_BIN (a folder) and CLAUDE_CODE_OAUTH_TOKEN.
# The harness and the problems are fetched at pinned commits; the problems are never kept in this
# repository (they ask to stay out of training data). Results in $WORK/out.
set -euo pipefail
side=${1:?alone or fewer}
stages=${2:-3}
case "$side" in alone | fewer | fewer-minimal) ;; *) echo "side: alone, fewer or fewer-minimal" >&2; exit 2 ;; esac
here=$(cd "$(dirname "$0")" && pwd)
work=${WORK:-${RUNNER_TEMP:-/tmp}/scb}
harness_commit=de70a47
problems_commit=9cd9ca3
: "${FEWER_BIN:?the folder that holds fewer and fewer-pack}"
: "${CLAUDE_CODE_OAUTH_TOKEN:?the login (claude setup-token)}"
rm -rf "$work" && mkdir -p "$work/out" && cd "$work"

git clone -q https://github.com/SprocketLab/slop-code-bench.git
git -C slop-code-bench checkout -q "$harness_commit"
git clone -q https://github.com/gabeorlanski/scb-problems.git
git -C scb-problems checkout -q "$problems_commit"

# circuit_eval alone, cut after its first $stages checkpoints (the same cut on both sides)
mkdir -p problems
cp -R scb-problems/circuit_eval problems/
python3 - "$work/problems/circuit_eval/config.yaml" "$stages" <<'EOF'
import sys
path, keep = sys.argv[1], int(sys.argv[2])
text = open(path).read()
cut = text.find("  checkpoint_%d:" % (keep + 1))
if cut > 0:
    text = text[:cut].rstrip() + "\n"
open(path, "w").write(text)
EOF
grep -c "^  checkpoint_" problems/circuit_eval/config.yaml

# Opus 5.5 for the harness (its list prices, for its cost stop)
cp "$here/models/opus-5.5.yaml" slop-code-bench/configs/models/

# the base image both sides share: the harness's own, plus Fewer's programs and claude-fewer
mkdir -p ctx
cp "$FEWER_BIN/fewer" "$FEWER_BIN/fewer-pack" "$here/base/claude-fewer" "$here/base/claude-fewer-minimal" "$here/base/skills-name-only" "$here/base/Dockerfile" ctx/
docker build -q -t scb-base:local ctx

cd slop-code-bench
uv sync -q
SCBENCH_PROBLEMS_PATH="$work/problems" uv run slop-code run \
  --agent "$here/agents/claude-$side.yaml" \
  --environment "$here/environments/scb-base.yaml" \
  --prompt just-solve \
  --model claude_code_oauth/opus-5.5 \
  --problem circuit_eval \
  --no-live-progress 2>&1 | tail -n 200 | tee "$work/out/run.log"
cp -R outputs "$work/out/" 2>/dev/null || true
