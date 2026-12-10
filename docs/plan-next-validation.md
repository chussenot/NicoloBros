# NicoloBros as a regression workload for pact and recount

This repository is a finished game with its own coordination record: a pact
ledger (`.pact/events.jsonl`, `.pact/messages.jsonl`, `.pact/plan.json`), a
Beads audit sidecar (`.beads/interactions.jsonl`) and `Pact-Agent` trailers in
its history. That makes it a fixed, real input for the tools that coordinated
it. Nothing here makes the game depend on pact or recount: the files below are
documentation and a shell script, and the game builds and tests without either.

## Baseline (2026-12-10, `main` at `4def06b`)

Recorded with pact 0.20.0 and recount 0.5.0 built from their working trees:
pact at `14eac43`, plus the `plan next` work then uncommitted, and recount at
`188e633`, plus its policy report.

| What | Value |
|---|---|
| Commits | 22; `Pact-Agent` trailers: orchestrator 13, frontend 2, audio-sono 2, core-sim 1, none 4 |
| Ledger | 95 rows: 39 `acquired`, 39 `released`, 6 `left`, 5 `context`, 4 `read`, 2 `merged` |
| Messages | 3 |
| Plan | 5 beads in 4 waves: `nb-ajl` → (`nb-5ng`, `nb-fac`) → `nb-a3s` → `nb-qol` |
| Tracker | 5 closes in `.beads/interactions.jsonl`, closure coverage 5/5 |
| `recount friction` | 1 run, peak concurrency 3, 2 `merged` rows, 1 finding (orchestration, 422 s measured), every `policy.*` `null` ("not set") |
| `pact plan ready` | `cc/zen-knuth-fgolc0` (`nb-06x`) finished, not merged |
| `pact plan next` | no candidate; four policies not set; overlap unknown without a manifest |

`plan ready`'s one entry is correct by pact's rule and still a known gap: PR #2
merged on GitHub, which writes no `merged` row, so pact cannot tell it landed.

The handoff pilot inside this run (`nb-fac` free text, `nb-5ng` structured, both
into `nb-a3s`) is **uncontrolled and inconclusive**. Its 622 s against 152 s
from send to the receiver's first activity is confounded by send order: the two
were sent by different predecessors at different times to one receiver. It is
not evidence about structured handoffs. A controlled run follows the Experiment D
protocol in pact's `docs/studies/adaptive-agent-fleet-engineering/experiment-d.md`.

## The `plan next` validation workload

Five small maintenance beads, planned and **not implemented**: they exist to
give `pact plan next` a dependency chain, independent work and a lease overlap.
Manifest: [`plan-next-validation/plan.jsonl`](plan-next-validation/plan.jsonl).

| Bead | Wave | Depends on | Task | Acceptance | Verify |
|---|---|---|---|---|---|
| `nb-pv1` | 1 | — | A determinism test: two autopilot runs of level 1 from the same seed end in the same world state | The test fails if any tick's state is made to depend on wall-clock time | `cargo test --lib game::tests::determinism` |
| `nb-pv2` | 1 | — | `docs/simulation.md`: the 120 Hz fixed-step contract and what reads it | States the tick rate, the accumulator, and that rendering never advances the simulation | `grep -q '120 Hz' docs/simulation.md` |
| `nb-pv3` | 1 | — | An audio test that every cue the director can emit has a rendered sample | Removing one sample makes it fail | `cargo test --lib audio::tests` |
| `nb-pv4` | 2 | `nb-pv1` | An autopilot time budget: level 1 completes within a fixed tick count | The bound is derived from a recorded run, with its margin stated | `cargo test --lib game::tests::autopilot` |
| `nb-pv5` | 3 | `nb-pv4`, `nb-pv2` | README: what the determinism guarantee is, linking `docs/simulation.md` | No claim the tests do not check | `cargo test && grep -q simulation.md README.md` |

## Running the validation

```bash
scripts/plan-next-validation.sh /path/to/empty-dir [path/to/pact]
```

It clones this repository into the empty directory and does everything there:
lints the manifest, records four policies (`concurrency-cap 2`, `dispatch-max
20m`, `merge-lag-max 30m`, `retry-max 2`), and checks:

1. **Ready set and order.** `nb-pv1 nb-pv2 nb-pv3`: `nb-pv1` first because it
   unblocks a chain of two; `nb-pv4` and `nb-pv5` are listed as blocked, each with
   the beads it waits for.
2. **Lease conflict.** An unplanned holder (`w-hotfix`, bead `nb-hot`) leases
   `src/audio/tests.rs`; `nb-pv3` goes last with the holder, its bead and the path
   named. With one bead in flight and a cap of 2, one slot is left: only `nb-pv1`
   is within the cap.
