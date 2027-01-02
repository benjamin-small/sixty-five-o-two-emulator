# web-pc Specification

## Purpose

Playing DOS programs on the web page, and using its debugger on them.

## Requirements

### Requirement: Choosing a DOS program

The page SHALL offer the DOS programs that come with it, and open `.COM` and `.EXE` files that someone chooses or
drops on it. Files SHALL never leave the browser.

#### Scenario: A game with files of its own
- **WHEN** someone chooses a folder, or several files at once, with one program in it
- **THEN** that program starts, and finds the other files

#### Scenario: Several programs
- **WHEN** the files have more than one program
- **THEN** the page asks which to start

#### Scenario: Files that DOS can't have
- **WHEN** some of the files have names that DOS can't use, or are in folders inside the folder
- **THEN** the page says which ones it left out

#### Scenario: Files that DOS can't tell apart
- **WHEN** two of the files would have the same name in DOS
- **THEN** nothing starts, and the page names both

#### Scenario: A program that can't work yet
- **WHEN** someone opens a program for Windows, or one that needs a 32-bit PC
- **THEN** the page says what kind it is, and that it can't run it

### Requirement: Playing

A DOS program SHALL get the keyboard while its screen has the focus, at up to the speed someone chose. On a
touch screen the page SHALL offer keys to touch, and typing.

#### Scenario: Keys that browsers use
- **WHEN** a game has the focus and someone presses an arrow, Tab, Escape or a function key
- **THEN** the game gets it, unless the page's or browser's own shortcut needs it

#### Scenario: Leaving while a key is down
- **WHEN** the screen loses the focus while a key is held
- **THEN** the game is told that the key was released

#### Scenario: Pasting on a phone
- **WHEN** someone pastes more text than the PC's keyboard has room for, and the program reads it
- **THEN** the program gets all of it

#### Scenario: Keys after going back
- **WHEN** someone goes back to when a key was down, and then lets the program run on
- **THEN** it is told which keys are down now

#### Scenario: Waiting for a key
- **WHEN** a program waits for a key
- **THEN** the page shows that it is running, not that it has stopped

#### Scenario: The end
- **WHEN** a program ends, or asks for something that isn't there
- **THEN** its last screen stays, and the page says which it was, and offers to start it again

### Requirement: Real time

On the project's reference computer, each browser that the page is tested in SHALL run a DOS game at the
PC's default speed and 70 pictures a second, with panels showing.

#### Scenario: Slower computers
- **WHEN** a browser can't keep up
- **THEN** the game runs slower and evenly, and the page says how fast it is going

### Requirement: Changed files

The page SHALL list the program's files, mark those that it made or changed, and download any of them when asked.
It SHALL NOT throw away what a program saved and nobody has downloaded, unless someone agrees to that.

#### Scenario: A saved game
- **WHEN** a program writes `GAME.SAV`
- **THEN** it is in the list, marked as new, and can be downloaded

#### Scenario: Starting something else
- **WHEN** something else is about to start, and a program's file has anything new in it since it was downloaded
- **THEN** the page names the file and asks first, and the program waits for the answer

#### Scenario: Adding a file with the same name
- **WHEN** someone adds a file, and a program has saved something new in one with that name
- **THEN** the program's stays, and the page says to download it first

### Requirement: The PC's debugger

In Split and Inside a PC SHALL have the panels that mean something for it: registers, code, memory, stack, calls,
breakpoints, what happens next, what just ran, a map, and the state of its chips in words. They SHALL work and look as they
do for the other computers, with the same keys. Panels about hardware that a PC lacks SHALL NOT be shown.

#### Scenario: Addresses
- **WHEN** the code panel shows the instruction at offset 0100h of segment 0742h
- **THEN** it reads `0742:0100`, and going to `0742:0100` or to `$7520` leads there

#### Scenario: Changing a register
- **WHEN** someone changes `EAX` while the program is paused, and lets it run
- **THEN** it goes on with that value

#### Scenario: Stepping back
- **WHEN** someone steps back after the program drew something and wrote to a file
- **THEN** the registers, the picture and the file are as they were

#### Scenario: Back to the C64
- **WHEN** someone arranges panels while a PC runs, then opens a C64 game
- **THEN** the C64 has all of its panels

### Requirement: What it asked for

A panel SHALL list the latest things that the program asked of DOS and the BIOS, in words, with the instruction that
asked and how it went. The debugger SHALL be able to stop when it asks for one of them.

#### Scenario: Opening a file
- **WHEN** a game opens `LEVEL1.DAT` and it isn't there
- **THEN** the list says that it asked DOS to open `LEVEL1.DAT` and that there is no such file

#### Scenario: Stopping there
- **WHEN** someone chooses to stop at the next request like that one
- **THEN** the program pauses just before it asks again

### Requirement: The console knows a PC

The console's commands SHALL work on a PC where they mean something, and otherwise say that they don't.

#### Scenario: Memory
- **WHEN** someone types `mem a000:0000 16`
- **THEN** it prints the first 16 bytes of the screen's memory

#### Scenario: Something a PC doesn't have
- **WHEN** someone types `voices`
- **THEN** it says that the PC here has no sound yet

### Requirement: The first visit stays quick

The page SHALL download what a PC needs only once someone picks a DOS program.

#### Scenario: Opening the page
- **WHEN** someone opens the page and plays Turnip Patrol
- **THEN** nothing of the PC has been downloaded
