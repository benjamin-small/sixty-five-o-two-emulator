# Spec Delta

## ADDED Requirements

### Requirement: The BIOS's screen, keyboard and clock

The BIOS SHALL do what programs commonly ask of it: set and name the mode, place the cursor, write and read
characters, scroll, set colors, choose a page, write and read dots, read and look for keys, tell which shift keys are
down, and tell and set the time since midnight. Where programs look in memory for what the BIOS knows, it SHALL be there.
Other requests SHALL stop the program and be named, as before.

#### Scenario: Asking for a key without waiting
- **WHEN** a game asks whether a key is waiting, and none is
- **THEN** it is told so, and goes on

#### Scenario: Printing reaches the screen
- **WHEN** a program prints `Hello` through DOS and nothing sends its output elsewhere
- **THEN** the text is on the PC's screen at the cursor, and the app still gets it as printed text

#### Scenario: A routine in front
- **WHEN** a program puts its own routine in front of the timer's or keyboard's, and calls the old one from it
- **THEN** both do their work

#### Scenario: No mouse
- **WHEN** a program asks for a mouse
- **THEN** it is told that there is none, and goes on

### Requirement: Going back with a screen

Going back SHALL return the screen, the keyboard, the timer and waiting interrupts to what they were.

#### Scenario: Back past a mode
- **WHEN** a program sets mode 13h and draws, and someone goes back to before that
- **THEN** the text screen is there again, with its text

## MODIFIED Requirements

### Requirement: Unknown requests stop

When a program asks DOS or the BIOS for something that isn't there, it SHALL stop, and the reason SHALL name the interrupt, the number of the request, and the address.

#### Scenario: Asking for more memory than a PC started with
- **WHEN** a program calls `INT 67h`, which belongs to a kind of memory card that ours lacks
- **THEN** it stops, and the reason names interrupt 67
