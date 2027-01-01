# Game design

> You cannot control your fate. But you can learn how to play with it.

One page per pillar. When two pillars conflict, the earlier one wins. Numbers
here are intentions: the code's constants and the specs in `openspec/` are the
reference once a feature exists.

## Pillar 1. Movement

**Promise:** speed is something you build, keep and spend.

- Nothing that the player does well may cut their speed. Above top speed, the
  excess decays while the direction is held. Walls and hits stop you. Letting go is never faster
  than holding on.
- Techniques feed each other: dash into spring, spring into wall, wall into
  stomp. Each is useful alone and better in a chain.
- The same key does more with better timing; there are no combos to memorise.

| Technique | Who | Input | Gives |
|---|---|---|---|
| Dash exit | Lola | C | speed above the run, for a fraction of a second |
| Spring | both | land on it | height; horizontal speed untouched, a dash ends in it with its speed |
| Wall rebound | Lola | jump, in the air against a wall | the arrival speed, turned round |
| Bounce | Nico | jump, just before a heavy landing | a higher jump |
| Stomp | both | land on an enemy | height, score; speed untouched |
| Moving platform | both | jump off it | its speed added to yours |

A rebound works once off a left wall and once off a right one until the hero
lands, so nobody climbs out of a level: levels keep their shape.

**Fails if:** the best way to move is to hold right, or a level is easier to
skip than to play.

## Pillar 2. Two heroes

**Promise:** two ways to read the same room.

- **Nico, the Anchor.** Heavy. Slams down, breaks cracked blocks, presses heavy
  plates, throws Lola up, and later fixes fate.
- **Lola, the Spark.** Dash, rebound, more control in the air, and later sees
  fate from afar. Her cat hunts, fetches, then scouts.
- Party: one hero, both (switch at once; the other follows and can never block
  or die), or two players on one keyboard.
- The campaign asks for one hero only, whichever. Rooms that need both live
  outside it.

**Fails if:** the second hero is a burden to drag along.

## Pillar 3. Fate

**Promise:** you see the odds, then decide how much to leave to them.

A *zone* is a group of cells with a known list of outcomes and weights.

| State | Looks | Becomes |
|---|---|---|
| Unobserved | dotted outline, odds shown | observed, when a hero comes near or Lola looks |
| Observed | solid tiles | a new draw from the same table, if a reroll is paid |
| Anchored | solid, with Nico's mark | nothing else, ever |

A reroll shakes **every** observed zone that is not anchored, and is refused while a
hero stands on or in one of them. That is the whole
game: keep the good ones, as in a dice game, then roll the rest. It costs coins,
more each time, and the price is on screen.

**Dice** is a die who loves company. Cheerful, then a little too well informed.
Three bets: Safe, Risk, Double or Nothing. Dice states the odds, is bound by them
too, and never lies.

Rules that protect the player: a zone resolves before it can touch anyone; no
outcome appears on a hero; a route without chance always exists; what Dice and
the signs announce is what the generator uses, from the same table.

**Fails if:** a player dies and can say "nothing I could do".

## Pillar 4. Opponents that learn

**Promise:** they know your habits, not your keys.

- A profile of a few habits, each used by at least one opponent, over a recent
  window: old habits fade.
- Each opponent has a stable personality. Personality and profile weigh a choice
  among prepared strategies. Every weight has a floor and a ceiling.
- Every attack keeps its full warning. An opponent uses only what it saw.
- **Nemesis:** the one who keeps beating you comes back with a name, and says why.

**Fails if:** changing your habits changes nothing, or there is no way to tell
that it did.

## Modes

| Mode | What | Chance |
|---|---|---|
| Campaign | the three worlds, as today | off; a documented switch per level |
| Fate Run | a seeded path through authored rooms, with choices between doors | on |
| Daily | a Fate Run everyone shares that day | on |
| Labs | rooms to try one thing | depends on the room |

Rewards are looks, challenges, archives and dialogue. Nothing makes the hero
stronger for the next run.

## Art

Existing pixel art and its ASCII pipeline. New parts follow two rules: a shape
before a colour (a spring, a cracked block and a plate must be told apart in
grey), and one visual language for fate: **outline**, **solid**, **mark**.

## Audio

Sonomorph only. Existing cues are pitched and reused before a new score is
written. Fate adds tension while something is unresolved and releases it when
it is observed; momentum chains add rhythm; the nemesis has a motif. Sparse: a
sound that repeats more than once a second has to earn it.
