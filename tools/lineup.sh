#!/bin/sh
# Creatures in a row on the bridge road of Cider Hill, by clip and time: tools/lineup.sh <out.png> <spacing> name[@clip@time] ...
root="$(dirname "$0")/.."; out="$1"; gap="$2"; shift 2; n=$#; i=0; a=""
for c in "$@"; do
  case "$c" in *@*) ;; *) c="$c@idle@0.3";; esac
  x=$(awk "BEGIN{print ($i-($n-1)/2)*$gap}"); a="$a --actor $c@$x,-8,12"; i=$((i+1))
done
back=$(awk "BEGIN{d=$n*$gap*0.62; print -8+(d<3?3:d)}")
"$root/tools/shot.sh" --layout 0 $a --shot "0,1.7,$back,0,-4" --out "$out"
