# bundled-roms Specification

## Purpose

Defines which system software and games ship with the project, and what must be true for them to be published legally.

## Requirements

### Requirement: Publishable contents only
Every bundled file SHALL have a license that allows publishing it, stated beside the file with where it came from. Commodore's ROMs and commercial games SHALL NOT be bundled.

#### Scenario: Checking a bundled file
- **WHEN** someone looks at any bundled ROM or game
- **THEN** they find its license, its author and its exact source next to it

#### Scenario: Unmodified system ROMs
- **WHEN** the bundled system ROMs are compared with the published originals
- **THEN** their checksums match

### Requirement: Available to apps
Apps SHALL be able to list the bundled programs by name with a short description, and load any of them without reading files.

#### Scenario: Building a picker
- **WHEN** an app asks for the bundled programs
- **THEN** Pellet Eater is listed with its name, description and contents

### Requirement: Games match their source
Each bundled game SHALL be reproducible from the source in this repository.

#### Scenario: Rebuilding
- **WHEN** CI assembles a game from source
- **THEN** the result is identical to the bundled file

### Requirement: Labels for the debugger
Each bundled game SHALL come with the names of its routines and variables and their addresses.

#### Scenario: Naming an address
- **WHEN** an app looks up the address of one of Pellet Eater's routines
- **THEN** it gets the routine's name from the source

### Requirement: More than one game
Every bundled game SHALL be listed with its name and a short description, and SHALL come with a few debugger commands worth trying in it. Turnip Patrol SHALL be listed first, as the web page opens on it.

#### Scenario: Choosing a game
- **WHEN** someone opens the web page's list of programs
- **THEN** Pellet Eater and Turnip Patrol are both there, and choosing either starts it

#### Scenario: Link to a game
- **WHEN** someone opens an address ending `#view=split&program=turnip-patrol`
- **THEN** the page opens in the Split view with Turnip Patrol running

### Requirement: Adapted programs credit their source
A bundled program adapted from someone else's source SHALL come with the original's license and copyright, a link to the exact version it came from, and a list of what was changed. Its name and description SHALL NOT suggest that the original author made or endorses it.

#### Scenario: Checking where BASIC came from
- **WHEN** someone looks at the bundled BASIC or its source
- **THEN** they find Microsoft's copyright and MIT license, the exact original, and our changes beside it

#### Scenario: Reading a change in place
- **WHEN** someone reads a part of the source that differs from the original
- **THEN** a comment there says that it was changed for the C64

### Requirement: Programs say how they are controlled
Each bundled program SHALL say whether it is meant for a joystick or the keyboard.

#### Scenario: Choosing controls for an app
- **WHEN** an app looks at the bundled programs
- **THEN** the games ask for a joystick, and BASIC asks for the keyboard

### Requirement: Cartridges of our own
The library SHALL come with Deep Roots and Night Train, both our own work, with their source and names. Each bundled program SHALL say which machine it is for.

#### Scenario: Exploring
- **WHEN** someone walks from one region of Deep Roots into the next
- **THEN** the cartridge switches to that region's bank, and its shapes are copied from there

#### Scenario: Coming back later
- **WHEN** someone finds a seed, and the console is switched off and on with the cartridge's memory kept
- **THEN** the seed is still theirs

#### Scenario: Night Train
- **WHEN** Night Train runs
- **THEN** its hills, trees and track move at different speeds, using the cartridge's line counter

### Requirement: Cartridges with sound
Deep Roots and Night Train SHALL have sound of our own making. It SHALL NOT keep either from finishing a turn within a picture, or change how they play.

#### Scenario: Another region, another tune
- **WHEN** someone walks from one region of Deep Roots into the next
- **THEN** the tune changes to the one in that region's bank

#### Scenario: An effect during a tune
- **WHEN** the mole digs while a tune plays
- **THEN** the digging is heard, and the tune goes on in time

#### Scenario: A train that quickens
- **WHEN** the train in Night Train goes faster
- **THEN** the beats of its engine come closer together, and they stop when it does

### Requirement: A picture that shows off sprites
The library SHALL come with Koi Pond, our own work, with its source and names. It SHALL use a bitmap, show more than eight sprites in a picture, pass some behind the picture, and act on what touches.

#### Scenario: Left alone
- **WHEN** Koi Pond runs
- **THEN** twelve koi swim in it, though the video chip has eight sprites

#### Scenario: A nudge
- **WHEN** someone steers the duckling into a koi
- **THEN** the koi darts away

### Requirement: C64 programs with sound
Turnip Patrol, Pellet Eater and Koi Pond SHALL have sound of our own making. It SHALL NOT keep any of them from finishing a turn within a picture where it did so before, or change what they draw or how they play.

#### Scenario: Fewer aliens
- **WHEN** aliens are shot in Turnip Patrol until few are left
- **THEN** the beat under the game gets quicker

#### Scenario: Two sounds at once
- **WHEN** more happens in a game than there are voices for
- **THEN** the more important sounds are heard, and none hangs

#### Scenario: Quiet water
- **WHEN** Koi Pond runs with sound on
- **THEN** its tune plays, and one of its voices gets slowly brighter and darker

#### Scenario: The same demo
- **WHEN** any of the three plays by itself for a minute
- **THEN** it ends on the same picture as before it had sound

### Requirement: Source for the debugger
For each program we wrote or adapted, an app SHALL be able to get its source and the line that each instruction came from. Every instruction SHALL have a line, and automated checks SHALL fail if the lines don't match the source. An app that doesn't ask for the source SHALL NOT have to carry it.

#### Scenario: Source changed without rebuilding
- **WHEN** someone adds a line to a game's source and doesn't run the build script
- **THEN** the checks fail and say what to run

### Requirement: DOS programs to try
The project SHALL come with some of Microsoft's own DOS tools, unmodified, with their license and where they came from, and with a DOS program of our own with its source.

#### Scenario: Building ours
- **WHEN** someone runs the build script for our program
- **THEN** Microsoft's assembler and linker run in the emulator, and make the same bytes as the committed program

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
