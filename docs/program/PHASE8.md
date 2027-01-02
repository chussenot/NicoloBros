# NicoloBros, phase 8: make it worth replaying

Save this file as `docs/program/PHASE8.md`, through your usual pull request, and do not
change it afterwards. Then wait for my `/goal`.

Phases 1 to 7 built the systems. 619 tests pass, every gate passed, and **nobody has played
the game**. Phase 8 finds out what it is like to play, then improves that and nothing else.

Sections 2, 3, 4 and 6 of [PROGRAM.md](PROGRAM.md) still apply: constraints, how to decide
without the owner, one bead per pull request, honesty. Section 5 is finished history.

## 1. The rule of this phase

**No change to how the game feels without a recorded human session behind it.**

| Source | What it can prove | What you may do with it |
|---|---|---|
| Test, measurement, crash, softlock | the game is broken or breaks its own rules | fix it at any time |
| Recording of a human session | what a player did | open a finding |
| A player's words | what that player felt | open a finding, quoted exactly |
| A bot, or a bot with human limits | a thing is possible, or impossible | support a finding, never create one about fun |
| Your own opinion, or a picture you looked at | nothing | write a question for a session |

Never write, simulate or paraphrase player feedback. If no session exists, say so.

The owner plays and is also the game's director. What he *wants* is a decision; what he
*experiences* is one player's evidence. Keep the two apart. Do not present one or two
players as "players".

## 2. Facts (measured at `0b97868`, 2027-01-02)

Trust the code over this list if they differ.

- Modes: campaign, `--both`, `--two-players`, `--run`, `--daily`, `--fate`. Labs: `momentum`,
  `duo`, `fate`, `king`. There is no `--lab movement`.
- **A run with a given `--seed` never has a nemesis.** It appears only in the player's own runs
  (R on the title screen), after three recorded falls.
- `src/game/replay.rs` already records and replays inputs exactly, **but only tests use it**. What a
  person plays is lost. `--record` saves pictures and sound, not inputs.
- The game is stepped for the player at one place, `App` in `src/render/app.rs`. Runs are also
  started there, outside `Game::step` (`start_run`, `start_own_run`).
- 21 rooms: 5 encounters, 4 traversals, 3 rewards, 3 bosses, 2 rests, 2 fate, 1 start, 1 exit.
  No room repeats within a run; two runs share about 65 % of their rooms.
- Dice has 7 lines, all about the score of the bets. It never reacts to being ignored, to an
  anchor, to a shake, or to meeting the player again.
- Sound was measured, never heard. The frame rate on a real GPU was never measured.
- `PLAYTEST.md` holds about 20 open questions, in no order of importance.

## 3. Stage 1: make a session worth recording

Goal: the owner plays for fifteen minutes, types a few words, and you can see everything.

**1a. Recorder.** `--playtest NAME` records a whole session to one file: build commit, options,
starting save and archive, every seed, every simulation input, everything that starts a level
or run outside `Game::step`, and real-time frame durations. Write it as it goes, so a crash or a
closed window loses nothing. Replaying it on the same commit gives the same hashes.

**1b. Markers.** Two free keys, *good* and *bad*, stamp the current tick. No menu, no pause; a small
sign confirms. When the window closes, the terminal asks the questions of that session
(at most four) and accepts an empty answer.

**1c. Reader.** One command turns a session file into a readable report: time per level or room,
each lost heart and life with its cause and place, retries of the same spot, techniques used and never
used, switches and waits, zones seen, anchored, shaken, bets taken or passed, opponents' plans and
whether they hit, forks taken, markers, slow frames. It can also export a clip of any moment
with the existing `--record` path, so that you look at what the player saw.

A recording replays only on its own commit. Store the report beside it, since later commits will
change the simulation.

**1d. Launcher.** `scripts/playtest.sh N` builds, explains in two lines, runs session N of section 4
with a save of its own, and puts the files in `docs/phase-8/sessions/`.
`scripts/playtest.sh --send` commits them on a branch and opens a pull request.

**1e. Broken things only.** While that is built, look for defects that need no player: softlocks, text
that does not fit or leaves too early to be read, signs hidden by the scene, clipped or inaudible
sounds, levels that cannot be left. Use clips, measurements and bots with human limits
(200 to 300 ms of reaction, seeing only the screen). Fix what is proven. Turn everything else
into a question for a session.

**Gate 8.1:** a scripted run through each session replays to the same hashes and its report names
every loss of life; a killed process leaves a readable file; recording does not change the simulation;
the launcher works from a clean clone. Then rewrite `PLAYTEST.md` as the five sessions, print how to
start the first one, and **stop**. Nothing else in this phase can be done without a player.

## 4. The sessions

Fifteen minutes at most each. Ask few questions: the recording answers the rest. Each session
exists because it settles decisions.

