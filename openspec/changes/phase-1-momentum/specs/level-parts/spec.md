# Spec Delta

## Purpose

Parts of a level that act on whoever touches them, drawn in the level file like any
other tile.

## ADDED Requirements

### Requirement: Springs
A spring SHALL throw up any hero who touches its top, at a fixed speed, and SHALL end a
dash that does so without taking its horizontal speed. A jump pressed just before or just
after SHALL NOT lower the launch.

#### Scenario: Land on a spring
- **WHEN** a hero falls onto a spring
- **THEN** the hero rises higher than a held jump, with the same horizontal speed

#### Scenario: Dash into a spring
- **WHEN** Lola dashes along the ground onto a spring
- **THEN** the dash ends and she leaves it upward at the dash's horizontal speed

#### Scenario: Late jump press
- **WHEN** jump is pressed within the coyote time or the jump buffer around a launch
- **THEN** the hero rises exactly as high as without the press

### Requirement: Moving platforms
A moving platform SHALL follow a path that depends only on the time since the hero's last
start, carry a hero who
stands on it, let heroes through from below, and give its speed to a hero who leaves it.

#### Scenario: Ride
- **WHEN** a hero stands still on a moving platform
- **THEN** the hero stays at the same place on it

#### Scenario: Jump off
- **WHEN** a hero jumps from a platform moving the same way
- **THEN** the jump starts with the platform's speed added

#### Scenario: After a lost life
- **WHEN** the hero loses a life and respawns
- **THEN** platforms hold still during the death sequence, then start from the same place as at the level's start

#### Scenario: Squeezed against a wall
- **WHEN** a platform carries a hero against a solid tile
- **THEN** the hero stops at the tile and is never inside it
