---
title: Run 2026-12-10-dash — Lola and the dash, as a pact field test
---

# Run `2026-12-10-dash`: a second character with a dash

One gameplay increment (Lola, a recolour of Nico who can dash) built by a small
pact-coordinated fleet, and read back with recount and telemetry. Observed facts
are marked with their source; anything else is called a hypothesis.

## What was used

| | |
|---|---|
| Repository | `main` from `89218f2` (plan committed) to `b082a84` (last merge) |
| pact | 0.22.0 (`57e0127`), release build, `otel` on, through a wrapper that sets its OTLP endpoint |
| recount | 0.6.0 |
| Workers | Claude Code 2.1.341, headless `claude -p`, `claude-sonnet-5-5`, one git worktree each, `PACT_RUN=2026-12-10-dash`, `PACT_ATTEMPT=1` |
| Orchestrator | `orch` (the Producer): plans, merges with `pact merge --verify`, closes beads; workers never run `bd` |
| Policies (context rows, before the first spawn) | `concurrency-cap 2`, `dispatch-max 20m`, `merge-lag-max 30m`, `retry-max 2` |
| Telemetry | pact traces and metrics, Claude Code metrics, logs and traces, to a local SigNoz |

## The plan

| Bead | Role | Agent | Depends on | Files (manifest `docs/dash/plan.jsonl`) |
|---|---|---|---|---|
| `nb-6li` | Game Designer: spec and a compiling contract | `w-design` | — | `docs/characters.md`, `src/game/character.rs`, contract stubs |
| `nb-5d8` | Gameplay Engineer: selection, dash, input, `--character`, autopilot | `w-gameplay` | `nb-6li` | `src/game/*`, `src/render/{input,cli,app}.rs` |
| `nb-eg2` | VFX / Audio Engineer: Lola's palette, dash particles, dash cue | `w-vfx` | `nb-6li` | `src/render/{art,sprites,entities,particles,screens}.rs`, `src/audio/*`, `audio/sfx/dash.abc` |
| `nb-lg3` | QA Engineer: black-box tests, capture, README | `w-qa` | `nb-5d8`, `nb-eg2` | `src/game/tests/characters.rs`, `docs/img/dash.png`, `README.md` |

A diamond: the contract bead exists so the two middle beads compile against it
without touching each other's files; `pact plan lint` found no overlap in a wave.

## `plan next` against what happened

| Call | `plan next` offered | Expected | Done |
|---|---|---|---|
| before any work | `nb-6li` (chain 2); three blocked | same | spawned `nb-6li` |
| after `nb-6li` landed | `nb-5d8`, `nb-eg2`, both within the cap of 2 | same | spawned both |
| after `nb-eg2` landed | nothing: `nb-lg3` waits on `nb-5d8` (in flight); 1 slot idle | same | waited |
| after `nb-5d8` landed | `nb-lg3` | same | spawned it |
| after `nb-lg3` landed | nothing; `stalled` empty | — | — |

Every recommendation matched the expected ordering. The order between `nb-5d8` and
`nb-eg2` came from the bead id (equal chain, equal age): an uninformative tie.

## Timeline (observed)

Worker sessions from Claude Code telemetry, merges from `merged` rows, UTC:

```
22:03:29 ─ w-design ─ 22:05:05   merge nb-6li 22:05:26 (verified, 4.0 s)
22:05:32 ─ w-gameplay ──────────────── 22:08:20   merge nb-5d8 22:08:35 (4.0 s)
22:05:33 ─ w-vfx ──────────── 22:07:32            merge nb-eg2 22:07:47 (4.5 s)
                                    22:08:40 ─ w-qa ─────── 22:10:58   merge nb-lg3 22:11:18 (3.3 s)
```

