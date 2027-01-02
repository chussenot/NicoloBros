# replay Specification

## Purpose

Prove that a run is a function of its starting point and its inputs, and find the
first tick where two runs part when it is not.

## Requirements

### Requirement: Runs can be replayed
The simulation SHALL let a run be recorded as its starting point and one input per
tick, and replayed into the same states.

#### Scenario: Same inputs, same states
- **WHEN** a recorded run is replayed
- **THEN** the hash of the world is the same at every tick

#### Scenario: One input differs
- **WHEN** one input of a recording is changed so that the state changes
- **THEN** the comparison names the first tick where the two runs differ

#### Scenario: A change without effect
- **WHEN** the changed input has no effect, such as a dash pressed as Nico
- **THEN** the comparison reports the runs as equal

#### Scenario: A chain of techniques
- **WHEN** a run that chains a dash, a spring and a wall rebound is replayed
- **THEN** every hash is the same

### Requirement: The hash covers the whole state
The hash SHALL depend on every field of the world that a step writes, and the level SHALL
be part of the recording;
adding a field to the world without deciding how it is hashed SHALL NOT compile.

#### Scenario: A hidden field
- **WHEN** two worlds differ only by a timer that nothing displays
- **THEN** their hashes differ
