# pellet-eater Specification

## Purpose

Defines how Pellet Eater plays: a maze game about a hamster gathering pellets while owls hunt it, used to show the emulated processor at work.

## Requirements

### Requirement: Moving
The hamster SHALL move through the maze with joystick 2, or the W, A, S and D keys, and stop at walls. A turn asked for early SHALL happen at the next opening.

#### Scenario: Turning early
- **WHEN** the player pushes up while running left, just before an opening above
- **THEN** the hamster turns up at the opening

### Requirement: Carrying and banking
Moving onto a pellet SHALL pick it up if there is room in the hamster's cheeks, which hold 8. Reaching the nest SHALL bank every pellet carried, and a fuller load SHALL score more per pellet. The hamster SHALL slow down as its cheeks fill.

#### Scenario: Banking a full load
- **WHEN** the hamster reaches the nest carrying 8 pellets
- **THEN** its cheeks empty and the score rises by more than 8 single pellets would give

#### Scenario: Full cheeks
- **WHEN** the hamster crosses a pellet with full cheeks
- **THEN** the pellet stays where it is

### Requirement: Owls
Owls SHALL move through the maze, each choosing its way differently. An owl that touches the hamster SHALL cost a life, and any pellets it was carrying SHALL return to the maze.

#### Scenario: Caught while carrying
- **WHEN** an owl touches a hamster carrying 5 pellets
- **THEN** a life is lost, the score does not change, and 5 pellets are back in the maze

### Requirement: Levels and game over
Banking every pellet SHALL start a faster level. Losing the third life SHALL end the game, show the score, and return to the demo.

#### Scenario: Clearing the maze
- **WHEN** the last pellet is banked
- **THEN** the maze refills and the owls are faster

### Requirement: Demo
The game SHALL start by playing itself, and SHALL start a real game when the player presses fire or the space bar.

#### Scenario: Left alone
- **WHEN** the game loads and nothing is pressed for 60 seconds of emulated time
- **THEN** the hamster has moved around the maze and banked pellets by itself

### Requirement: Ordinary C64 program
The game SHALL be a single `.prg` that runs on a PAL C64 with no system software or sprites.

#### Scenario: Another emulator
- **WHEN** the same file is run in VICE
- **THEN** the game starts and plays the same way

### Requirement: Repeatable
The same input at the same times SHALL always give the same game.

#### Scenario: Replaying input
- **WHEN** a recorded series of joystick moves is played back from the start
- **THEN** the final score and screen are identical
