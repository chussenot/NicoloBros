# fate-language Specification

## Purpose
How chance, chains of moves and the nemesis are seen and heard, so that nobody has to guess.

## Requirements

### Requirement: Undecided, decided and fixed look different
A zone SHALL be an outline while undecided, solid once decided, and bear a mark that stays when
anchored. None of the three SHALL be told by colour alone, and its odds SHALL never be hidden
by the bar at the top of the screen.

#### Scenario: A zone high in a level
- **WHEN** the odds of a zone would be under the bar
- **THEN** they are drawn below it

### Requirement: Chance is heard
The music SHALL grow tense near an undecided zone, and a falling chord SHALL resolve it when it is
decided. This SHALL be quieter than the danger of a monster close by.

#### Scenario: Looking at a zone
- **WHEN** a zone nearby is decided
- **THEN** the tension leaves the music, and the chord plays

### Requirement: A nemesis is announced by its motif
Entering a nemesis's room SHALL play its motif once.

#### Scenario: The door
- **WHEN** a run enters a room whose boss is a nemesis
- **THEN** the motif plays, and not for any other boss

### Requirement: Moves in a chain make a rhythm
A spring, a wall jump, a bounce and a launch SHALL each play two notes in time with the music, an
eighth apart, each move a step higher up the chord than the last, until its top.

#### Scenario: A chain of three
- **WHEN** three such moves follow each other
- **THEN** each starts one step of the chord above the one before, whatever was played before the chain
