#!/bin/sh
# The art reference as a moment of real play, with the interface: tools/refscene.sh [out.png] [options]
O="${1:-$(dirname "$0")/../tmp/play.png}"; [ $# -gt 0 ] && shift
exec sh "$(dirname "$0")/play.sh" "peace item:Golden_Apple,3 item:Honeycomb,2 item:Acorn,7 item:Swallow_Feather,4 item:Spotted_Mushroom,6 item:Horseshoe,1 coins:126 hurt:28 wait:20 enemy:StrawScarecrow,0.2,-9.5 enemy:PumpkinCrawler,-2.2,-11 enemy:PumpkinCrawler,3,-11 wait:2 hold:fire,14 shot hold:fire,22 shot" "$O" --layout 0 "$@"
