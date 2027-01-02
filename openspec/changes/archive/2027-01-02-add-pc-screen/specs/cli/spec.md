# Spec Delta

## ADDED Requirements

### Requirement: A DOS program's screen

`emu6502 screen` SHALL run a DOS program for a while and print the text on its screen, or save the picture with
`--png`. It SHALL press keys on the way when asked, and take the same options for a folder and arguments as `run`.

#### Scenario: A title screen
- **WHEN** someone runs `emu6502 screen GAME.EXE --seconds 3 --png title.png`
- **THEN** `title.png` has the picture after three seconds of the PC's time

#### Scenario: Pressing keys
- **WHEN** they add `--keys "1:enter,2:left+space"`
- **THEN** Enter is pressed after one second, and both other keys after two

#### Scenario: A picture without text
- **WHEN** the screen is in a graphics mode and `--png` isn't given
- **THEN** it says so and suggests `--png`

#### Scenario: Running a game with run
- **WHEN** someone runs a program with `emu6502 run` and it ends in a graphics mode
- **THEN** what it printed is shown as before, with a note that `screen` shows the picture
