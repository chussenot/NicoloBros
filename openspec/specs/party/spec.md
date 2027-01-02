# party Specification

## Purpose

Who is in the world, who is played, and what the other hero does meanwhile.

## Requirements

### Requirement: One or both heroes
A run SHALL be played by one hero alone, by both with one player, or by both with two
players. Alone SHALL play exactly as if the other modes did not exist.

#### Scenario: Alone
- **WHEN** a run is played by one hero alone and switch, wait or the second player's keys are pressed
- **THEN** the run is the same as without those presses

### Requirement: Switching
With both heroes and one player, a press of switch SHALL hand control to the other hero
on the same tick, leaving the position and speed of both unchanged. Hearts, lives, score
and time SHALL belong to the party. A hero taken over in the middle of a jump SHALL go on
with it as if jump were held, until the player presses jump.

#### Scenario: In the air
- **WHEN** switch is pressed while the other hero is in the air
- **THEN** the player controls that hero at once, with the speed they had

### Requirement: A switch costs nothing and saves from nothing
A switch SHALL be refused while the played hero is stunned or dead, while something
harmful is upon the helper, and while either hero is in the air with a pit or spikes
below.

#### Scenario: Into danger
- **WHEN** switch is pressed while the helper stands in spikes or falls into a pit
- **THEN** nothing changes

#### Scenario: Out of a fall
- **WHEN** switch is pressed while the played hero falls into a pit and the helper stands safely
- **THEN** nothing changes

### Requirement: The helper never blocks progress
The hero who is not played SHALL follow the played one, SHALL NOT be hurt, collect, take
a checkpoint or an exit, or push anybody. Once the played hero stands, the helper SHALL
reappear exactly where they stand, after falling out of the level, or after spending
`HELPER_PATIENCE` ticks in a row neither standing near the played hero nor walking up to
them.

#### Scenario: A pit
- **WHEN** the helper falls into a pit
- **THEN** no life is lost and the helper is back once the played hero stands

#### Scenario: Left behind
- **WHEN** the played hero crosses what the helper cannot
- **THEN** the helper is back beside them within `HELPER_PATIENCE` ticks of their landing

#### Scenario: Resting
- **WHEN** the played hero does not move and the helper is beside them
- **THEN** the helper rests too and never reappears

#### Scenario: The campaign with both
- **WHEN** the bot plays a campaign level with both heroes, never switching
- **THEN** it finishes as it does alone

### Requirement: Waiting
A press of wait SHALL make the helper stay where they are until the next press of wait,
and the hero left by a switch SHALL stay if wait was on. A waiting helper SHALL NOT
reappear elsewhere unless they fall out of the level or the party loses a life, which
brings both back to the checkpoint and ends the wait.

#### Scenario: Hold a plate
- **WHEN** Nico stands on a plate, wait is pressed, then switch
- **THEN** he stays on the plate while Lola is played, however far she goes

### Requirement: The cat is Lola's
The cat SHALL follow Lola, played or not, and obey whoever plays her.

#### Scenario: After a switch
- **WHEN** the player switches from Lola to Nico
- **THEN** the cat stays with Lola, and the cat's key does nothing until she is played

### Requirement: Opponents choose the nearest hero
Enemies and bosses SHALL act on the nearest hero who can be hurt, the first player's on a
tie, and a boss SHALL be woken by such a hero only.

#### Scenario: A helper in the arena
- **WHEN** only the helper is near a sleeping boss
- **THEN** it sleeps on

### Requirement: Two players
With two players each SHALL control one hero with their own keys. Either SHALL stomp,
collect, take checkpoints and exits, and be hurt, on the party's hearts. A fall out of the level
SHALL cost a heart, whoever falls, and bring them back where the other one last stood, or
to the checkpoint if that floor is gone.

#### Scenario: One touch
- **WHEN** a monster touches both heroes on the same tick
- **THEN** it costs one heart, and neither can be hurt for a while

#### Scenario: The last heart
- **WHEN** either hero loses the party's last heart
- **THEN** one life is lost and both come back at the checkpoint

#### Scenario: Both act at once
- **WHEN** both players press keys on the same tick
- **THEN** each hero does what their own player pressed

### Requirement: Two players stay together
When the two stand further apart than `TETHER_X` or `TETHER_Y`, less than a screen, the second
player's hero SHALL reappear where the first one's stands, at no cost, unless one of them
stands on a plate. In the air, nobody is brought back.

#### Scenario: Falling far away
- **WHEN** the second player's hero falls into a pit far from the first one
- **THEN** it costs a heart, as it would beside them

#### Scenario: A plate holds the distance rule
- **WHEN** one hero stands on a plate and the other goes far through its gate
- **THEN** both stay where they are

### Requirement: Nico launches Lola
A slam that lands within `LAUNCH_REACH` of Lola, with no wall between them, while she is at
about the same height or has just jumped from there, SHALL throw
her up at the speed of a spring, keeping her horizontal speed, whoever plays whom.

#### Scenario: Launch and switch
- **WHEN** Nico slams beside a waiting Lola and switch is pressed
- **THEN** Lola is played, in the air, rising higher than she can jump

### Requirement: Runs with two heroes replay
A recording SHALL hold the party and both players' keys, and the hash SHALL cover both
heroes and what the helper remembers.

#### Scenario: Replay
- **WHEN** a run with both heroes, switches and a wait is replayed
- **THEN** every hash is the same
