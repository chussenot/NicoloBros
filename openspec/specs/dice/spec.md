# dice Specification

## Purpose

Dice, a character who offers bets whose stake, prize and odds are always shown and always true.

## Requirements

### Requirement: Dice offers three bets
Dice SHALL offer a Safe bet, a Risk bet and Double or Nothing, each a block to jump into from
below, with its stake, its prize and its odds written on it. Each SHALL be good for one bet
in a run. Without the stake nothing SHALL be drawn or taken.

#### Scenario: A bet is won
- **WHEN** a hero with enough coins jumps into a block and the draw is a win
- **THEN** the party has its coins less the stake, plus the prize, and the block is spent

#### Scenario: Too few coins
- **WHEN** a hero without the stake jumps into a block
- **THEN** nothing is paid, nothing is drawn, and the block is still good

### Requirement: Dice never lies
What Dice says of a bet and what the block shows SHALL be computed from the table the draw
uses, from the fate stream.

#### Scenario: Long-run odds
- **WHEN** a bet is drawn 10,000 times or more from a fixed seed
- **THEN** the share of wins agrees with the odds shown within four standard deviations

### Requirement: Nobody has to bet
A room with zones or with Dice SHALL be finished without a bet, a shake or an anchor,
whatever the zones resolve to.

#### Scenario: The fate lab, refused
- **WHEN** a bot that never bets, shakes or slams plays the lab with many seeds
- **THEN** it finishes it with each hero, every time
