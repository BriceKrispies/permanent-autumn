#!/bin/sh
# Six views of a region layout on one sheet: tools/tour.sh <region 1-5> <layout> [out folder]
R=$(cd "$(dirname "$0")/.." && pwd -W 2>/dev/null || pwd); O="${3:-$R/tmp/tour}"; n="$O/r$1_$2"
"$R/tools/shot.sh" --region "$1" --layout "$2" --shot ref --shot aerial --shot arena --shot goal0 --shot goal1 --shot goal2 --out "$n.png" | grep draws | sed 's/.*png/ /'
python "$R/tools/sheet.py" "$n.png" 836 3 "${n}_0.png" "${n}_1.png" "${n}_2.png" "${n}_3.png" "${n}_4.png" "${n}_5.png"; echo "$n.png"
