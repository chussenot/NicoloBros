#!/usr/bin/env bash
# Renders the README's gallery into docs/img/ from the release build.
#
# Every image is a real frame. `--frames N` advances the game exactly 1/60 s
# per frame and `--autoplay` lets the tested bot play, so the same N gives the
# same picture on any machine. Needs xvfb-run (any X display would do).
#
#   scripts/screenshots.sh            # all images, three renders at a time
#   JOBS=1 scripts/screenshots.sh     # one at a time
set -euo pipefail

cd "$(dirname "$0")/.."
out=docs/img
jobs=${JOBS:-3}
cargo build --release
mkdir -p "$out"

# name | flags (frame counts picked by eye from an autoplay run)
shots='title|--frames 180
play|--start --frames 600
planks|--autoplay --frames 1000
checkpoint|--autoplay --frames 1600
enemies|--autoplay --frames 2200
level-clear|--autoplay --frames 3300
dash|--autoplay --character lola --frames 50
cat|--autoplay --character lola --frames 230'

render() {
    local name=${1%%|*} flags=${1#*|}
    # shellcheck disable=SC2086  # flags are deliberately word-split
    xvfb-run -a -s "-screen 0 1280x720x24" \
        ./target/release/nicolo_bros --mute $flags --screenshot "$out/$name.png" \
        >/dev/null 2>&1 || { echo "failed: $name ($flags)" >&2; return 1; }
    echo "$out/$name.png  ($flags)"
}
export -f render
export out

printf '%s\n' "$shots" | xargs -P "$jobs" -I{} bash -c 'render "$1"' _ {}
