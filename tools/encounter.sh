#!/bin/sh
# The encounter of the art reference, plus two close views of it: tools/encounter.sh [capture options]
root="$(dirname "$0")/.."
a="--layout 0 --actor straw_scarecrow@move@0.05@0.05,-6.6,0 --actor pumpkin_crawler@move@0.1@-1.7,-8.2,10 --actor pumpkin_crawler@idle@0.3@1.75,-8.4,-14"
"$root/tools/shot.sh" $a --arms --out "$root/tmp/r.png" "$@" &
"$root/tools/shot.sh" $a --shot 0.9,1.4,-4.2,22,-6 --shot -1.6,0.9,-6.4,0,-8 --out "$root/tmp/c.png"; wait
python "$root/tools/sheet.py" "$root/tmp/close.png" 836 2 "$root/tmp/c_0.png" "$root/tmp/c_1.png"
