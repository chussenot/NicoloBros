# adaptive-opponents Specification

## Purpose
How opponents that learn choose among moves they always have, and what stays fair whatever they choose.

## Requirements

### Requirement: Choices are weighted and bounded
An opponent SHALL draw its next move from a table of moves it always has, from the enemy
stream. Whatever the habits, every weight SHALL stay from `MIN_WEIGHT` to `MAX_WEIGHT`.

#### Scenario: Extreme habits
- **WHEN** any habits from 0 to 1 are given
- **THEN** every move keeps a weight within the bounds

### Requirement: Opposite players meet different fights
Against a player who jumps once at each rush and one who dashes away at each wind-up, the beetle king SHALL choose his
plans with measurably different frequencies. So SHALL a jelly its hops.

#### Scenario: Two scripted players
- **WHEN** a player who jumps at each rush and one who dashes at each wind-up fight the king, both
  up to 0.3 s late
- **THEN** he feints more at the first, and holds more against the second

### Requirement: Personalities are stable
A jelly SHALL be eager or wary from its first hop to its last, whatever the habits. Its place
among the monsters of the map SHALL decide which.

#### Scenario: Two neighbours
- **WHEN** two jellies of different characters face the same habits
- **THEN** their weights differ

### Requirement: Every attack is announced in full
Every plan SHALL show a whole wind-up of `WINDUP_TICKS` or more before each rush that goes on
across the arena. A feint SHALL be followed by a second whole wind-up, unless it reaches the wall: it is then a charge. An attack held back SHALL look
ready while it waits. A jelly's crouch SHALL show which hop comes.

#### Scenario: A hop
- **WHEN** a hero who stands still answers any hop 0.3 s after its crouch starts
- **THEN** some way of walking, running or jumping avoids it

#### Scenario: A feint
- **WHEN** the king feints
- **THEN** he stops after a short rush and winds up again in full before he charges

### Requirement: The king stays beatable
The king SHALL keep `BOSS_HP` hits and a daze after every charge, whatever he chose.

#### Scenario: The bot
- **WHEN** a bot that is shown each wind-up as a plain charge, and cannot see what will be drawn,
  fights the king as each hero and with several seeds
- **THEN** it wins every time

### Requirement: Learning is switched on by level
Opponents SHALL learn only in a level whose rules say `adaptive`. Without it, no habit SHALL be
noted, no number drawn, and every opponent SHALL move as it did before.

#### Scenario: The campaign
- **WHEN** a campaign level is played
- **THEN** its jellies and its boss play as in a level without the rule
