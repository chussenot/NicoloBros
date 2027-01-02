# Decisions

How to decide, and when an entry is needed: [PROGRAM.md](PROGRAM.md), section 3.
Entries are added, never rewritten: to reverse one, add a new one that names it.

## Starting decisions

| ID | Decision | Status |
|---|---|---|
| GD-001 | Keep the authored campaign | accepted |
| GD-002 | Fate Run is a separate mode | accepted |
| GD-003 | Both heroes share the world | accepted; the contract is set in phase 2 |
| GD-004 | Asymmetric heroes | accepted; replaces "identical" in `docs/characters.md` |
| GD-005 | The cat stays a companion | accepted |
| GD-006 | Momentum is preserved | accepted; changes the documented dash exit |
| GD-007 | Fate is a core mechanic | accepted, subject to gate 3 |
| GD-008 | Important odds are visible and true | accepted |
| GD-009 | Observing and anchoring are player actions | accepted |
| GD-010 | Dice is a real character | accepted |
| GD-011 | Stable personalities, adaptive strategy | accepted, subject to gate 4 |
| GD-012 | Bosses adapt without cheating | accepted |
| GD-013 | Runs are made of authored rooms | accepted |
| GD-014 | Wave Function Collapse for local variation | deferred: start with authored variants per slot; adopt it only if measured repetition stays high with 12 rooms or more |
| GD-015 | Determinism is preserved | accepted |
| GD-016 | The nemesis reflects real history | accepted |
| GD-017 | Sonomorph only | accepted |
| GD-018 | The campaign never requires chance | accepted |
| GD-019 | Fate Debt | deferred: needs gate 3 and a simulated comparison with and without it |
| GD-020 | Stochastic L-systems | deferred: decoration only, in phase 7 if a world needs it |
| GD-021 | Online leaderboards | rejected: external service |

## Log

Each entry: id, date, question, options, choice, evidence, and the observation
that would reverse it.

### GD-022. OpenSpec holds requirements, Beads holds tasks (2027-01-01)

- **Question:** OpenSpec wants a `tasks.md` per change; `AGENTS.md` forbids task
  lists in markdown.
- **Options:** both; tasks in OpenSpec only; requirements in OpenSpec and tasks in
  Beads.
- **Choice:** the last one. One OpenSpec change per phase, holding the proposal and
  the scenarios, archived at the gate. No agent files are installed (`--tools none`).
- **Evidence:** two task lists for the same work drift apart.
- **Reversed if:** OpenSpec cannot validate or archive a change without tasks.

### GD-023. Nico launches Lola in phase 2 (2027-01-01)

- **Question:** phase 1 lists the launch, but `World` holds one hero until phase 2.
- **Options:** a mock partner in phase 1; two heroes early; move the launch.
- **Choice:** move it to the first beads of phase 2.
- **Evidence:** gate 1 does not mention the launch. A mock would be thrown away.
- **Reversed if:** phase 2 is cut.

### GD-024. Rebound for Lola, bounce for Nico (2027-01-01)

- **Question:** phase 1 asks for a wall rebound, and phase 2 gives the wall jump to
  Lola. Who rebounds?
- **Options:** both heroes now, Lola only later; Lola only from the start.
- **Choice:** Lola only. Nico's answer to it is the bounce. The rebound works once per
  side until landing, so nobody climbs a shaft; the bounce may chain, without growing.
- **Evidence:** taking a technique away in phase 2 would be a loss for the player,
  and GD-004 already makes the heroes asymmetric.
- **Reversed if:** players as Nico miss it in the lab.

### GD-025. Labs live outside `worlds/` (2027-01-01)

- **Question:** where do prototype rooms go?
- **Options:** a world in `worlds/`; a folder `labs/` started with `--lab NAME`.
- **Choice:** `labs/`, same text format, not on any map, not in the save.
- **Evidence:** `build.rs` turns every folder of `worlds/` into campaign.
- **Reversed if:** labs become content worth shipping on a map.

### GD-026. The dash keeps all its speed (2027-01-01)

- **Question:** what does a dash leave, and how does it fade? Replaces the exit at
  `RUN_SPEED` that `docs/characters.md` documented, and the test that held it.
- **Options:** a middle value, as Celeste does; the whole speed with a new decay; the
  whole speed with the decays the game already has.