| Measure | Value | Kind, source |
|---|---|---|
| First spawn to last merge | 469 s | observed: telemetry, `merged` row |
| Worker session time on the critical path (design, gameplay, QA) | 402 s, 86% | observed, telemetry |
| Orchestration on the critical path (session end → merge → next session start) | 27 + 20 + 20 = 67 s | observed |
| Work overlapped by the parallel wave | `w-vfx`'s 119 s session, inside `w-gameplay`'s | observed |
| Realised concurrency | 2 workers at most, during wave 2 only | observed, holds |
| Start to first pact command (unseen by `plan next`) | 4.6–5.8 s | observed, telemetry |
| Merges | 4, all `verified` with `cargo test` and a warning check | observed, `merged` rows |
| Tests | 88 → 110 lib tests, 84 others; no warnings | observed |
| Model time per worker | 80.9–148.7 s | observed, Claude Code `api_request` |
| Tool time per worker | 8.9–23.1 s; 2 failed Bash calls (QA) | observed, Claude Code `tool_result` |
| Output tokens | 9,656–21,406 per worker; recount: 60,558 over 5 transcripts | observed / derived |
| Cost | 0.48–0.77 USD per worker, 2.50 USD for 4 verified beads | Claude Code's `cost_usd`, an estimate it computes |
| Bead closure | 4/4, from `bd` | recount, `bead-closed` |
| Handoffs | 3 of 3 beads with dependents left one | observed, message store |

## Where the time went, and what limited parallelism

- **The dependency graph, not the cap, set the concurrency.** The diamond allows two
  beads at once in one wave out of three; the cap of 2 never bound. While
  `nb-lg3` waited on `nb-5d8`, one slot stood idle and `plan next` said why.
- **Agent work dominated, unlike the toy wave before it.** On run
  `2026-12-10-pvwave` (five 20-second beads) orchestration was about half the wall
  time. Here 86% of the critical path is worker sessions, and within them model
  time dominates tool time roughly 10 to 1. Hypothesis, not measured: the
  orchestrator's share falls as tasks grow, so the bottleneck found on the toy wave
  was a property of task size.
- **The parallel wave saved about two minutes**: `w-vfx`'s whole session ran inside
  `w-gameplay`'s. It was possible only because the contract bead landed the
  shared types first.

## Friction (observed unless marked)

1. **The contract reached past its manifest.** Adding enum variants and an `Input`
   field broke exhaustive matches in six files the plan gave other beads.
   `w-design` leased them, made one-line fixes and messaged the orchestrator.
   Nothing in pact can see this before it happens; after it, the lease rows show
   holds outside the manifest.
2. **The orchestrator answered late.** `w-design`'s question waited unread until
   after it exited (recount: `mail-after-exit`, CONFIRMED). The worker did the
   right thing alone. A watch on the inbox was started for the rest of the run;
   no further question came.
3. **The capture is reproducible in frame, not in framing.** `--frames 50
   --screenshot` picks the moment, but the window manager picked the size: the
   capture is 945×1022 against the 1280×720 of the other screenshots, and at that
   width the HUD's time label overlaps the lives counter.
4. **Gaps no bead owned.** The HUD's lives icon still shows Nico's head when
   playing Lola. Nobody measured Lola's level-1 tick count against the 7500-tick
   budget (the test only bounds it at 300 s). Untested: a hurt mid-dash, the
   cooldown reset on respawn, title taps shorter than one step.
5. **Shared `CARGO_TARGET_DIR` across worktrees served a stale test binary** once,
   until sources were touched (reported by `w-qa`; not reproduced).
6. **Handoffs were left 3 of 3**, where the previous run left 0 of 3. The prompt
   changed between the runs (here it named the dependents and required the
   command), so this says the instruction works, not that agents changed.

## Improvements this run argues for

| Tool | Change | Evidence |
|---|---|---|
| pact | `lease release` tells the worker its bead has dependents and no handoff (`pact-804`) | 0/3 unprompted vs 3/3 instructed |
| pact | `pact msg inbox --wait <dur>`: an orchestrator blocks on its inbox instead of polling | friction 2 |
| pact / recount | Report holds outside the manifest (paths leased under a bead that its plan entry does not list) | friction 1 |
| pact | `plan next` says when two candidates tie and the order is by id | wave 2 |
| recount | Split runs at a new `run` context value, not only at silence: this run's first minutes absorbed the previous run's last merge | the reconstructed start, 21:51:42 |
| fleet pattern | Contract-first bead before a parallel wave; manifest lists every file that matches on the enums it extends | the diamond, friction 1 |

What this run does not show: anything about the best fleet size. One run, four
beads, one dependency shape; no comparison was made.
