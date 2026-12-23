#!/bin/sh
# Work the game's screens with scripted keys: tools/drive.sh "<steps>" [folder]. Uses its own profile in <folder>/data.
R=$(cd "$(dirname "$0")/.." && pwd -W 2>/dev/null || pwd); O="${2:-$R/tmp/drive}"
PA_DATA="${PA_DATA:-$O/data}" exec "$R/target/release/permanent-autumn" drive "$1" "$O"