- **Choice:** the last one. Above a run, holding the direction never costs more than
  letting go: `OVERSPEED_DECEL` on the ground, `AIR_DECEL` in the air, less on ice.
- **Evidence:** `docs/research/movement-lab.md`: a jump out of a dash flies 265 px
  instead of 223, and the excess is gone in 26 ticks on the ground. The bot still
  finishes every level with both heroes and the reach margins hold.
- **Reversed if:** players overshoot platforms after a dash, or skip whole rooms.

### GD-027. Gate 1 passes (2027-01-01)

- **Question:** does phase 1 meet its gate?
- **Evidence:** each line is a test that runs in CI.
  - The dash ends above `RUN_SPEED` and decays without a jump: `src/game/tests/labs.rs`,
    numbers in `docs/research/movement-lab.md`.
  - A dash into a spring into a wall rebound replays with the same hash at every tick:
    `src/game/tests/replay.rs`.
  - The bot finishes the lab and every campaign level with each hero alone.
  - The reach margins hold: `src/game/tests/reach.rs`.
- **Choice:** phase 2 starts. Nobody has played the lab: fun is not proven.
- **Reversed if:** a human player finds that chaining techniques does not pay.

### GD-028. The contract of two heroes (2027-01-01)

- **Question:** what does the world hold, and what may the second hero do (GD-003)?
- **Options:** a list of players; one played hero and one optional partner.
- **Choice:** a partner, swapped with the played hero on a switch. Hearts, lives and score
  belong to the party. The helper cannot be hurt, collect or finish, and reappears
  when stuck or left behind, unless told to wait. The cat belongs to Lola, played or
  not. Playing alone stays the default.
- **Evidence:** the camera, the sound, the effects and the bot all read one `player()`. A
  swap leaves them right without a change; a list would touch every one of them. The cat
  is the exception: it has to be told where Lola is.
- **Reversed if:** a third hero is wanted.

### GD-029. Lola steers better in the air; blocks come back (2027-01-01)

- **Question:** how far do the heroes differ in movement (GD-004), and does a broken
  block stay broken?
- **Options:** different speeds and jumps; only the air; nothing. Blocks gone for good;
  blocks back after a lost life.
- **Choice:** only acceleration in the air: 1400 and 2600 px/s² for Lola, against 1000 and
  1800. Blocks come back with every life. The test that held both heroes identical in the
  air now holds them identical on the ground and in height.
- **Evidence:** with equal speeds and heights, every jump the campaign asks for is one both
  can make: the reach margins, now checked for each hero, hold in all levels. A
  broken floor that stays broken can leave a respawn with no way on.
- **Reversed if:** players as Nico find the campaign unfair to him.

### GD-030. A switch is no way out of a fall (2027-01-02)

- **Question:** the helper cannot be hurt, so a player over a pit could switch and lose
  nothing. Is that a technique or a hole in the rules?
- **Options:** allow it; refuse a switch while the played hero is over a pit or spikes;
  charge a heart for a hero left to fall.
- **Choice:** refuse. With a helper standing safely, every pit would be optional.
- **Evidence:** a review reproduced it: no heart, no life, and the fallen hero back beside
  the other at once.
- **Reversed if:** a room needs a switch in mid-air over a pit; a plate or a launch does
  not, since the hero left behind stands.

### GD-031. The gates of a level move together (2027-01-02)

- **Question:** each gate waited to close until nobody was in it. In a gate three tiles
  wide, the outer columns shut beside a hero in the middle one: both heroes were locked in
  until the clock ran out.
- **Options:** join neighbouring columns into one gate; move all the gates of a level
  together.
- **Choice:** all together. Somebody in one gate holds every gate open.
- **Evidence:** reproduced by the review, now a test. One flag replaces a list.
- **Reversed if:** a room needs two gates that move apart. It then needs plates and gates
  that name each other too.

### GD-032. Two players: a fall costs a heart, and nobody is left behind (2027-01-02)

- **Question:** with two players, what does a fall cost, where does the fallen hero come
  back, and how far apart may they go?
- **Options:** a fall costs the life, as alone; a fall costs a heart and the hero comes back
  where the other stands, or last stood. No limit of distance; a split screen; the second
  player brought back from further than 16 tiles.
- **Choice:** a heart, and the place where the other last stood, so that nobody appears in
  mid-air over the same pit. 16 tiles, except while somebody holds a plate.
