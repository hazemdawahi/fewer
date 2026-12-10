#!/bin/sh
# An arm's lines in Fewer's config, checked before Claude Code starts (fewer_agent.py runs it on the
# side fewer+NAME right after it put the arm's lines into the config, after `fewer install --yes`):
# Fewer's config (FEWER_HOME's, else ~/.fewer's) must hold every line of the arm's file exactly once,
# and no other line may set any of the arm's keys (the plugin reads a key's first line: a second
# one, or one with another value, would make the trial another arm than it says). The verdict goes
# to OUT (collect.py reads it); a failing check fails the setup, so the trial is one that did not
# run, never counted as the arm or as plain Fewer. Needs grep only (as install-fewer.sh).
#   sh arm-check.sh ARM OUT      (ARM: the arm's file, bench/skb/arms/NAME.conf as uploaded)
set -eu
arm=${1:?the file of the arm}
out=${2:?the file the verdict goes to}
config=${FEWER_HOME:-$HOME/.fewer}/config
verdict() {
  echo "$*" >"$out"
  echo "arm-check: $*" >&2
}
fail() {
  verdict "FAIL $*"
  exit 1
}
[ -f "$arm" ] || fail "no arm's file at $arm"
[ -f "$config" ] || fail "no Fewer config at $config"
n=0
said=
while IFS= read -r line || [ -n "$line" ]; do
  key=${line%% = *}
  value=${line#* = }
  # (the arm's own rule, plan.py's ARM_LINE: nothing here reaches a pattern but a checked key)
  case $key in "" | *[!a-z0-9_]*) fail "not a line of an arm: a key of small letters, digits and _ (line $((n + 1)))" ;; esac
  case $value in "" | " "* | *" " | *[!A-Za-z0-9_,\ ]*) fail "not a line of an arm: a value of letters, digits, _, comma and space (line $((n + 1)))" ;; esac
  [ "$line" = "$key = $value" ] || fail "not a line of an arm (line $((n + 1)))"
  same=$(grep -cxF -- "$line" "$config" || true)
  [ "$same" = 1 ] || fail "the line \"$line\" is in $config $same times, not once"
  keyed=$(grep -c "^[[:space:]]*$key[[:space:]]*=" "$config" || true)
  [ "$keyed" = 1 ] || fail "$key is set $keyed times in $config, not once (the line \"$line\" and $((keyed - 1)) more)"
  n=$((n + 1))
  said="$said; $line"
done <"$arm"
[ "$n" -gt 0 ] || fail "the arm's file $arm has no line"
verdict "ok $n lines of the arm in $config, each once, its keys set nowhere else: ${said#; }"
