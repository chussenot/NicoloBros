# Spec Delta

## Purpose

Prove that a run is a function of its starting point and its inputs, and find the
first tick where two runs part when it is not.

## ADDED Requirements

### Requirement: Runs can be replayed
The simulation SHALL let a run be recorded as its starting point and one input per
tick, and replayed into the same states.

#### Scenario: Same inputs, same states
- **WHEN** a recorded run is replayed
- **THEN** the hash of the world is the same at every tick

#### Scenario: One input differs
- **WHEN** one input of a recording is changed and it is replayed
- **THEN** the comparison names the first tick where the two runs differ

### Requirement: The hash covers the whole state
The hash SHALL depend on every field of the world that a step reads or writes, and
adding a field to the world without deciding how it is hashed SHALL NOT compile.

#### Scenario: A hidden field
- **WHEN** two worlds differ only by a timer that nothing displays
- **THEN** their hashes differ
