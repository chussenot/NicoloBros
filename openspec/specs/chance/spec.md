# chance Specification

## Purpose

Random numbers that belong to a run: where they come from, how they are drawn, and why the same
seed and inputs always give the same game.

## Requirements

### Requirement: A run has a seed
The world SHALL start from an explicit seed. The same level, party, seed and inputs SHALL
give the same run, tick by tick, and the streams SHALL be part of the state hash.

#### Scenario: Same seed
- **WHEN** a run with resolved zones, shakes and bets is replayed with its seed
- **THEN** every hash is the same

#### Scenario: Another seed
- **WHEN** the same inputs are played with other seeds
- **THEN** some zone resolves to another outcome

### Requirement: Streams are independent
Random numbers SHALL come from four streams made from the seed: world, encounter, enemy and
fate. Drawing from one SHALL leave the others as they were.

#### Scenario: One stream is used
- **WHEN** a thousand numbers are drawn from one stream
- **THEN** the next numbers of the three others are those of a fresh run

### Requirement: Draws follow their weights
An outcome SHALL be drawn with the probability its weight gives it in its table. A table
SHALL be refused when an outcome has less than one chance in a hundred.

#### Scenario: Ten thousand draws
- **WHEN** a table is drawn 10,000 times or more from a fixed seed
- **THEN** each outcome's share agrees with its weight within four standard deviations

### Requirement: Levels without chance draw nothing
A level without a zone or Dice SHALL play the same whatever the seed.

#### Scenario: The campaign
- **WHEN** a campaign level is played with the same inputs and two seeds
- **THEN** both runs end in the same place, with the same score, and no number was drawn
