# fate-zones Specification

## Purpose

Places of a level that are decided during the run: how they resolve, how the party fixes them or
draws them again, and what may never happen to a hero near one.

## Requirements

### Requirement: A level declares its zones
A level SHALL mark the cells of a zone with a digit and give each digit a table of tiles and
weights under the map. A digit without a table, a table without cells, a tile a zone
cannot become, a tile named twice or a weight outside 1 to 1000 SHALL be refused with a reason.

#### Scenario: A table is missing
- **WHEN** a map uses a digit that has no table
- **THEN** the level is refused, and the error names the digit

### Requirement: A zone is unobserved, observed or anchored
An unobserved zone SHALL be air. Observed, its cells SHALL hold one outcome of its table.
An anchored zone SHALL never change again during the run, a lost life included.

#### Scenario: Anchored
- **WHEN** the party shakes any number of times after a zone was anchored
- **THEN** that zone keeps its tiles

### Requirement: A zone resolves before it can be touched
A zone SHALL resolve when a hero comes within their sight, which is longer for Lola than for
Nico and, for both, longer than any hero can run, dash, fall or slam in half a second.
No outcome SHALL appear upon a hero, a monster or the cat, nor near enough to a hero
somebody plays to catch them on their way out: the zone waits.

#### Scenario: At full speed
- **WHEN** a hero comes running, dashing, falling or slamming as fast as they can
- **THEN** the zone is observed at least half a second before they reach it

#### Scenario: Out of a zone that waited
- **WHEN** the last monster leaves a zone while a hero is in it or has just jumped out of it
- **THEN** the zone stays as it is until the hero is clear of it

#### Scenario: Lola looks first
- **WHEN** Lola and Nico walk towards a zone side by side
- **THEN** it resolves at Lola's distance

### Requirement: Nico anchors
Nico's slam landing on or beside an observed zone SHALL anchor it.

#### Scenario: Slam beside it
- **WHEN** Nico's slam lands within reach of an observed zone
- **THEN** it is anchored, at no cost

### Requirement: A shake is paid for and refused when unsafe
A shake SHALL draw every observed zone that is not anchored again, from the same table, for a
price in coins that rises with each shake of the run. In a level with zones the price SHALL be
on the screen, dim when a shake would be refused. Without the coins, with nothing to draw, or
with anybody on or in one of those zones, or a played hero who would be within half a second,
going on as they do, nothing SHALL happen and nothing SHALL be paid.

#### Scenario: Somebody stands on it
- **WHEN** a shake is asked for while a hero stands on an observed zone that is not anchored
- **THEN** nothing changes, no coin is spent, and the refusal is heard

#### Scenario: The other player is on their way
- **WHEN** one player shakes while the other falls or dashes towards a zone
- **THEN** no zone is drawn again where they are within the next half second

### Requirement: The odds shown are the odds used
What the screen shows for a zone SHALL be computed from the table the draw uses.

#### Scenario: Displayed odds
- **WHEN** the odds of a zone are displayed
- **THEN** they are its weights, as shares of 100, and add up to 100
