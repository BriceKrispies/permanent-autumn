#!/bin/sh
# Capture with shaders read from the source tree: tools/shot.sh --shot ref --out tmp/a.png
root="$(dirname "$0")/.."
PA_SHADERS="$root/crates/pa_render/src/shaders" "$root/target/release/permanent-autumn" capture "$@" 2>&1 | grep -v INFO
