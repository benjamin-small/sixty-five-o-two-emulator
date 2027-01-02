# Spec Delta

## ADDED Requirements

### Requirement: A DOS game of our own

The bundled programs SHALL include a DOS game made for this project, Keeper's Light, with its source and a guide to reading
it. It SHALL be an ordinary DOS program that also runs in DOSBox, and use the screen, keyboard and timer directly, as
games of its time did.

#### Scenario: Built again
- **WHEN** its source is assembled and linked in the emulator
- **THEN** the result is the same, byte for byte, as the game that is bundled

#### Scenario: Leaving
- **WHEN** someone presses Escape in it
- **THEN** it puts back the timer, the keyboard and the text screen, and returns to DOS

### Requirement: A font of its own

The PC SHALL use a font that may be published, with its source and license beside it, and never one copied from a PC's BIOS.

#### Scenario: Every character
- **WHEN** a program shows each of the 256 characters
- **THEN** each has a shape, in both sizes that the BIOS offers
