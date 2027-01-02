## ADDED Requirements

### Requirement: A session is recorded whole
With `--playtest NAME` the game SHALL write to one file all it takes to play the session again: the commit,
whether its sources were changed since, how the game starts (options, save, archive, seeds), each input of the simulation, each run started from the title screen, and how
long each frame took. Recording SHALL NOT change the simulation.

#### Scenario: Replayed
- **WHEN** a session is replayed on its own commit, on this machine or another
- **THEN** the hash of the game is the recorded one each time one was written: every second, and at the end if the game
  was closed and not killed
- **AND** no save is written

#### Scenario: Several launches
- **WHEN** the game is launched again with the same name
- **THEN** the launch is added to the file as another part, and the parts before it are untouched but for a last line
  that was cut short, which is removed

#### Scenario: Killed
- **WHEN** the process is killed while somebody plays
- **THEN** the file is readable and holds every frame but, at most, the one being written

#### Scenario: The disk is full
- **WHEN** the file can no longer be written while somebody plays
- **THEN** the game says on the screen that it is not recorded any more, and goes on

#### Scenario: Recorded or not
- **WHEN** the same keys are pressed in the same frames, from the same save and seeds, with and without `--playtest`
- **THEN** the two games are the same

### Requirement: The player marks moments
While a session is recorded, G and B SHALL mark the moment as good or bad, on any screen, without stopping the game. A
small sign SHALL confirm it. Without `--playtest` the two keys do nothing.

#### Scenario: Good
- **WHEN** the player presses G
- **THEN** the mark is in the file at the step it was pressed, and the sign is shown

### Requirement: A few questions after a session
The terminal SHALL ask the session's questions, at most four, once, after its last launch, and keep the answers in its file word for
word. An empty answer SHALL be accepted and reported as no answer.

#### Scenario: Nothing to say
- **WHEN** the player presses Enter at a question, or closes the terminal
- **THEN** the session is complete, and the report says that it was not answered

### Requirement: A session can be read
`--report FILE` SHALL print what happened: time per level or room; each heart and life lost, with what took it and where;
places where several were lost; techniques used and never used; switches and waits; zones and bets; the plans of opponents
and whether they hit; ways taken at forks; marks; answers; slow frames. Each moment SHALL be given by part, time and tick.

#### Scenario: Every loss
- **WHEN** a session in which lives were lost is read
- **THEN** each is listed with its cause and its place

#### Scenario: Another commit
- **WHEN** the replay does not give the hashes of the file
- **THEN** the report says so, and from which moment it can no longer be believed

### Requirement: A moment can be seen again
`--clip FILE` SHALL play a part of a session again from a given time, as the player saw it, and `--record` SHALL save it.

#### Scenario: A mark
- **WHEN** a clip is asked for at the time of a mark
- **THEN** the game shown is the one that was played, step for step

### Requirement: One command for each session
`scripts/playtest.sh N` SHALL build the game, say in two lines what to do, run session N with a save of its own, ask its
questions and write its report beside it. `--send` SHALL put sessions on a branch and open a pull request, and touch nothing
else.

#### Scenario: From a clean clone
- **WHEN** it is run in a fresh clone
- **THEN** the session's file and its report are in `docs/phase-8/sessions/`
