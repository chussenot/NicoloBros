#!/usr/bin/env bash
# A session of play for docs/phase-8: builds the game, opens it once for each thing
# to play, asks a few questions, and writes a report beside the recording.
#
#   scripts/playtest.sh 1         movement (then 2 heroes, 3 chance, 4 opponents, 5 runs)
#   scripts/playtest.sh first     somebody who has never seen the game
#   scripts/playtest.sh two       two players, one keyboard
#   scripts/playtest.sh --send    sends the sessions as a pull request
#
# PLAYTEST_ARGS: more options for the game at each launch, for a run without a player.
set -euo pipefail

cd "$(dirname "$0")/.."
sessions=docs/phase-8/sessions
# Where the game is built, whatever the settings of this computer.
export CARGO_TARGET_DIR="$PWD/target"
game=target/release/nicolo_bros

usage() {
    sed -n '2,10s/^# \{0,1\}//p' scripts/playtest.sh >&2
    exit 2
}
[ $# -eq 1 ] || usage

# Writes the report of a session beside it: later versions of the game cannot.
report() {
    if "$game" --report "$1" >"$1.part" && [ -s "$1.part" ]; then
        mv -f "$1.part" "${1%.session}.md"
    else
        rm -f "$1.part"
        echo "No report could be written for $1. The recording is kept." >&2
    fi
}

# Whether this file is on main already, or in a pull request.
is_sent() {
    local mine ref
    mine=$(git hash-object "$1")
    for ref in $(git for-each-ref --format='%(refname)' refs/remotes/origin/main refs/remotes/origin/playtest); do
        [ "$(git rev-parse -q --verify "$ref:$1" || true)" != "$mine" ] || return 0
    done
    return 1
}

send() {
    trap 'echo "Not sent. Your sessions are still in $sessions: try again." >&2' EXIT
    git fetch -q --prune origin main '+refs/heads/playtest/*:refs/remotes/origin/playtest/*'
    for file in "$sessions"/*.session; do
        [ -e "$file" ] || continue
        # The terminal was closed before the end.
        [ -s "${file%.session}.md" ] || { [ -x "$game" ] && report "$file"; } || true
    done
    new=()
    for file in "$sessions"/*.session "$sessions"/*.md; do
        if [ -e "$file" ] && ! is_sent "$file"; then new+=("$file"); fi
    done
    if [ ${#new[@]} -eq 0 ]; then
        trap - EXIT
        echo "There is no session that was not sent already."
        return
    fi
    # Beside this checkout, which may be in the middle of something else.
    tree=$(mktemp -d)
    trap 'git worktree remove --force "$tree" || true
        echo "Not sent. Your sessions are still in $sessions: try again." >&2' EXIT
    git worktree add -q --detach "$tree" origin/main
    mkdir -p "$tree/$sessions"
    cp "${new[@]}" "$tree/$sessions/"
    # Ignored, so that a later pull may put the same files here without complaint.
    git -C "$tree" add --force -- "$sessions"
    branch=playtest/$(date +%Y%m%d-%H%M%S)
    # No hooks: those of Beads would add its own files.
    git -C "$tree" commit -q --no-verify -m "Playtest sessions"
    git -C "$tree" push -q --no-verify origin "HEAD:refs/heads/$branch"
    git worktree remove --force "$tree"
    trap - EXIT
    echo "Pushed $branch:"
    printf '  %s\n' "${new[@]}"
    if ! command -v gh >/dev/null || ! gh pr create --base main --head "$branch" \
        --title "Playtest sessions" --body "Recorded by \`scripts/playtest.sh\`."; then
        echo "Now open its pull request on GitHub:"
        git remote get-url origin | sed -nE \
            "s#^(ssh://)?([^@/]+@|https://([^@/]+@)?)([^:/]+)[:/](.*)\$#https://\4/\5#; s#(\.git)?/*\$#/compare/main...$branch?expand=1#p"
    fi
}

# A recording plays again only with the code it was made with.
check_code() {
    git fetch -q origin main 2>/dev/null || true
    if [ -n "$(git status --porcelain -- src worlds audio build.rs Cargo.toml Cargo.lock)" ]; then
        echo "Note: the game has changes that are not committed. Nobody else can replay this session."
    elif [ -z "$(git branch -r --contains HEAD)" ]; then
        echo "Note: this version was never pushed. Nobody else can replay this session."
    fi
    if ! git merge-base --is-ancestor origin/main HEAD 2>/dev/null; then
        echo "Note: there is a later version on main. To play that one: Ctrl-C, then git pull."
    fi
}

# What to play: a line for the player, then the game's options.
launches=() questions=()
play() { launches+=("$1" "$2"); }
ask() { questions+=(--ask "$1"); }

case $1 in
    --send) send; exit ;;
    1)
        name=1-movement
        play "The movement room, as Lola. C: dash. V: cat." "--lab momentum --character lola"
        play "The same room, as Nico. Down in a jump: slam." "--lab momentum --character nico"
        play "Level 1-2, as you like." "--level 1-2"
        ask "When did you lose control?"
        ask "Which move would you miss most?"
        ;;
    2)
        name=2-two-heroes
        play "A room for two heroes: Q changes hero, E has the other one wait." "--both --lab duo"
        play "Level 1-2 with both." "--both --level 1-2"
        ask "When did you switch because you wanted to?"
        ask "When was the other one in the way?"
        ;;
    3)
        name=3-chance
        play "The room of chance." "--lab fate"
        play "Level 2-1 with chance." "--fate --level 2-1"
        play "Level 2-1 without." "--level 2-1"
        ask "What did you decide, and on what?"
        ask "Which version of 2-1 would you play again?"
        ;;
    4)
        name=4-opponents
        play "The king's room." "--lab king"
        play "Level 1-3, and its king." "--level 1-3"
        ask "Did he learn, or was he random?"
        ask "Which hit was unfair?"
        ;;
    5)
        name=5-runs
        play "Press R on the title screen, and again after each run: three runs." ""
        ask "What do you remember?"
        ask "Did you want a fourth run?"
        ;;
    first)
        name=first-contact
        play "Levels 1-1 to 1-3. Explain nothing." "--level 1-1"
        ;;
    two)
        name=two-players
        play "Level 1-2. Nico: A D W S, left Shift. Lola: arrows, right Shift, right Ctrl, / for the cat." "--two-players --level 1-2"
        play "A run, if you want more." "--two-players --run"
        ;;
    *) usage ;;
esac
ask "What did you hear that helped, or annoyed?"

check_code
cargo build --release --locked
name=$name-$(date +%Y%m%d-%H%M%S)
file=$sessions/$name.session
# Not the save of your own games. The recording has in it what it held.
save=target/playtest/$name.toml
mkdir -p target/playtest
count=$((${#launches[@]} / 2))

echo
echo "Play for a quarter of an hour at most. In the game, G marks a good moment and B a bad one."
echo "Close the window when you have had enough of a part ($count here); questions come at the end."
# Ctrl-C ends the playing, not the session.
trap : INT
for ((i = 0; i < ${#launches[@]}; i += 2)); do
    echo
    echo "$((i / 2 + 1))/$count. ${launches[i]}"
    status=0
    # Words, on purpose: none has a space in it.
    # shellcheck disable=SC2086
    "$game" ${launches[i + 1]} --save "$save" --playtest "$name" ${PLAYTEST_ARGS:-} || status=$?
    [ -e "$file" ] || { echo "The game did not start: nothing was recorded." >&2; exit 1; }
    case $status in
        0) ;;
        130) echo "Stopped here. What was played is kept."; break ;;
        *) echo "The game stopped with an error ($status). What was played is kept." ;;
    esac
done
echo
"$game" --playtest "$name" "${questions[@]}" || echo "The other questions were left out."
report "$file"
echo
echo "Recorded in $file."
echo "To send it: scripts/playtest.sh --send"
