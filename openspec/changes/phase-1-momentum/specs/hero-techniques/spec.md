# Spec Delta

## Purpose

What each hero can do in the air beyond a jump, and the limits that keep levels
in shape.

## ADDED Requirements

### Requirement: Wall rebound
Lola SHALL be able to jump off a wall she touches in the air. The rebound SHALL send
her away from the wall with at least the running speed, or the speed she arrived with
if higher, and SHALL work once per wall side until she lands.

#### Scenario: Arrive fast
- **WHEN** Lola meets a wall in the air at dash speed and presses jump within the grace time
- **THEN** she leaves the wall the other way at that speed

#### Scenario: A single wall cannot be climbed
- **WHEN** Lola rebounds from a wall and comes back to it without landing
- **THEN** a second jump press does nothing

#### Scenario: Nico
- **WHEN** Nico presses jump in the air against a wall
- **THEN** nothing happens beyond the normal jump buffer

### Requirement: Nico's bounce
Nico SHALL jump higher when a jump pressed in the buffer window is taken on a heavy
landing, and the gain SHALL NOT grow from one bounce to the next.

#### Scenario: Timed press
- **WHEN** Nico lands from a full jump with a jump buffered
- **THEN** he rises higher than a jump from standing

#### Scenario: Chain of bounces
- **WHEN** Nico bounces five times in a row
- **THEN** the fifth is no higher than the second

#### Scenario: Lola
- **WHEN** Lola lands the same way
- **THEN** she jumps her normal height
