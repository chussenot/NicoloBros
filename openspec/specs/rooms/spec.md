# rooms Specification

## Purpose
What a room of a fate run is: a level under what it is for, with slots to fill.

## Requirements

### Requirement: A room says what it is for
A room SHALL be a level under lines that give its name, kind, difficulty from 1 to 3 and themes,
and the hero it needs, if any. Anything missing, unknown or said twice, and a map that is no
level, SHALL be refused with the room's name.

#### Scenario: An unknown kind
- **WHEN** a room's kind is not one of the eight
- **THEN** it is refused, and the error names the room, the field and the value

### Requirement: Slots are filled when the run is drawn
`e`, `t` and `r` in a room SHALL become an opponent, a trap and a reward, or nothing. However they are
filled, the room SHALL be a valid level.

#### Scenario: Every way to fill it
- **WHEN** a room is filled with every pack, with and without traps
- **THEN** it validates each time

### Requirement: There are enough rooms
There SHALL be at least 12 rooms, and for each party at least one room of every kind, and one
with two exits wherever a run can fork.

#### Scenario: Each party
- **WHEN** rooms are sought for Nico alone, Lola alone and both
- **THEN** every kind has one that suits them
