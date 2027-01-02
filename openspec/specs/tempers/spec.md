# tempers Specification

## Purpose
What sets one walking monster, or one boss, from another of its kind, without any new attack.

## Requirements

### Requirement: A temper is for life
In an adaptive level every walking monster SHALL have one temper, drawn from the world's seed and
its number, the same after a lost life. Elsewhere none SHALL have one.

#### Scenario: After a lost life
- **WHEN** a life is lost and the monsters are back
- **THEN** each has the temper it had

### Requirement: Tempers only choose among what a monster does
A temper SHALL only turn a walker round or change its pace, at most twice a second, and never over
a ledge or into a wall. It SHALL add no attack, see nothing behind a wall, a floor or a gap, and react to where heroes
were before the step, never to its input.

#### Scenario: On an island
- **WHEN** a walker of any temper lives on an island with a hero beyond it
- **THEN** it never leaves the island, and turns round no more often than any other

### Requirement: Each temper can be told apart
A hunter SHALL come for a hero it sees, a guardian keep to its post, a collector to the nearest coin, a
gambler change its pace, and a mimic walk the way the hero walks. A mark of its own shape
SHALL show each.

#### Scenario: A guardian
- **WHEN** a guardian walks for half a minute
- **THEN** it stays within a few tiles of its post

### Requirement: Every boss has more than one plan
Each of the three bosses SHALL choose between charging and holding in adaptive levels, and the
beetle king between those and a feint. Every rush across the arena SHALL follow a full wind-up and
end in a daze.

#### Scenario: Time to answer
- **WHEN** a boss who held back goes at last, and a hero who stood anywhere near acts 0.3 s later
- **THEN** there is a walk, a run or a jump that avoids the hit, for each boss and each hero

#### Scenario: The bot against each
- **WHEN** the bot fights each boss who learns, as each hero and with several seeds
- **THEN** it wins every time
