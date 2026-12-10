#!/usr/bin/env bash
# Replays the `pact plan next` validation of docs/plan-next-validation.md in a
# throwaway clone, so this repository's own ledger and plan are never touched.
#
#   scripts/plan-next-validation.sh <empty-dir> [pact-binary]
#
# Exits non-zero on the first expectation that does not hold. Needs git, jq and
# a pact with `plan next` (0.21+ or a build of its feat/phase-3a branch).
set -euo pipefail

DIR=${1:?usage: $0 <empty-dir> [pact-binary]}
PACT=${2:-pact}
SRC=$(git -C "$(dirname "$0")/.." rev-parse --show-toplevel)
[ -z "$(ls -A "$DIR" 2>/dev/null)" ] || { echo "$DIR is not empty" >&2; exit 2; }

fail() { echo "FAIL: $*" >&2; exit 1; }
ok() { echo "ok: $*"; }
pact() { "$PACT" "$@"; }
next() { PACT_AGENT=orch pact plan next --manifest docs/plan-next-validation/plan.jsonl --json; }
beads() { jq -r '[.candidates[].bead]|join(" ")'; }
# Every file under .pact/ except the per-invocation liveness stamp (activity/).
state() { find .pact -type f -not -path '.pact/activity/*' -print0 | sort -z | xargs -0 sha256sum; }

git clone -q "$SRC" "$DIR"
cd "$DIR"
git config user.email validation@example.invalid
git config user.name validation
# The manifest as it is in the source checkout, committed or not.
mkdir -p docs/plan-next-validation
command cp -f "$SRC/docs/plan-next-validation/plan.jsonl" docs/plan-next-validation/plan.jsonl
export PACT_AGENT=orch

pact plan lint docs/plan-next-validation/plan.jsonl >/dev/null
for kv in "concurrency-cap 2" "dispatch-max 20m" "merge-lag-max 30m" "retry-max 2"; do
  set -- $kv
  pact context set "policy.$1" "$2" >/dev/null
done

# 1. Ready set and dependency order: the critical path first.
v=$(next)
[ "$(beads <<<"$v")" = "nb-pv1 nb-pv2 nb-pv3" ] || fail "order: $(beads <<<"$v")"
[ "$(jq -r '[.blocked[]|"\(.bead)<\(.blocked_by|join(","))"]|join(" ")' <<<"$v")" = "nb-pv4<nb-pv1 nb-pv5<nb-pv4,nb-pv2" ] \
  || fail "blocked: $(jq -c .blocked <<<"$v")"
[ "$(jq -r '.candidates[0].chain' <<<"$v")" = 2 ] || fail "nb-pv1 chain"
[ "$(jq -r '.advisory' <<<"$v")" = true ] || fail "advisory"
ok "ready set nb-pv1 nb-pv2 nb-pv3, critical path first; nb-pv4 and nb-pv5 blocked on what they wait for"

# 2. A live lease on a declared file: the candidate goes last, the holder named.
PACT_AGENT=w-hotfix pact lease acquire src/audio/tests.rs --note "nb-hot: unplanned audio fix" >/dev/null 2>&1
v=$(next)
[ "$(beads <<<"$v")" = "nb-pv1 nb-pv2 nb-pv3" ] || fail "held order: $(beads <<<"$v")"
[ "$(jq -r '.candidates[2].held[0]|"\(.agent) \(.bead) \(.path)"' <<<"$v")" = "w-hotfix nb-hot src/audio/tests.rs" ] \
  || fail "held: $(jq -c '.candidates[2].held' <<<"$v")"
[ "$(jq -r '"\(.in_flight.count) \(.slots) \([.candidates[].within_cap]|join(","))"' <<<"$v")" = "1 1 true,false,false" ] \
  || fail "cap: $(jq -c '{in_flight,slots}' <<<"$v")"
ok "nb-pv3 held by w-hotfix (nb-hot); cap 2 with 1 in flight leaves 1 slot"

# 3. Missing information is said, not guessed.
jq -e '.missing|any(startswith("no dispatched rows"))' <<<"$v" >/dev/null || fail "dispatch unknown not said"
v0=$(PACT_AGENT=orch pact plan next --json)
jq -e '.candidates[0].held == null and (.missing|any(startswith("no manifest")))' <<<"$v0" >/dev/null \
  || fail "no-manifest overlap not unknown"
ok "unknowns reported: dispatch, and overlap without a manifest"

# 4. Same state, same answer, and nothing written.
before=$(state)
a=$(next); b=$(next)
strip='del(.candidates[].ready_secs, .candidates[].reasons)'
[ "$(jq -S "$strip" <<<"$a")" = "$(jq -S "$strip" <<<"$b")" ] || fail "two answers differ"
[ "$before" = "$(state)" ] || fail ".pact/ changed under plan next"
ok "repeatable, and .pact/ byte-identical across two calls"

# 5. Land nb-pv1 through pact merge: nb-pv4 becomes ready.
git switch -q -c pv1
PACT_AGENT=w-pv1 pact lease acquire src/game/tests/determinism.rs --note "nb-pv1: validation stand-in" >/dev/null 2>&1
git commit -q --allow-empty -m "test: nb-pv1 stand-in" --trailer Pact-Agent=w-pv1
PACT_AGENT=w-pv1 pact lease release --all >/dev/null 2>&1
git switch -q main
pact merge pv1 --verify true >/dev/null 2>&1 || fail "merge"
v=$(next)
# nb-pv2 and nb-pv4 both unblock a chain of 1: the older-ready one goes first.
[ "$(beads <<<"$v")" = "nb-pv2 nb-pv4 nb-pv3" ] || fail "after merge: $(beads <<<"$v")"
ok "after nb-pv1 lands: nb-pv4 ready, behind the older nb-pv2; nb-pv3 still held"

PACT_AGENT=w-hotfix pact lease release --all >/dev/null 2>&1
echo "all expectations hold; clone left in $DIR"
