# c64-sprites Specification

## Purpose

Defines what the C64's eight sprites show, what they touch, how much time they take from the processor, and how an app can look at them.

## Requirements

### Requirement: Drawing sprites
The video chip SHALL draw eight sprites with the shapes, places, colors, widths and heights the program chose, in one color or three. Where sprites overlap, the lowest number SHALL be in front.

#### Scenario: Matches another emulator
- **WHEN** each of the project's sprite test programs runs for a set number of frames
- **THEN** its picture matches the reference picture saved from VICE, comparing color numbers

#### Scenario: Partly off the screen
- **WHEN** a sprite is placed across the edge of the border
- **THEN** only the part inside the border shows

### Requirement: In front or behind
A program SHALL be able to put each sprite in front of the picture or behind it. A sprite behind it SHALL show only where the picture has background. As on the real chip, where a sprite that is behind meets the picture, sprites with higher numbers SHALL be hidden there too.

#### Scenario: Behind some reeds
- **WHEN** a sprite set to be behind crosses a drawn reed
- **THEN** the reed hides it, and the background doesn't

### Requirement: Reusing sprites
A program SHALL be able to show a sprite again further down the same picture by moving it once it is done.

#### Scenario: Sixteen from eight
- **WHEN** a program moves all eight sprites from line 60 to line 150 while line 100 is drawn
- **THEN** the picture shows sixteen

### Requirement: Touching
The chip SHALL record which sprites touched each other and which touched the picture, pixel by pixel, even under the side borders. It SHALL interrupt the processor at the first touch if allowed. A program's read SHALL clear the record, and looking with `peek` SHALL NOT.

#### Scenario: Empty corners
- **WHEN** two sprites overlap only where one of them is transparent
- **THEN** no touch is recorded

#### Scenario: Looking first
- **WHEN** an app peeks at `$D01E` after a touch, and then the program reads it
- **THEN** both see the touch, and the program's next read gives 0

### Requirement: Time taken
The chip SHALL pause the processor to fetch sprites on the same cycles as a real European C64, and only on lines where a sprite needs it.

#### Scenario: Eight sprites
- **WHEN** a program that only reads runs on a line where all eight sprites are fetched and no characters are
- **THEN** it is paused for 19 of the 63 cycles

#### Scenario: Public test
- **WHEN** VICE's test of the cycles sprites take runs
- **THEN** it reports a pass

### Requirement: Looking at sprites
An app SHALL be able to read and change every counter of each sprite between cycles. It SHALL also be able to list each time a sprite was shown in the picture being drawn and in the last whole one, with its place and where its shape came from.

#### Scenario: Finding reuse
- **WHEN** a program shows sprite 2 twice in each picture
- **THEN** the list for the last picture has sprite 2 twice, with both places
