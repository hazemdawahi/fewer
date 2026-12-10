#!/bin/sh
# Fewer installed in a task's container as a person installs it, from the build under test (the
# Fewer side of the SkillsBench test: fewer_agent.py runs it as the agent's user, after Harbor's
# own install of Claude Code, with CLAUDE_CONFIG_DIR the Claude Code folder Harbor runs with).
# Fewer's marketplace is added from the uploaded tree first, so that `fewer install --yes` finds a
# marketplace named fewer and installs the plugin from it (not from GitHub, which holds the last
# release); then `fewer install --yes`, nothing more switched on. Then the checks: a failing one
# fails the install, so the trial is one that did not run (never a plain run counted as Fewer's).
#   sh install-fewer.sh [TREE]      (TREE: /opt/fewer-src unless given)
set -eu
src=${1:-/opt/fewer-src}
dir=${CLAUDE_CONFIG_DIR:?the Claude Code folder}
fail() {
  echo "install-fewer: $*" >&2
  exit 1
}
claude plugin marketplace add "$src" </dev/null
fewer install --yes </dev/null
[ -f "$dir/agents/fewer-lean.md" ] || fail "fewer install wrote no fewer-lean agent into $dir"
grep -qF "\"$src\"" "$dir/plugins/known_marketplaces.json" 2>/dev/null || fail "the marketplace fewer is not $src"
grep -qF '"fewer@fewer": true' "$dir/settings.json" 2>/dev/null || fail "$dir/settings.json does not turn fewer@fewer on"
for f in hooks.json fewer.mjs; do
  same=$(find "$dir/plugins" -path "*/hooks/$f" -type f -exec cmp -s {} "$src/plugin/hooks/$f" \; -print 2>/dev/null)
  [ -n "$same" ] || fail "no plugin installed in $dir has $src/plugin/hooks/$f byte for byte"
done
fewer --version
