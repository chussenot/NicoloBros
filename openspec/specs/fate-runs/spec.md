# fate-runs Specification

## Purpose
How a fate run is drawn from a seed, what is owed to whoever plays it, and what it leaves behind.

## Requirements

### Requirement: A run is drawn before it starts
Every room of a run, what fills it and where each exit leads SHALL be drawn from the seed and the
party before the first step. The same seed and party SHALL give the same run.

#### Scenario: Twice the same seed
- **WHEN** a run is drawn twice from one seed for one party
- **THEN** both are the same, rooms, slots and ways

### Requirement: Every run is sound
A run SHALL go from a start room to an exit room, each exit SHALL lead to the next stage, and no
room SHALL need a hero who is not there or wear a theme it does not list.

#### Scenario: A thousand seeds
- **WHEN** 1,000 seeds are drawn for each party
- **THEN** every run passes these checks

#### Scenario: The bot
- **WHEN** the bot plays 50 runs, taking either exit at forks
- **THEN** it finishes them all

### Requirement: Tension comes and goes
A run SHALL never meet the same room twice nor the same opponents twice in a row. After a hard stage, the next
one with slots SHALL have kinder opponents, traps and rewards on average.

#### Scenario: Five hundred runs
- **WHEN** 500 runs are drawn
- **THEN** no room is met twice in one, and no fight has the opponents of the one before

### Requirement: A fork is a decision
A room of a run SHALL have two exits only where they lead to two different rooms. A sign over each
SHALL say the kind of room behind it, and stay on the screen while the exit is out of it.

#### Scenario: At a fork
- **WHEN** a hero enters a room with two exits
- **THEN** each exit shows what it leads to

### Requirement: What goes on and what ends
Lives, score, coins, who is played and what opponents learned SHALL go on from room to room; hearts SHALL be full
in each. Losing the last life SHALL end the run. A run SHALL never change the campaign's
progress, lives, coins or score. A run given up SHALL count as played; one cut short by closing the
game is not kept, as with a level.

#### Scenario: A lost run
- **WHEN** the last life is lost
- **THEN** the run is over, and can be started again from the same seed

#### Scenario: The campaign
- **WHEN** a run ends
- **THEN** the campaign is where it was

### Requirement: Runs can be shared
The summary SHALL show the seed, and a run SHALL start from a given seed or from the day's. The day
SHALL be read outside the simulation.

#### Scenario: The same day
- **WHEN** two players with the same party start the run of the same day
- **THEN** they meet the same rooms

### Requirement: The archive gives no power
The save SHALL keep runs played and won, the best score and the furthest room. None of it SHALL
make a run easier.

#### Scenario: After a win
- **WHEN** a run starts after another was won
- **THEN** it starts with the same lives, coins and hearts as the first
