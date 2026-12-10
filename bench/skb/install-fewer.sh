#!/bin/sh
# Fewer installed in a task's container as a person installs it, from the build under test (the
# Fewer side of the SkillsBench test: fewer_agent.py runs it as the agent's user, after Harbor's
# own install of Claude Code, with CLAUDE_CONFIG_DIR the Claude Code folder Harbor runs with).
# Fewer's marketplace is added from the uploaded tree first, so that `fewer install --yes` finds a
# marketplace named fewer and installs the plugin from it (not from GitHub, which holds the last
# release); then `fewer install --yes`, nothing more switched on. Then the checks: a failing one
# fails the install, so the trial is one that did not run (never a plain run counted as Fewer's).
# The checks need no find and no cmp: a small image comes without them (the task
# suricata-custom-exfil's, 2026-12-10: Fewer had added its plugin and the check could not see it).
# The shell's own patterns find the plugin's files; they are compared with cmp where the image has
# it, else by a checksum of each; an image with nothing to compare with fails the install by name.
#   sh install-fewer.sh [TREE]      (TREE: /opt/fewer-src unless given)
set -eu
src=${1:-/opt/fewer-src}
dir=${CLAUDE_CONFIG_DIR:?the Claude Code folder}
fail() {
  echo "install-fewer: $*" >&2
  exit 1
}
# (what compares two files in this container; a failed check's line names it)
if command -v cmp >/dev/null 2>&1; then
  with=cmp
elif command -v cksum >/dev/null 2>&1; then
  with=cksum
elif command -v sha256sum >/dev/null 2>&1; then
  with=sha256sum
else
  with=
fi
same() {
  case $with in
    cmp) cmp -s "$1" "$2" ;;
    cksum) [ "$(cksum <"$1")" = "$(cksum <"$2")" ] ;;
    *) [ "$(sha256sum <"$1")" = "$(sha256sum <"$2")" ] ;;
  esac
}
claude plugin marketplace add "$src" </dev/null
fewer install --yes </dev/null
[ -f "$dir/agents/fewer-lean.md" ] || fail "fewer install wrote no fewer-lean agent into $dir"
grep -qF "\"$src\"" "$dir/plugins/known_marketplaces.json" 2>/dev/null || fail "the marketplace fewer is not $src"
grep -qF '"fewer@fewer": true' "$dir/settings.json" 2>/dev/null || fail "$dir/settings.json does not turn fewer@fewer on"
[ -n "$with" ] || fail "this container has no cmp, cksum or sha256sum: the plugin installed cannot be compared with $src"
for f in hooks.json fewer.mjs; do
  found=
  seen=0
  # (Claude Code keeps a plugin under plugins/cache/MARKETPLACE/PLUGIN/VERSION/: up to six
  # folders below plugins/ are looked at)
  for p in "$dir"/plugins/*/hooks/"$f" "$dir"/plugins/*/*/hooks/"$f" "$dir"/plugins/*/*/*/hooks/"$f" "$dir"/plugins/*/*/*/*/hooks/"$f" "$dir"/plugins/*/*/*/*/*/hooks/"$f" "$dir"/plugins/*/*/*/*/*/*/hooks/"$f"; do
    [ -f "$p" ] || continue
    seen=$((seen + 1))
    if same "$p" "$src/plugin/hooks/$f"; then
      found=$p
      break
    fi
  done
  [ -n "$found" ] || fail "no plugin installed in $dir has $src/plugin/hooks/$f byte for byte ($seen named $f under $dir/plugins, compared with $with)"
done
fewer --version
