# campaign-options Specification

## Purpose
How a level of the campaign can have chance and learning opponents without changing the game of anybody who did not ask.

## Requirements

### Requirement: The campaign ships without chance
Each level SHALL have fate and learning opponents off, as an option, or on, in `world.toml`, and off
when nothing is said. No level SHALL ship with either on. Without its options the campaign SHALL
have no zone, no bet, no Dice, and no opponent who learns.

#### Scenario: The game as it starts
- **WHEN** the campaign is loaded without `--fate`
- **THEN** no level has a zone, a bet or Dice, and none is adaptive

#### Scenario: The levels as they were
- **WHEN** a level with an option is loaded without it
- **THEN** each of its tiles is what it was before the option existed

### Requirement: Options never block the way
With `--fate`, each level SHALL be finished by each hero alone, without a bet, whatever its zones
become.

#### Scenario: Every outcome
- **WHEN** every zone of a level is filled in every way
- **THEN** its goal and its secret exit are still in reach of each hero, at walking speed

#### Scenario: The bot
- **WHEN** the bot plays each level with an option, as each hero
- **THEN** it finishes it
