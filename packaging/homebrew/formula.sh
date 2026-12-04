#!/bin/sh
# formula.sh: Fewer's Homebrew formula for a release: fewer.rb (beside this script) with its four
# tarballs' links and their checksums from the release's SHA256SUMS. A release's own links name
# its version (.../download/vX/...), which Homebrew reads from them, so the version line is left
# out (brew audit calls it redundant there); FEWER_DOWNLOAD's links do not, so they keep it.
#
#   sh packaging/homebrew/formula.sh [-o FILE] TAG [SHA256SUMS]
#
#   TAG          the release's tag, such as v1.2.15 (the first that knows Homebrew; older ones
#                are refused)
#   SHA256SUMS   the release's SHA256SUMS file; without it, downloaded from the release
#   -o FILE      write the formula to FILE, once all of it is filled; else to stdout
#
# Each release's tap update is then one command, with a clone of the tap beside this repository
# (then commit and push the tap):
#   sh packaging/homebrew/formula.sh -o ../homebrew-fewer/Formula/fewer.rb v1.2.15
# FEWER_DOWNLOAD names another folder for the tarballs than the release's own (a file:// one in
# .github/workflows/homebrew.yml, which installs the formula from tarballs it builds itself).
set -eu

here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
die() { printf 'formula.sh: %s\n' "$*" >&2; exit 1; }
usage="usage: sh formula.sh [-o FILE] TAG [SHA256SUMS]"

out=""
if [ "${1:-}" = "-o" ]; then
    [ $# -ge 2 ] || die "$usage"
    out=$2
    shift 2
fi
[ $# -ge 1 ] && [ $# -le 2 ] || die "$usage"
tag=$1
case "$tag" in
    v[0-9]*.[0-9]*) ;;
    *) die "$tag is not a release's tag, such as v1.2.15 ($usage)" ;;
esac
# (a release before 1.2.15 does not know Homebrew: its fewer update would send people to the
# one-line install, and on Linux its install would give Claude Code a Cellar folder. The
# workflow's own tarballs, named by FEWER_DOWNLOAD, are any version)
if [ -z "${FEWER_DOWNLOAD:-}" ] && ! printf '%s\n' "${tag#v}" | awk -F. '{ exit !($1 > 1 || ($1 == 1 && $2 > 2) || ($1 == 1 && $2 == 2 && $3 + 0 >= 15)) }'; then
    die "$tag is older than v1.2.15, the first release whose fewer knows Homebrew"
fi
release=https://github.com/hazemdawahi/fewer/releases/download/$tag
base=${FEWER_DOWNLOAD:-$release}
base=${base%/}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if [ $# -eq 2 ]; then
    [ -f "$2" ] || die "$2: no such file"
    sums=$2
else
    command -v curl >/dev/null 2>&1 || die "curl is needed to download the release's SHA256SUMS (or give the file: $usage)"
    curl -fsSL "$release/SHA256SUMS" -o "$tmp/SHA256SUMS" || die "could not download $release/SHA256SUMS"
    sums=$tmp/SHA256SUMS
fi
[ -s "$sums" ] || die "$sums is empty"

# (the release's SHA256SUMS first: each tarball's checksum by its name; then the formula: the
# version line gets the tag's version for FEWER_DOWNLOAD's links and is left out for the release's
# own, each url line the tarball's link, and the sha256 line after it that tarball's checksum.
# Written whole, or not at all)
awk -v version="${tag#v}" -v base="$base" -v keep="${FEWER_DOWNLOAD:+yes}" '
    FNR == NR {
        sub(/\r$/, "")
        name = $2
        sub(/^\*/, "", name)
        sum[name] = $1
        next
    }
    /^[ \t]*version "/ {
        versions++
        if (keep != "yes") next
        match($0, /^[ \t]*/)
        print substr($0, 1, RLENGTH) "version \"" version "\""
        next
    }
    /^[ \t]*url "/ {
        match($0, /^[ \t]*/)
        lead = substr($0, 1, RLENGTH)
        name = $0
        sub(/"[ \t]*$/, "", name)
        sub(/.*\//, "", name)
        s = sum[name]
        if (length(s) != 64 || s !~ /^[0-9a-f]+$/) {
            printf "formula.sh: %s has no checksum in the SHA256SUMS given\n", name > "/dev/stderr"
            bad = 1
        }
        print lead "url \"" base "/" name "\""
        want = name
        urls++
        next
    }
    /^[ \t]*sha256 "/ {
        if (want == "") {
            print "formula.sh: a sha256 line with no url line before it" > "/dev/stderr"
            bad = 1
        }
        match($0, /^[ \t]*/)
        print substr($0, 1, RLENGTH) "sha256 \"" sum[want] "\""
        want = ""
        sums++
        next
    }
    { print }
    END {
        if (versions != 1 || urls != 4 || sums != 4) {
            printf "formula.sh: %s is not the formula this fills (1 version, 4 url and 4 sha256 lines; it has %d, %d and %d)\n", FILENAME, versions, urls, sums > "/dev/stderr"
            bad = 1
        }
        exit bad
    }
' "$sums" "$here/fewer.rb" > "$tmp/fewer.rb" || die "nothing was written"
if [ -n "$out" ]; then
    cp "$tmp/fewer.rb" "$out"
    printf 'formula.sh: wrote %s, the formula of Fewer %s.\n' "$out" "${tag#v}" >&2
else
    cat "$tmp/fewer.rb"
fi
