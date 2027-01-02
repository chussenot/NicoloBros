# hero-techniques Specification

## Purpose

What each hero can do in the air beyond a jump, and the limits that keep levels
in shape.

## Requirements

### Requirement: Wall rebound
Lola SHALL be able to jump off a wall she touches in the air, or touched no more than
`REBOUND_TICKS` ago. The rebound SHALL send her up, and away from the wall at the running
speed or the speed she arrived with if higher. It SHALL work once off a wall on her left
and once off a wall on her right until she stands on something, stomps, or takes a spring.

#### Scenario: Arrive fast
- **WHEN** Lola meets a wall in the air at dash speed and presses jump within `REBOUND_TICKS`
- **THEN** she leaves the wall the other way at that speed, rising

#### Scenario: Two facing walls
- **WHEN** Lola rebounds between two facing walls without landing
- **THEN** she gets two rebounds, one for each side, and no third

#### Scenario: A single wall cannot be climbed
- **WHEN** Lola rebounds from a wall and comes back to it without landing
- **THEN** a second jump press does nothing

#### Scenario: Nico
- **WHEN** Nico presses jump in the air against a wall
- **THEN** nothing happens beyond the normal jump buffer

### Requirement: Nico's bounce
Nico SHALL jump higher when a jump pressed in the buffer window, or on the tick after
the landing, is taken on a heavy landing, and the gain SHALL NOT grow from one bounce to
the next.

#### Scenario: Timed press
- **WHEN** Nico lands from a full jump with a jump buffered
- **THEN** he rises higher than a jump from standing

#### Scenario: Chain of bounces
- **WHEN** Nico bounces five times in a row
- **THEN** the fifth is no higher than the second

#### Scenario: Lola
- **WHEN** Lola lands the same way
- **THEN** she jumps her normal height
