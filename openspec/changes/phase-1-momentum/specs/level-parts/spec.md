# Spec Delta

## Purpose

Parts of a level that act on whoever touches them, drawn in the level file like any
other tile.

## ADDED Requirements

### Requirement: Springs
A spring SHALL throw up any hero who comes to rest on it, at a fixed speed, and SHALL
end a dash that touches it without taking its horizontal speed.

#### Scenario: Land on a spring
- **WHEN** a hero falls onto a spring
- **THEN** the hero rises higher than a held jump, with the same horizontal speed

#### Scenario: Dash into a spring
- **WHEN** Lola dashes along the ground onto a spring
- **THEN** the dash ends and she leaves it upward at the dash's horizontal speed

### Requirement: Moving platforms
A moving platform SHALL follow a path that depends only on the tick, carry a hero who
stands on it, let heroes through from below, and give its speed to a hero who leaves it.

#### Scenario: Ride
- **WHEN** a hero stands still on a moving platform
- **THEN** the hero stays at the same place on it

#### Scenario: Jump off
- **WHEN** a hero jumps from a platform moving the same way
- **THEN** the jump starts with the platform's speed added

#### Scenario: Squeezed against a wall
- **WHEN** a platform carries a hero against a solid tile
- **THEN** the hero stops at the tile and is never inside it