- **Evidence:** twice as many players fall twice as often, and the life is shared. 16 tiles
  leave each player about 5 tiles of view ahead in a 16:9 window.
- **Reversed if:** playing together is too easy, or the jump back is felt as a punishment.

### GD-033. Nothing is decided near a hero who could not step aside (2027-01-02)

- **Question:** when does a zone that had to wait, because somebody was in it, resolve?
- **Options:** as soon as it is empty; once every hero is some way off; when its cell is next
  out of sight.
- **Choice:** once every hero somebody plays is 4 tiles away from its cells. Zones stay 5 tiles
  from the start and the checkpoints, or they would wait for ever.
- **Evidence:** a review stomped the monster that held a zone, jumped, and landed on spikes that
  had appeared 2 px under the hero, 0.27 s after they did.
- **Reversed if:** players learn to hurry into zones to keep them from being decided.

### GD-034. What a shake costs (2027-01-02)

- **Question:** a zone can be drawn again. What keeps the player from doing it until it suits them?
- **Options:** a fixed price; a price that rises within the run; a heart; a limited number.
- **Choice:** coins, 2 then 4 then 6. Always on the screen, and nothing is paid when it is refused.
- **Evidence:** a fixed price makes the best outcome a matter of patience. A heart punishes the
  curious in the room that should teach them. Coins did nothing but count until now.
- **Reversed if:** players never shake, or hoard coins and shake at every zone.

### GD-035. The cat does not scout (2027-01-02)

- **Question:** the plan gives the cat a part in fate: scouting nearby.
- **Options:** the cat resolves zones around it; the cat shows a zone's outcome before it is drawn;
  nothing.
- **Choice:** nothing. The cat's reach is 7 tiles and Lola already sees 16.
- **Evidence:** the two distances, in `familiar.rs` and `fate.rs`. Phase 2 kept the same rule: a
  skill is added when a level needs it.
- **Reversed if:** a room hides a zone from Lola's sight, around a corner for example.

### GD-036. A shake looks half a second ahead (2027-01-02)

- **Question:** one player may shake while the other is on their way to a zone. When is that fair?
- **Options:** refuse within 4 tiles of a played hero, as for zones that had to wait; refuse where
  a played hero would be within half a second; allow it, since players talk.
- **Choice:** half a second along their way, a fall off a ledge included.
- **Evidence:** a review measured both faults of the 4 tiles: refused along the whole upper route
  of the lab, and the other player hurt 0.36 s after a shake, out of a dash or a bounce.
- **Reversed if:** players cannot tell why a shake is refused.

### GD-037. Bets are blocks, not a menu (2027-01-02)

- **Question:** how does one bet with Dice?
- **Options:** a dialogue with choices; a key beside Dice; blocks to jump into.
- **Choice:** three blocks. Stake, prize and odds are written on each, one bet each in a run. A bet
  is a jump straight up: whoever runs by and hits a block has not bet.
- **Evidence:** the game never stops for a menu, and every player knows what a block over their
  head is for. A review showed that most running jumps over the first pit of the lab hit the last
  block and staked every coin: hence the standing jump, and blocks away from any pit. Counted in
  coins, Safe returns 2.5 for 2, Risk 3.3 for 3 and Double what it takes: betting never costs in
  the long run, and the risk is the choice.
- **Reversed if:** players do not find out how to bet.

### GD-038. Opponents learn only from how their attacks are met (2027-01-02)

- **Question:** when is what a player does a habit worth knowing?
- **Options:** all the time an opponent is in sight; only while one attacks; only the last dodge.
- **Choice:** while an opponent in sight attacks, for both players as a mean. Opponents of a level
  share what they saw.
- **Evidence:** noted all the time, habits only moved against somebody who mashed keys. A review
  measured that a player who jumps once at each attack was seen as never in the air.
- **Reversed if:** players cannot tell what opponents reacted to.

### GD-039. Three habits, and no favourite side (2027-01-02)

- **Question:** the plan lists jump rate, dash use, side preference and aggression. Which are kept?
- **Options:** all four; those an opponent uses.
- **Choice:** in the air, dashing, and close, which stands for aggression. No side.
- **Evidence:** every opponent already faces the hero, and arenas are crossed in both directions: no
  move would use a favourite side, and the plan keeps only signals some opponent uses. Dashing is
  noted for the king, who uses it next (`nb-sdg.2`).
