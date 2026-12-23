#!/bin/sh
# The reference camera large, with two further views below: tools/view.sh [capture options]
root="$(dirname "$0")/.."
"$root/tools/shot.sh" --layout 0 --out "$root/tmp/a.png" --shot ref --shot 0,1.65,0,180,0 --shot -14,12,-14,-20,-15 "$@" | tail -4
python "$root/tools/view.py" "$root/tmp"
