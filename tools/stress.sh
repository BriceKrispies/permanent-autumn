#!/bin/sh
# Frame-time table of the fixed stress scenes: tools/stress.sh [name] [--frames N] [--size WxH] [--quality low|medium|high]
R=$(cd "$(dirname "$0")/.." && pwd -W 2>/dev/null || pwd)
exec "$R/target/release/permanent-autumn" stress "$@"
