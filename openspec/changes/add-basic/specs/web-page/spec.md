# Spec Delta

## ADDED Requirements

### Requirement: Controls that fit the program
The page SHALL start each bundled program with the controls that program is meant for. People SHALL still be able to change them.

#### Scenario: Opening BASIC
- **WHEN** someone chooses BASIC, or opens a link to it, and types with the screen focused
- **THEN** the letters appear on the C64's screen, including W, A, S, D and Space

#### Scenario: Back to a game
- **WHEN** they then choose Pellet Eater
- **THEN** the arrow keys and Space work as a joystick

### Requirement: Typing on a touch screen
When keys act as the C64 keyboard, a touch screen SHALL offer a way to type with the device's own keyboard, and buttons for Run/Stop and the cursor keys.

#### Scenario: A program on a phone
- **WHEN** someone on a phone opens BASIC, brings up the keyboard and types `PRINT 2+2` and Return
- **THEN** every character arrives in order, and the answer is visible above the keyboard

#### Scenario: Stopping on a phone
- **WHEN** a program is running and they touch Run/Stop
- **THEN** the program stops
