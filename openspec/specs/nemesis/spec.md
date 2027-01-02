# nemesis Specification

## Purpose
How the lives lost in fate runs make the boss of the next one, and what keeps it fair and true.

## Requirements

### Requirement: Falls are remembered, and not for ever
Every life lost in a fate run SHALL be noted with what took it, the room's name, how long it was
under attack in that room and how much of that in the air, and how many attacks of a boss found the
dash of somebody who has one spent. Being thrown back by a hit SHALL count for nothing. At
most 20 SHALL be kept, the latest. One that makes no sense SHALL cost nothing but itself.

#### Scenario: The 21st
- **WHEN** a 21st life is lost
- **THEN** the oldest fall is forgotten

### Requirement: A nemesis is made of falls
With three falls or more when its room is entered, the boss of a player's own run SHALL be a nemesis with a name, a crest and at
most three traits. Each trait, and each line it says, SHALL follow from the falls kept, and each trait
SHALL be one this boss has a use for.

#### Scenario: Three falls in the air
- **WHEN** three falls show a player in the air for 80 % of the time under attack
- **THEN** a beetle king feints more and says 80 %, and the others, who never feint, say nothing of it

#### Scenario: What it expected is not what you did
- **WHEN** a life is lost to a nemesis that came in expecting jumps
- **THEN** the fall notes what the party did in that fight

### Requirement: A nemesis is beatable
A nemesis SHALL have the hits, wind-ups and dazes of any boss. It SHALL only start with an
expectation, which fades only once the fight is on, and bring at most one ordinary monster.

#### Scenario: Every one of them
- **WHEN** the bot fights nemeses of every combination of traits, as each hero
- **THEN** it wins every time, in each boss room

#### Scenario: Beaten
- **WHEN** the nemesis is beaten and its room left, by the goal or by giving up
- **THEN** the falls are forgotten, lives lost to it included

#### Scenario: Lost
- **WHEN** the last life is lost to the nemesis
- **THEN** no fall is forgotten, and the same run started again meets a nemesis of all of them

### Requirement: Shared runs are the same for everybody
The day's run, and a run from a given seed, SHALL have no nemesis.

#### Scenario: The day's run
- **WHEN** a player with many falls starts the day's run
- **THEN** its boss is the one everybody meets
