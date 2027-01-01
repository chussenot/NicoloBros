# Spec Delta

## Purpose

Who is in the world, who is played, and what the other hero does meanwhile.

## ADDED Requirements

### Requirement: One or both heroes
A run SHALL be played by one hero alone, by both with one player, or by both with two
players. Alone SHALL play exactly as if the other modes did not exist.

#### Scenario: Alone
- **WHEN** a run is played by one hero alone and switch, wait or the second player's keys are pressed
- **THEN** the run is the same as without those presses

### Requirement: Switching
With both heroes and one player, a press of switch SHALL hand control to the other hero
on the same tick, leaving the position and speed of both unchanged. Hearts, lives, score
and time SHALL belong to the party. A switch SHALL be refused while the played hero is
stunned or dead.

#### Scenario: In the air
- **WHEN** switch is pressed while the other hero is in the air
- **THEN** the player controls that hero at once, with the speed they had

### Requirement: The helper never blocks progress
The hero who is not played SHALL follow the played one, SHALL NOT be hurt, collect, take
a checkpoint or an exit, or push anybody, and SHALL reappear beside the played hero, once
that hero stands, after falling out of the level, falling too far behind, or getting
nowhere for `HELPER_PATIENCE` ticks.

#### Scenario: A pit
- **WHEN** the helper falls into a pit
- **THEN** no life is lost and the helper is back once the played hero stands

#### Scenario: Left behind
- **WHEN** the played hero crosses what the helper cannot
- **THEN** the helper is back beside them within `HELPER_PATIENCE` ticks of their landing

#### Scenario: The campaign with both
- **WHEN** the bot plays a campaign level with both heroes, never switching
- **THEN** it finishes as it does alone

### Requirement: Waiting
A press of wait SHALL make the helper stay where they are until the next press of wait,
and the hero left by a switch SHALL stay if wait was on. A waiting helper SHALL NOT
reappear elsewhere unless they fall out of the level.

#### Scenario: Hold a plate
- **WHEN** Nico stands on a plate, wait is pressed, then switch
- **THEN** he stays on the plate while Lola is played, however far she goes

### Requirement: Two players
With two players each SHALL control one hero with their own keys. Either SHALL stomp,
collect, take checkpoints and exits, and be hurt, on the party's hearts. A second hero who
falls out of the level or is left too far behind SHALL reappear beside the first: a fall
costs a heart, distance costs nothing.

#### Scenario: The last heart
- **WHEN** either hero loses the party's last heart
- **THEN** one life is lost and both come back at the checkpoint

#### Scenario: Both act at once
- **WHEN** both players press keys on the same tick
- **THEN** each hero does what their own player pressed

### Requirement: Nico launches Lola
A slam that lands within `LAUNCH_REACH` of Lola standing at about the same height SHALL throw
her up at `LAUNCH_SPEED`, keeping her horizontal speed, whoever plays whom.

#### Scenario: Launch and switch
- **WHEN** Nico slams beside a waiting Lola and switch is pressed
- **THEN** Lola is played, in the air, rising higher than she can jump

### Requirement: Runs with two heroes replay
A recording SHALL hold the party and both players' keys, and the hash SHALL cover both
heroes and what the helper remembers.

#### Scenario: Replay
- **WHEN** a run with both heroes, switches and a wait is replayed
- **THEN** every hash is the same
