# Spec Delta

## ADDED Requirements

### Requirement: Screen
A machine with a screen SHALL give apps its current picture as a width, a height and one color number per pixel, along with the red, green and blue values of each color. A machine without one SHALL say so.

#### Scenario: Machine with a screen
- **WHEN** an app asks the C64 for its screen
- **THEN** it gets 384 by 272 color numbers and 16 colors

#### Scenario: Machine without a screen
- **WHEN** an app asks the flat machine for its screen
- **THEN** it is told there is none

### Requirement: Run one frame
A machine with a screen SHALL be able to run until it finishes drawing the current frame, stopping early if the app's condition becomes true or the processor jams.

#### Scenario: One frame at a time
- **WHEN** an app runs one frame twice in a row on the C64
- **THEN** the second takes exactly 19,656 cycles
