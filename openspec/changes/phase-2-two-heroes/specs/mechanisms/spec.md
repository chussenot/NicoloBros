# Spec Delta

## Purpose

Parts of a level that change during play.

## ADDED Requirements

### Requirement: Cracked blocks
A cracked block SHALL be solid until a slam breaks it, and SHALL stay broken until the
level is entered again.

#### Scenario: After a lost life
- **WHEN** a block is broken and a life is then lost
- **THEN** the block is still broken

### Requirement: Plates and gates
Every gate of a level SHALL be open while Nico stands on any plate of it, and closed
otherwise. A gate SHALL NOT close on a hero: it stays open until both are out of it.

#### Scenario: Open and closed
- **WHEN** Nico steps onto a plate, then off it
- **THEN** the gates open, then close

#### Scenario: Lola is too light
- **WHEN** Lola stands on a plate
- **THEN** the gates stay closed

#### Scenario: Somebody in the way
- **WHEN** the plate is released while a hero is in a gate
- **THEN** the gate closes once they are out

### Requirement: A room for two
A lab room SHALL be finished with both heroes and by neither alone.

#### Scenario: Together
- **WHEN** a recorded run plays the room with both heroes
- **THEN** it reaches the goal

#### Scenario: Alone
- **WHEN** the bot plays the room with either hero alone
- **THEN** it does not reach the goal

### Requirement: The cost stays bounded
The cost of one step of the bot's search SHALL be recorded before and after this phase,
and the whole test suite SHALL run in under five minutes.

#### Scenario: Measured
- **WHEN** the phase ends
- **THEN** both numbers are in `docs/research/`