- **Reversed if:** an opponent gets a move that one side only can answer.

### GD-040. A crouch shows which hop comes, and a hop is judged on its way down (2027-01-02)

- **Question:** a review found that the long hop could not be dodged from 75 to 100 px once it was
  recognised in the air, and that somebody who jumps 0.3 s after each hop was seen as never jumping.
- **Options:** slow the long hop; show the hop in the crouch. Note whole hops; note them once the
  jelly comes down.
- **Choice:** show it, and note the way down only. Completes GD-038.
- **Evidence:** tests: a hero who stands still has an answer to any hop, from 30 to 220 px, 0.3 s
  after the crouch starts; a player who jumps up to 0.3 s late at each hop is seen in the air more
  than 60 % of the time, and meets more high hops than one who never jumps.
- **Reversed if:** players do not read the crouches.

### GD-041. Each plan learns from the mistake it punishes (2027-01-02)

- **Question:** which part of an attack tells the king what to do next?
- **Options:** the whole rush, for jumps and dashes alike; for each plan, the moment it plays on.
- **Choice:** jumps are noted during the rush: a feint fools who leaves the ground as it starts.
  Dashes are noted once, as he looks ready: a held attack fools who has dashed already.
- **Evidence:** a review measured that, noting the rush for both, a held attack came least (23 %) at the
  player it is meant for, who dashes as the wind-up starts. Now it comes 41 to 43 % of the time at
  who dashes before he moves, 9 to 11 % at who jumps, with 0 to 0.3 s of reaction. Feints: 41 to 53 %
  against 20 to 23 %.
- **Known limit:** in the middle of the arena he starts his rush 66 to 95 px away, so waiting for him
  to come close is nearly the same as jumping at once, and is read as such.
- **Reversed if:** players who time their jumps well complain of feints.

### GD-042. Which rooms a run is made of is drawn once, with signs at forks only (2027-01-02)

- **Question:** how much of a run is chosen by the player, and when?
- **Options:** a map to plan on; doors drawn as they are opened; a plan drawn first, forks with signs.
- **Choice:** the plan. A room has two exits only where they lead to different rooms, and a sign on
  each says the kind of room behind. Hearts are full in each room, lives carry over.
- **Evidence:** drawn first, a run can be checked before it is played: 3,000 are sound, the bot
  finishes 54. Full hearts make each room fair by itself, lives make the run matter.
- **Reversed if:** players take forks without reading them.

### GD-043. A run never touches the campaign, and keeps only an archive (2027-01-02)

- **Question:** what does a run leave behind?
- **Options:** coins and lives for the campaign; things to unlock; numbers.
- **Choice:** runs played and won, the best score, the furthest room. Given up counts as played. A run
  closed with the window is not kept. `--run` and `--daily` use the usual save for that alone.
- **Evidence:** the plan allows cosmetics, challenges, archives and dialogue, not power. An archive is
  the smallest of them, and the nemesis of phase 6 is the dialogue.
- **Reversed if:** players see no reason for a second run.

### GD-044. Still no Wave Function Collapse (2027-01-02)

- **Question:** GD-014 waits for a measure of repetition with 12 rooms or more. Is it high?
- **Options:** generate variants; write more rooms; leave it.
- **Choice:** leave it; write more rooms if players tire. Keeps GD-014 deferred.
- **Evidence:** with 20 rooms no run repeats one, and no fight has the opponents of the one before,
  but two runs share 65 % of their rooms. That comes from how few there are of each kind (one start,
  one exit, two bosses): variants inside a room would not change it.
- **Reversed if:** there are 40 rooms or more and runs still feel alike.

### GD-045. Five tempers, and no trickster (2027-01-02)

- **Question:** the plan names six profiles: hunter, trickster, guardian, collector, gambler, mimic.
- **Options:** all six; those a walker can show by turning round and changing pace.
- **Choice:** the five. A temper belongs to beetles and hedgehogs, for life, with a mark of its own.
- **Evidence:** a trickster has to fake an attack, and a walker has none: it only walks. The beetle
  king's feint is that role already.
- **Reversed if:** a walking monster gets an attack of its own.

### GD-046. Only the beetle king feints (2027-01-02)

