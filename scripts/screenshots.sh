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

# The map is drawn from a copy: a run may write to its save.
save=$(mktemp)
trap 'rm -f "$save"' EXIT
cp -f scripts/demo-save.toml "$save"

# name | flags (frame counts picked by eye from an autoplay run)
shots="title|--frames 180
map|--map --save $save --frames 200
play|--start --frames 90
caverns|--autoplay --level 2-2 --frames 200
glacier|--autoplay --level 3-star --frames 260
boss-beetle|--autoplay --level 1-3 --frames 1000
boss-bat|--autoplay --level 2-3 --frames 1000
boss-spines|--autoplay --level 3-3 --frames 1200
level-clear|--autoplay --level 1-3 --frames 1500
dash|--autoplay --level 1-2 --character lola --frames 50
cat|--autoplay --level 1-2 --character lola --frames 230"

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
