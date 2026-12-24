#!/bin/sh
# What a game critic plays with (docs/roles/game_critic.md). Everything lands in tmp/critics/<name>/<visit>; a visit is a
# new folder. Runs wait their turn for the machine and are capped in memory and time.
#   tools/critic.sh play  <name>/<visit> <seed> <character 1-4> <seconds between pictures>
#   tools/critic.sh steps <name>/<visit> "<drive steps>"
#   tools/critic.sh look  <name>/<visit> <region 1-5> <layout 0-2> <shot>...
#   tools/critic.sh sheet <name>/<visit> <columns> <first picture number> <last>   (pictures of a play or auto)
set -e
R=$(cd "$(dirname "$0")/.." && pwd -W 2>/dev/null || pwd); cd "$R"
what="$1"; visit="$2"; shift 2
echo "$visit" | grep -qE '^[a-z0-9_-]+/[a-z0-9_-]+$' || { echo "a visit is <name>/<visit>, in a-z 0-9 _ -"; exit 1; }
O="$R/tmp/critics/$visit"
if [ "$what" = sheet ]; then
    out="$O/sheet_$2_$3.png"; list=""; n="$2"
    while [ "$n" -le "$3" ]; do
        for f in "$O/human_$(printf %04d "$n").png" "$O/auto0_$(printf %03d "$n").png"; do [ -f "$f" ] && list="$list $f"; done
        n=$((n + 1))
    done
    python tools/sheet.py "$out" 640 "$1" $list; echo "$out"; exit
fi
[ -e "$O" ] && { echo "$O exists: use a new visit"; exit 1; }
mkdir -p "$O"
case "$what" in
    play) CAP_ARGS="drive \"human:$1,$2:$3\" \"$O\"";;
    steps) CAP_ARGS="drive \"$1\" \"$O\"";;
    look) region="$1"; layout="$2"; shift 2; CAP_ARGS="capture --region $region --layout $layout --out \"$O/look.png\""
        for s in "$@"; do CAP_ARGS="$CAP_ARGS --shot $s"; done;;
    *) echo "play, steps, look or sheet"; exit 1;;
esac
export CAP_ARGS CAP_EXE="$R/target/critic/permanent-autumn.exe" PA_DATA="$O/data"
workgraph slot run --label "critic $visit" -- powershell -NoProfile -ExecutionPolicy Bypass -File tools/capped.ps1 -WallSec 900 > "$O/log.txt" 2>&1 || echo "ended with an error or a lost run"
grep -v INFO "$O/log.txt" | cut -c1-260 | tail -40; echo "$O: $(ls "$O" | grep -c png) pictures"
