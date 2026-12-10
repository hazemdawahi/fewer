#!/bin/sh
# The Fewer side's skills, checked at the end of the trial's setup, before Claude Code starts
# (fewer_agent.py runs it right after Harbor's own copy of the task's skills into Claude Code's
# folder, the copy the plain side gets too): Claude Code's folder must hold every skill Harbor was
# given (SKILLS: the folder Harbor put them in) with its SKILL.md byte for byte, no skill that
# neither Harbor nor the image (~/.claude/skills, which Harbor copies too) put there, and its
# settings.json must name none of them in skillOverrides (which hides a skill or lists it by name
# only). The verdict goes to OUT (collect.py reads it); a failing check fails the setup, so the
# trial is one that did not run with its skills and is never counted. Needs no find and no cmp
# (as install-fewer.sh: a small image comes without them).
#   sh skills-check.sh SKILLS OUT
set -eu
skills=${1:?the folder of the skills Harbor was given}
out=${2:?the file the verdict goes to}
dir=${CLAUDE_CONFIG_DIR:?the Claude Code folder}
verdict() {
  echo "$*" >"$out"
  echo "skills-check: $*" >&2
}
fail() {
  verdict "FAIL $*"
  exit 1
}
if command -v cmp >/dev/null 2>&1; then
  with=cmp
elif command -v cksum >/dev/null 2>&1; then
  with=cksum
elif command -v sha256sum >/dev/null 2>&1; then
  with=sha256sum
else
  fail "this container has no cmp, cksum or sha256sum: the skills cannot be compared"
fi
same() {
  case $with in
    cmp) cmp -s "$1" "$2" ;;
    cksum) [ "$(cksum <"$1")" = "$(cksum <"$2")" ] ;;
    *) [ "$(sha256sum <"$1")" = "$(sha256sum <"$2")" ] ;;
  esac
}
# (settings.json's skillOverrides on one line: its values are words, so the object ends at the
# first closing brace)
overrides=
if [ -f "$dir/settings.json" ]; then
  overrides=$(sed -n 'H;${x;s/\n/ /g;p;}' "$dir/settings.json" | sed -n 's/.*"skillOverrides"[[:space:]]*:[[:space:]]*{\([^}]*\)}.*/\1/p')
fi
n=0
names=
for d in "$skills"/*/; do
  [ -f "$d/SKILL.md" ] || continue
  name=${d%/}
  name=${name##*/}
  n=$((n + 1))
  names="$names $name"
  [ -f "$dir/skills/$name/SKILL.md" ] || fail "the skill $name is not in $dir/skills"
  same "$d/SKILL.md" "$dir/skills/$name/SKILL.md" || fail "$dir/skills/$name/SKILL.md is not the SKILL.md Harbor was given (compared with $with)"
  case $overrides in *"\"$name\""*) fail "$dir/settings.json names the skill $name in skillOverrides" ;; esac
done
[ "$n" -gt 0 ] || fail "no skill in $skills"
for d in "$dir"/skills/*/; do
  [ -d "$d" ] || continue
  name=${d%/}
  name=${name##*/}
  [ -f "$skills/$name/SKILL.md" ] || [ -d "$HOME/.claude/skills/$name" ] || fail "$dir/skills/$name is neither a skill Harbor was given nor one of the image's own"
done
verdict "ok $n skills in $dir/skills as Harbor gave them, none in skillOverrides:$names"
