# habits Specification

## Purpose
What opponents know of the way the party plays: what is noted, when, and how it fades.

## Requirements

### Requirement: Only what an opponent uses is noted
While an opponent attacks, the world SHALL note how much the party is in the air and how close it
stays, and, as a boss looks ready to attack, whether it has dashed already. Each SHALL be a share between 0 and 1, and each SHALL weigh in some opponent's choice.

#### Scenario: Somebody nobody has seen
- **WHEN** a level starts
- **THEN** every habit is at one half, which pulls no weight

### Requirement: Habits fade
Half a dozen attacks met otherwise SHALL change what opponents expect.

#### Scenario: Playing otherwise
- **WHEN** a party that jumped at every attack stays on the ground for three seconds of attacks
- **THEN** its habit of jumping falls below one half

### Requirement: Opponents know only what they saw
Habits SHALL be noted at the end of a step, and only of heroes within sight of an opponent who is
attacking. A hop SHALL count on its way down only, when whoever answers it has. Opponents of a level SHALL share what they saw. A choice SHALL use the habits of the
steps before, never the input of the step it is made in.

#### Scenario: Nobody is near
- **WHEN** a hero jumps and dashes with no attack within sight
- **THEN** the habits do not change

#### Scenario: Time to react
- **WHEN** a player jumps over each hop 0.3 s after it starts
- **THEN** opponents expect them in the air

#### Scenario: The key pressed now
- **WHEN** two copies of a fight differ only in the keys pressed on the step a choice is made
- **THEN** both make the same choice

### Requirement: Two players are noted as one party
With two players, each step SHALL be noted once, as the mean of the heroes seen. A helper SHALL
not count.

#### Scenario: One jumps, one does not
- **WHEN** one player jumps at every attack and the other never does
- **THEN** the habit of jumping tends to one half
