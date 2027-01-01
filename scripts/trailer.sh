#!/usr/bin/env bash
# Records a run, picture and sound, into a video.
#
#   scripts/trailer.sh OUT.mp4 FRAMES [game options...]
#   scripts/trailer.sh boss.mp4 1500 --autoplay --level 1-3
#
# Needs no screen and no sound card: xvfb-run and ffmpeg.
set -euo pipefail

if [ $# -lt 2 ]; then
    sed -n '2,7s/^# \{0,1\}//p' "$0" >&2
    exit 2
fi
out=$1 frames=$2
shift 2
game=$(cd "$(dirname "$0")/.." && pwd)
(cd "$game" && cargo build --release)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
xvfb-run -a -s "-screen 0 1280x720x24" \
    "$game/target/release/nicolo_bros" "$@" --frames "$frames" --record "$dir"
ffmpeg -y -loglevel error -framerate 60 -i "$dir/%05d.png" -i "$dir/sound.wav" \
    -c:v libx264 -crf 20 -pix_fmt yuv420p -c:a aac -b:a 160k -shortest -movflags +faststart "$out"
echo "$out"
