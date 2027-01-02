# pc-video Specification

## Purpose

What a DOS program can put on a PC's screen, how it gets there, and what an app can see of it.

## Requirements

### Requirement: Text and graphics

The PC SHALL show the text modes of 40 and 80 columns, and these graphics modes, chosen with the BIOS's
numbers: 4, 5 and 6 (CGA), 0Dh, 0Eh and 10h (EGA), 11h, 12h and 13h (VGA). A program that asks for another
mode SHALL be stopped, with the mode named.

#### Scenario: Text written straight to memory
- **WHEN** a program puts the letter `A` and the color 1Eh at `B800:0000`
- **THEN** the top left of the picture shows a yellow `A` on blue

#### Scenario: 256 colors
- **WHEN** a program sets mode 13h and writes 4 at `A000:0000`
- **THEN** the first dot of the picture is red

#### Scenario: A mode it doesn't have
- **WHEN** a program asks the BIOS for mode 6Ah
- **THEN** it stops, and the message names mode 6Ah

### Requirement: The card's own registers

Programs SHALL be able to use the card directly: its four planes with every way of reading and writing
them, its colors, where in its memory the picture starts, how wide a row is, and 256 colors with the planes
apart, which games call mode X.

#### Scenario: Mode X
- **WHEN** a program sets mode 13h, turns off its chaining, and writes to one plane
- **THEN** only every fourth dot of the picture changes

#### Scenario: Moving the picture
- **WHEN** a program draws a second picture elsewhere in the card's memory and moves the start there
- **THEN** the picture shows the second one

#### Scenario: Fading
- **WHEN** a program changes a color without drawing
- **THEN** every dot of that color changes in the next picture

#### Scenario: A register it doesn't act on
- **WHEN** a program writes to a register of the card that we keep but don't act on
- **THEN** the program goes on, and an app can see which register that was

### Requirement: Waiting for the picture

A program that waits for the gap between two pictures SHALL see it come and go about 70 times in
each second of the PC's time, or 60 in the modes with 480 lines.

#### Scenario: In step with the screen
- **WHEN** a program counts those gaps for one second of the PC's time in mode 13h
- **THEN** it counts 70, give or take one

### Requirement: The picture as numbers

An app SHALL be able to get the picture as colors with its width and height at any moment, the text on the
screen as characters, and the card's state, without changing anything.

#### Scenario: Looking changes nothing
- **WHEN** an app takes the picture and reads the card's memory while a program is between reading and
  writing a plane
- **THEN** the program goes on as if nobody had looked
