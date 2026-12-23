#!/bin/sh
# Play a scripted scene and photograph it with the interface: tools/play.sh "<script>" [out.png] [options]
R=$(cd "$(dirname "$0")/.." && pwd -W 2>/dev/null || pwd); S="$1"; O="${2:-$R/tmp/play.png}"; shift; [ $# -gt 0 ] && shift
exec "$R/target/release/permanent-autumn" capture --play "$S" --out "$O" "$@"
