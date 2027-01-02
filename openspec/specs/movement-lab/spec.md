# movement-lab Specification

## Purpose

A room outside the campaign where each movement technique can be tried by hand and
measured by a test, so that constants come from numbers.

## Requirements

### Requirement: A lab outside the campaign
The game SHALL start the lab with `--lab NAME`, without touching the save, and the
lab SHALL NOT appear on any map.

#### Scenario: Start the lab
- **WHEN** the game is started with `--lab momentum`
- **THEN** it begins in the momentum room

### Requirement: The lab covers the techniques
The momentum room SHALL contain springs, walls to rebound between, a moving platform, a
gap wider than a running jump, and a chain of enemies to bounce on.

#### Scenario: Contents
- **WHEN** the room is parsed
- **THEN** each of these parts is present

### Requirement: The lab is finished by each hero
The bot SHALL finish the momentum room with Nico and with Lola.

#### Scenario: Both heroes
- **WHEN** the bot plays the momentum room as each hero
- **THEN** it reaches the goal without losing a life

### Requirement: Techniques are measured
A test SHALL report, for each technique, the distance covered, the top speed, the
speed kept 0.1 s later and the time until the speed is back to the top speed, and SHALL fail when one
leaves its documented range.

#### Scenario: A constant changes
- **WHEN** a movement constant changes enough to move a measure out of its range
- **THEN** the test fails and prints the measure
