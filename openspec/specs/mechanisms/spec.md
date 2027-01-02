# mechanisms Specification

## Purpose

The parts of a level that answer a hero's weight: cracked blocks, plates and gates.

## Requirements

### Requirement: Cracked blocks
A cracked block SHALL be solid until a slam breaks it. Losing a life SHALL bring every
block back: a broken floor never leaves the level impossible to finish.

#### Scenario: After a lost life
- **WHEN** a block is broken and a life is then lost
- **THEN** the block is whole again

### Requirement: Plates and gates
Every gate of a level SHALL be open while Nico stands on any plate of it, and closed
otherwise. The gates SHALL open and close together, and SHALL NOT close while a hero or an
enemy is in any of them. A lost life SHALL close them.

#### Scenario: Open and closed
- **WHEN** Nico steps onto a plate, then off it
- **THEN** the gates open, then close

#### Scenario: Lola is too light
- **WHEN** Lola stands on a plate
- **THEN** the gates stay closed

#### Scenario: Somebody in the way
- **WHEN** the plate is released while a hero is in a gate
- **THEN** the gates close once they are out

### Requirement: A room for two
A lab room SHALL be finished with both heroes and by neither alone.

#### Scenario: Together
- **WHEN** a recorded run plays the room with both heroes
- **THEN** it reaches the goal

#### Scenario: Alone
- **WHEN** every place either hero can reach alone is listed, with gates shut for Lola and
  Nico's jump and slam for Nico
- **THEN** the goal is not in the list, and it is for the two together

### Requirement: The cost stays bounded
The cost of one step of the bot's search SHALL be recorded before and after this phase,
and the whole test suite SHALL run in under five minutes.

#### Scenario: Measured
- **WHEN** the phase ends
- **THEN** both numbers are in `docs/research/`
