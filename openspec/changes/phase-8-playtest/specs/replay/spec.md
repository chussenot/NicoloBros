## ADDED Requirements

### Requirement: A run is the same on every machine
The simulation SHALL use only arithmetic whose result is the same, to the last bit, on every system.

#### Scenario: A bat's wave
- **WHEN** the heights of a bat and of the bat queen are computed on two systems
- **THEN** they are the same, bit by bit

#### Scenario: Somebody uses the system's maths library in the simulation
- **WHEN** code under `src/game/` calls a function of it, such as `f32::sin`
- **THEN** the checks fail
