#!/bin/sh
# Collect what a reviewer needs into one new folder: tools/review_packet.sh <new folder> <from commit> picture...
root="$(cd "$(dirname "$0")/.." && pwd -W 2>/dev/null || pwd)"; out="$1"; from="$2"; shift 2
[ -e "$out" ] && { echo "$out exists"; exit 1; }
mkdir -p "$out/pictures"; cp "$@" "$out/pictures/"
{ git -C "$root" log --no-merges --format='%h %s%n%b' "$from..HEAD"; git -C "$root" diff --stat "$from..HEAD" -- crates assets_src tools web | tail -80; } > "$out/changes.txt"
for f in suite runs owner criteria; do cp "$root/tmp/$f".* "$out/" 2>/dev/null; done; ls -R "$out"
