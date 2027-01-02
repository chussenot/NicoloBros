# saves Specification

## Purpose
What a save promises its player when the game that reads it is older or newer than the one that wrote it.

## Requirements

### Requirement: Saves have a version
A save SHALL carry a version. One from before there were versions SHALL load with its progress whole,
and be written with the current version.

#### Scenario: An old save
- **WHEN** a save without a version is loaded
- **THEN** its lives, coins and cleared levels are there

### Requirement: A later save is left alone
A save of a later version SHALL be neither read nor written over, and the title
screen SHALL say so, even if this game cannot make sense of what is in it.

#### Scenario: From a later game
- **WHEN** the save's version is higher than the game's
- **THEN** the game plays without saving, and the file is unchanged
