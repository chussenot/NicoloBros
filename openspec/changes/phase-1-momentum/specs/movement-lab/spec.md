# Spec Delta

## Purpose

A room outside the campaign where each movement technique can be tried by hand and
measured by a test, so that constants come from numbers.

## ADDED Requirements

### Requirement: A lab outside the campaign
The game SHALL start the lab with `--lab NAME`, without touching the save, and the
lab SHALL NOT appear on any map.

#### Scenario: Start the lab
- **WHEN** the game is started with `--lab momentum`
- **THEN** it begins in the momentum room

### Requirement: The lab is finished by each hero
The bot SHALL finish the momentum room with Nico and with Lola.

#### Scenario: Both heroes
- **WHEN** the bot plays the momentum room as each hero
- **THEN** it reaches the goal without losing a life

### Requirement: Techniques are measured
A test SHALL report, for each technique, the distance covered, the top speed, the
speed kept one second later and the time to recover control, and SHALL fail when one
leaves its documented range.

#### Scenario: A constant changes
- **WHEN** a movement constant changes enough to move a measure out of its range
- **THEN** the test fails and prints the measure