- **Question:** do the queen and the king of spines get the king's three plans?
- **Options:** all three; charge and hold; a feint of their own, designed again.
- **Choice:** charge and hold.
- **Evidence:** the queen's feint left Nico under her with no answer out of about 150, 0.3 s after she
  stops. A bot shown only what a player sees beat the king of spines 3 times out of 12 with feints, 10
  without. Held back, each attack has an answer 0.3 s after it starts, from every place tried.
- **Reversed if:** players find the two predictable.

### GD-047. A nemesis is an expectation, and at most one monster (2027-01-02)

- **Question:** what makes the boss of a run remember you, without making it unfair?
- **Options:** more hits or speed; attacks of its own; habits it expects from the start, and a guard.
- **Choice:** the last, from what 20 falls recorded: in the air, dash spent early, killed twice by the
  same monster. Only in one's own runs: a shared seed is the same for everybody. `--new-game` keeps
  the falls, as it keeps the rest of the archive.
- **Evidence:** the bot won all of 9,000 fights, 300 for each boss, guard and hero. It lost five lives
  on the way, all as Nico against the king of spines with a beetle or a hedgehog beside him. The
  specification asked for no life lost: it asks for the win now, as the plan does.
- **Reversed if:** players find it unfair, or do not notice it.

### GD-048. Fate comes to the campaign as an option, off (2027-01-02)

- **Question:** do zones, Dice and opponents who learn join the campaign?
- **Options:** always; never; level by level, for whoever asks with `--fate`.
- **Choice:** the last, in 2-1, 2-2, 3-1, 3-2 and 3-3. No human has judged any of it, and the campaign
  never requires chance. Opponents with tempers stay out of 3-2: its hedgehogs knocked heroes into
  the pit where a jump lands. No spikes over the first jump of 3-1. In 2-2, Dice waits below the hall,
  where nothing walks.
- **Evidence:** the bot took each exit of the five levels 40 times with each hero and reached all of
  them. It lost lives only to the king of spines: 7 in 40 fights, as Nico. Without the option the
  levels are, tile for tile, those from before.
- **Accepted:** bets use the coins of the save, and entering the level again opens them again. Coins
  buy nothing but bets and shakes.
- **Reversed if:** players prefer a level with it: its `"option"` becomes `"on"`.

### GD-049. A chain has a climb of its own, and a rhythm keeps its distance (2027-01-02)

- **Question:** a review measured that most chains of three did not rise, and that two notes an eighth
  apart were sometimes three sixteenths apart. What gives?
- **Options:** promise less; give the chain its own place in the chord, and count a late note's
  sixteenth for those that follow it.
- **Choice:** the second. A note asked for just after a sixteenth belongs to it, and so does the count
  of the notes that come with it: the test that held the older count was changed with it.
- **Evidence:** `a_chain_of_moves_climbs_in_rhythm`, `notes_asked_for_together_stay_as_far_apart`.
  The chord may still change under a chain: the promise is steps of the chord, not pitch.
- **Reversed if:** a chain in play sounds like an exercise.

### GD-050. The levels of world 1 stay as they are (2027-01-02)

- **Question:** the plan has world 1 introduce movement and cooperation. Do its levels get springs, platforms,
  plates or cracked blocks?
- **Options:** rebuild parts of them; add optional corners; leave them.
- **Choice:** leave them. What the heroes do, dash, rebound, bounce, slam and launch, works there already,
  and no campaign level may need two heroes. Nobody has yet said that the new parts are fun.
- **Evidence:** none for a change: it is a matter of taste, for who plays it.
- **Reversed if:** the labs are liked. `docs/worlds.md` has each part, and the tests check any level with them.

### GD-051. The simulation has a sine of its own (2027-01-02)

- **Question:** a session is played on one machine and read on another. The simulation used the sine of
  the system's maths library. Is that the same game?
- **Options:** read a session only where it was played; replace the function; round its result.
- **Choice:** replace it, with the `libm` crate, already in the tree. Clippy refuses the others under
  `src/game/`.
- **Evidence:** 448 of 36,000 angles of the bat queen's wave differ in their last bit between the two on
  Linux alone. `the_sine_is_the_same_on_every_machine`. Nobody can see or feel it: the wave moves by
  less than a millionth of a pixel.
- **Reversed if:** never for a reason of play.