3. **Honest unknowns.** The output says in-flight attempts are estimated from
   leases (pact records no dispatch) and, without `--manifest`, that file overlap
   is unknown (`held: null`).
4. **Repeatable and read-only.** Two calls on the same state give the same answer
   apart from ages, and every file under `.pact/` is byte-identical before and
   after, except the per-invocation liveness stamp under `.pact/activity/`.
5. **Dependencies respected.** After `nb-pv1` lands through `pact merge` (an empty
   stand-in commit; nothing is implemented), `nb-pv4` becomes ready. It ranks
   behind `nb-pv2`, which unblocks an equal chain and has been ready longer.

Result on 2026-12-10, twice, in two fresh directories: all expectations hold.
recount read the clone's policies back: four `observed` figures from
`context-row`, durations in seconds.

What this does **not** validate: an orchestrator running real agents from `plan
next`. The holders and the landing are scripted. pact's Phase 3 definition of
done still asks for a real wave.

## The real wave (run `2026-12-10-pvwave`)

The same five beads, implemented by real headless workers (`claude -p`, Sonnet
5.5, one git worktree each, branch `cc/<bead>-1`), every spawn chosen from `pact
plan next --manifest`, every landing through `pact merge --verify`. pact was a
build of its master after 0.21.0 (`stalled`, `pact.run`, `TRACEPARENT`), reached
through a wrapper that sets its OTLP endpoint, because Claude Code strips `OTEL_*`
from tool shells. Claude Code tracing was on. Policies, set before the first
spawn: `concurrency-cap 2`, `dispatch-max 20m`, `merge-lag-max 30m`,
`retry-max 2`.

| Step | `plan next` said | Spawned | Landed (verify) |
|---|---|---|---|
| 1 | `nb-pv1`, `nb-pv2`; `nb-pv3` over cap; 2 slots | `nb-pv1`, `nb-pv2` | both, `cargo test --lib` 86 passed |
| 2 | `nb-pv4` (unblocks `nb-pv5`), then `nb-pv3`; 2 slots | `nb-pv4`, `nb-pv3` | both, 88 passed |
| 3 | `nb-pv5` | `nb-pv5` | `cargo test`, verified |

While the first two worked, `plan next` counted both in flight from their leases,
0 slots, `nb-pv3` beyond the cap. `stalled` was empty at every call.

| Measure | Value | Kind, source |
|---|---|---|
| Wall time, first spawn to last merge | 204 s | observed, ledger (recount) |
| Hold per worker | 18–22 s | observed, ledger |
| Realised concurrency | 2 workers, never above the cap | observed, holds |
| Merges | 3, all `verified`, 2.2–3.3 s of verify each | observed, `merged` rows |
| Worker unseen by `plan next` (first session event to first pact command) | 5–9 s | observed, SigNoz |
| Model time per worker | 19.5–27.0 s; tool time 2.1–6.3 s | observed, Claude Code `api_request` / `tool_result` |
| Cost | 0.22–0.30 USD per worker, 1.23 USD for 5 verified tasks | Claude Code's own `cost_usd`: an estimate it computes |
| Tokens per worker | 1,676–3,851 output; 337k–555k cache reads | observed, Claude Code |

recount reported the four policies as `observed` from `context-row`. It reported
tokens as unknown: the workers ran in scratch worktrees, so their transcripts sit
under another project directory and none was attributed to this repository. The
figures above come from the telemetry join instead: each worker's pact span
carries its `session.id`, which selects its Claude Code `api_request` events.

What it showed:

- **Workers were cheap; the orchestrator was the critical path.** Holds summed to
  about 100 s of a 204 s wave. Each wave boundary cost about 25 s of orchestration
  (read report, merge, ask `plan next`, relay a handoff, spawn) and each worker
  about 6 s of start-up before its first lease. Consistent with the hypothesis in
  pact's roadmap (Phase 4 preparation); one small run, so still L1–L2.
- **Handoffs did not happen unprompted.** The first prompt did not ask for them;
  the second asked "if your bead has dependents", and `w-pv4` did not check. The
  orchestrator relayed `nb-pv1`'s and `nb-pv4`'s findings itself. `nb-pv5`'s
  worker used the relayed figures in the README without re-reading the tests.
- **Verify let a warning through**: `nb-pv3` left an unneeded `mut`, fixed after
  the wave (`89f84a7`). The verify commands had no `-D warnings`.
- **No evidence for dispatch rows (pact D20)**: nothing was offered twice; the
  unseen window was 5–9 s against a minute between dispatches.
- **Not checked by any worker**: that the determinism test fails when a
  wall-clock dependency is injected, or the budget test when a run is slowed.
