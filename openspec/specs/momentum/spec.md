# momentum Specification

## Purpose

Speed above the top speed belongs to the player: techniques give it, time takes it
back, and rules never cut it at once.

## Requirements

### Requirement: The dash keeps its speed
A dash that runs its full length SHALL leave the hero at the dash's speed, and the
excess SHALL decay while the direction is held.

#### Scenario: Exit above the run
- **WHEN** a dash ends with the direction and run held
- **THEN** the speed is above `RUN_SPEED` and decreases every tick until it equals it

#### Scenario: Jump out of a dash
- **WHEN** the hero jumps within the jump buffer of a dash's end
- **THEN** the jump covers more distance than the same jump at a run

#### Scenario: Letting go on the ground
- **WHEN** a dash ends with no direction held, on the ground
- **THEN** the hero brakes as from any speed

#### Scenario: Letting go never pays
- **WHEN** the hero is above the top speed, on the ground or in the air
- **THEN** holding the direction and run loses no more speed per tick than letting go

### Requirement: Bounces keep horizontal speed
Stomps and springs SHALL leave the horizontal speed unchanged.

#### Scenario: Stomp at dash speed
- **WHEN** the hero stomps an enemy while faster than `RUN_SPEED`
- **THEN** the horizontal speed on the next tick differs by no more than one tick of decay

### Requirement: The campaign stays open to each hero
Every campaign level SHALL be finished by the bot with each hero, and SHALL keep the
walking-speed margins of the reachability check.

#### Scenario: All levels
- **WHEN** the test suite runs
- **THEN** each level is finished by Nico alone and by Lola alone
