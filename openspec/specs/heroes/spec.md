# heroes Specification

## Purpose

What sets Nico and Lola apart: his weight and his slam, her dash and her hold on walls.

## Requirements

### Requirement: Nico's slam
Nico SHALL drop at `SLAM_SPEED` when down goes down in the air (holding it does
nothing more), keeping his horizontal speed, until he lands, stomps, is hurt or takes a spring. The slam SHALL break every
cracked block he comes down on and go on through it. A slam SHALL NOT start during a
stun.

#### Scenario: Break through
- **WHEN** Nico slams onto a cracked block over a room
- **THEN** the block is gone and he lands in the room in the same slam

#### Scenario: A plain fall
- **WHEN** Nico falls on a cracked block without a slam, or Lola presses down above one
- **THEN** the block holds

#### Scenario: Slam into a bounce
- **WHEN** Nico presses jump just before a slam lands on a floor
- **THEN** he takes the bounce of any heavy landing, no higher

#### Scenario: Slam onto an enemy
- **WHEN** Nico slams onto an enemy that can be stomped
- **THEN** it is stomped and he bounces, as from any fall

### Requirement: Lola's air control
Lola SHALL speed up and turn round in the air faster than Nico. Ground speeds and jump
heights SHALL be the same for both.

#### Scenario: Turn round in the air
- **WHEN** both heroes reverse in the air from a run
- **THEN** Lola is back at a run the other way first

### Requirement: Each hero alone finishes the campaign
Every campaign level SHALL be finished by the bot with Nico alone and with Lola alone.

#### Scenario: All levels
- **WHEN** the test suite runs
- **THEN** every level is finished by each hero alone

#### Scenario: Margins for both
- **WHEN** a hero's movement differs from the other's
- **THEN** the reach margins of the campaign are checked for each hero