| # | Play | Questions | Settles |
|---|---|---|---|
| 1. Movement | `--lab momentum` as Lola, then Nico; then `--level 1-2` | When did you lose control? Which move would you miss most? | GD-024, 026, 029, 050 |
| 2. Two heroes | `--both --lab duo`, then `--both --level 1-2` | When did you switch because you wanted to? When was the other one in the way? | GD-028, 030 |
| 3. Chance | `--lab fate`, then level 2-1 with and without `--fate` | What did you decide, and on what? Which version would you play again? | GD-034, 036, 037, 048 |
| 4. Opponents | `--lab king`, then `--level 1-3` | Did he learn, or was he random? Which hit was unfair? | GD-038 to 041, 046 |
| 5. Runs | R on the title screen, three runs, kept in one save so that a nemesis can come | What do you remember? Did you want a fourth run? | GD-042 to 045, 047 |

Every session ends with one question on sound: what did you hear that helped, or annoyed?

Two optional sessions are worth more than any of these:

- **First contact:** someone who has never seen the game plays 1-1 to 1-3. Nobody explains anything.
- **Two players:** `--two-players --level 1-2`, then `--two-players --run` if they want more.

## 5. Stage 2: from sessions to findings

Keep one file, `docs/phase-8/FINDINGS.md`. An entry has: id, session and tick, **observation** (what
happened), **reading** (why, marked as a guess), severity, the smallest change that could fix it, and
**what the next session should show if the reading is right**.

- **Critical:** blocks progress, breaks controls, kills unfairly. Fix, even from one session.
- **High:** spoils understanding, pleasure or the wish to replay. Fix if the recording shows it, or if two
  sessions report it.
- **Medium, low:** keep. Fix only when it costs little and shares code with a higher one.

A remark without a trace in the recording is kept and quoted, but makes no bead by itself. Also write
down what worked, so that nobody fixes it.

For each decision a session settles, add an entry to `DECISIONS.md`: confirmed, reversed, or still open
and why. Continue the numbering at GD-051.

## 6. Stage 3: improve, in rounds

1. Take the **three most severe findings**. OpenSpec change first, then beads.
2. Prefer, in this order: remove, retune, make clearer, rearrange, add.
3. Ship them. Each pull request names its finding.
4. Ask for the same session again, and **stop**. Compare with what the finding predicted.
5. Better: keep it. No difference, or worse: revert it, and record what was learned.

Three findings a round, because with more, nobody can tell which change did what.

**Areas that open only when a session points at them**

- **Rooms.** If runs feel alike: write rooms for the kinds that are scarce (rest, fate, reward, boss) before
  the others. Each one gets a sentence saying what the player does there and nowhere else; no sentence,
  no room. It must pass the checks of `tests/run.rs`. Report for each kind how often a room returns
  within five runs. No single diversity score. Wave Function Collapse stays out (GD-044).
- **Dice.** If ignored, or called a nag or a menu: short lines that answer what the player just did, and that
  remember the last meeting. One line at a time, never in the way, never false. No dialogue system.
- **Nemesis.** If unnoticed: make it noticed earlier and clearer, not harder. If unfair: fewer traits.
- **Heroes.** If switching is a chore: change rooms or the helper before adding an ability.
- **Opponents.** If their learning goes unnoticed: clearer signs before stronger weights.
- **Sound.** If tiring or confusing: remove or lower before adding. Sonomorph only.
- **Chance in the campaign.** On for a level only if the owner prefers that level with it (GD-048).

**Out of scope:** new mechanics, new enemy species, new modes, Fate Debt, online features, and everything
PROGRAM.md already excludes.

## 7. The end

Phase 8 is over when, in the latest sessions, nothing critical or high is open, **and** the owner says he wants
another run. The second cannot be measured or assumed.

Then write `docs/phase-8/REPORT.md`, two pages at most: what was played and by how many people, what was
found, what changed and whether it helped, what was reverted, what nobody has tried yet. Leave the
report of phases 1 to 7 as it is.

Files for this phase: this one, `FINDINGS.md`, `sessions/`, `REPORT.md`. Do not create others; a baseline
belongs in `STATUS.md`.

---

## For the owner: the two commands

**Now:**

````text
/goal Execute stage 1 of docs/program/PHASE8.md through the loop of docs/program/PROGRAM.md, one bead per pull request. Read both files first, and again after every context compaction. Decide everything yourself and never ask me anything. Done when gate 8.1 is proven by tests you have run and printed, PLAYTEST.md holds the sessions, no pull request of yours is open, and you have printed the command that starts session 1. Do not change how the game feels, do not invent player feedback, and do not start stage 2. Stop early if three pull requests in a row stay red for a cause you cannot fix.
````

**After each batch of sessions is sent and merged:**

````text
/goal Execute stages 2 and 3 of docs/program/PHASE8.md for the sessions in docs/phase-8/sessions/ that FINDINGS.md does not cover yet. Read PHASE8.md and PROGRAM.md first, and again after every context compaction. Decide everything yourself and never ask me anything. Done when every new session is read into FINDINGS.md, the decisions it settles are logged, at most three findings are fixed and merged, no pull request of yours is open, and you have printed which session I should play next and what it should show. Use only evidence from the recordings and the answers. If there is no new session, say so and stop.
````
