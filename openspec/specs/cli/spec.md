# cli Specification

## Purpose

Lets people and scripts run, trace, disassemble and debug 6502, C64, NES and DOS programs from a terminal on macOS, Windows and Linux.

## Requirements

### Requirement: Load programs
The tool SHALL load `.prg` files at the address in their first two bytes, and any other file at an address the user can choose, defaulting to `$0600`. Problems SHALL be reported as a readable message with a non-zero exit code.

#### Scenario: Missing file
- **WHEN** the named file does not exist
- **THEN** the tool prints which file could not be read and exits with a non-zero code

#### Scenario: Program too large
- **WHEN** a file would run past `$FFFF`
- **THEN** the tool refuses to load it and says why

### Requirement: Run a program
`emu6502 run` SHALL run until BRK, a jam, an endless jump to itself, a chosen address, or a cycle limit, then report why it stopped and the final registers.

#### Scenario: Program ends with BRK
- **WHEN** a program reaches BRK
- **THEN** the tool reports BRK as the reason and prints the registers

### Requirement: Trace a program
`emu6502 trace` SHALL print each instruction with the registers before it runs, or each clock cycle with its bus access.

#### Scenario: Cycle trace
- **WHEN** a program is traced by cycle
- **THEN** each line shows the cycle number, address, value, direction and stage

### Requirement: Disassemble a program
`emu6502 disasm` SHALL print a listing of the loaded file.

#### Scenario: Listing
- **WHEN** a file holding `A2 00 E8` is disassembled at `$0600`
- **THEN** the listing shows `LDX #$00` at `$0600` and `INX` at `$0602`

### Requirement: Debug a program
`emu6502 debug` SHALL offer a prompt that steps by instruction or cycle, runs to breakpoints, and shows or changes registers, flags and memory. It SHALL accept commands from a pipe.

#### Scenario: Changing a register
- **WHEN** the user sets A to `42` and steps an instruction that stores A
- **THEN** memory holds `$42`

#### Scenario: Unknown command
- **WHEN** the user types something the prompt does not know
- **THEN** it says so, suggests `help`, and keeps running

### Requirement: Output for scripts
`run`, `trace` and `disasm` SHALL offer documented JSON output.

#### Scenario: JSON run result
- **WHEN** a program is run with JSON output
- **THEN** the output is one JSON object holding the stop reason, cycle count and registers

### Requirement: Choose a machine
`run`, `trace` and `debug` SHALL run a program on the flat machine by default, or on the C64 when asked. On the C64, users SHALL be able to supply their own system ROM files.

#### Scenario: Debugging a C64 program
- **WHEN** the user runs `emu6502 debug game.prg --machine c64`
- **THEN** the program is loaded as a C64 program and the prompt stops at its first instruction

#### Scenario: Wrong ROM size
- **WHEN** a supplied ROM file is not the size the C64 needs
- **THEN** the tool says which file, what size it has and what size is needed, and exits with a non-zero code

### Requirement: Show the screen
`emu6502 screen` SHALL run a C64 program for a chosen number of frames, then print the screen's text or save the picture as a PNG.

#### Scenario: Saving a picture
- **WHEN** the user runs `emu6502 screen game.prg --frames 300 --png game.png`
- **THEN** `game.png` holds the picture as it was after 300 frames

#### Scenario: Printing text
- **WHEN** no PNG is asked for
- **THEN** the 25 rows of 40 characters are printed as plain text, or blank rows if the program has switched the screen off or shows a bitmap

### Requirement: The same debugger as the page
`emu6502 debug` SHALL offer breakpoints for running, reading, writing and changing, with conditions; stepping over, out and back; and the calls that led here. A command that both have SHALL have the same name and do the same in the web page's console.

#### Scenario: Pausing for a condition
- **WHEN** someone types `break 0610 if x = 3` and then `continue`
- **THEN** it stops at `$0610` with X at 3

#### Scenario: Stepping over
- **WHEN** the next instruction is a `JSR` and someone types `over`
- **THEN** it stops at the instruction after it

### Requirement: NES programs
Every command that runs a program SHALL accept `.nes` files, and use an NES for them without being told.

#### Scenario: A picture
- **WHEN** someone runs `emu6502 screen game.nes --png picture.png`
- **THEN** the file shows what the NES drew

### Requirement: Looking at a cartridge
`emu6502 cartridge` SHALL describe a `.nes` file: its board, its chips, and what is in view when it starts. The debugger's `banks` SHALL show what is in view now and the latest switches.

#### Scenario: For scripts
- **WHEN** someone adds `--json`
- **THEN** the same facts come as one JSON object

### Requirement: Saving sound
`emu6502 sound` SHALL run a C64 or NES program for a chosen time and save what it plays as a WAV file, with a choice of rate and of voices to mute. For a machine without sound it SHALL say so and write nothing. It SHALL NOT write over the program it was given.

#### Scenario: Ten seconds
- **WHEN** someone runs `emu6502 sound game.nes --seconds 10 --wav out.wav`
- **THEN** the file plays for ten seconds in any music player

#### Scenario: A C64 program
- **WHEN** someone gives it a `.prg` file
- **THEN** it runs on the C64, and the file holds what it played

#### Scenario: Saving over the game
- **WHEN** someone gives the game's own file as the WAV file
- **THEN** it says so and fails, and the game is unchanged

### Requirement: Looking at voices
The debugger's `voices` SHALL show what each voice of a C64 or NES is playing and the latest writes to the sound chip, with the routine that made them where its name is known. On a C64 it SHALL also show the filter.

#### Scenario: Paused during a note
- **WHEN** someone pauses during a note and types `voices`
- **THEN** its pitch and volume are shown, and the write that started it is listed if it is among the latest

### Requirement: Screens that aren't text
When a C64 program shows a bitmap, `emu6502 screen` SHALL print blank rows where the bitmap is instead of making text out of its colors, and SHALL suggest `--png`.

#### Scenario: A bitmap picture
- **WHEN** someone runs `emu6502 screen picture.prg` and it shows a bitmap
- **THEN** 25 blank rows are printed, and standard error says that `--png` saves the picture

#### Scenario: A picture with words below
- **WHEN** a program shows a bitmap on the top half of its screen and text on the bottom half
- **THEN** the rows of the bitmap are blank, and the text is printed as usual

### Requirement: What the video chip did, from the command line
For a C64, `emu6502 debug` SHALL have `line`, which shows what the video chip did on each cycle of the line and when the processor waited, and `sprites`, which lists each time a sprite is shown in the picture. `trace --cycles --json` SHALL give what the chip did on each cycle. For another machine, both commands SHALL say that they are about a C64.

#### Scenario: Paused on a line with sprites
- **WHEN** someone pauses a C64 at the end of a line with sprites and types `line`
- **THEN** it lists the cycles on which each was read, and those on which the processor waited

#### Scenario: Another machine
- **WHEN** someone types `sprites` while debugging an NES game
- **THEN** it says that this is about the C64's video chip

### Requirement: Reading a program in debug
`emu6502 debug` SHALL be able to say what the next instruction will do, what uses an address, how a routine branches, and which line of source an instruction came from if it is running a program we wrote. People SHALL be able to name addresses, write comments, and load both from a file that the web page saved.

#### Scenario: Names from the page
- **WHEN** someone saves their names on the page and starts `emu6502 debug` with that file
- **THEN** the listing uses them, and `break` takes them in place of an address

#### Scenario: A file with a mistake
- **WHEN** a line in that file can't be read
- **THEN** the command says which line and why, and doesn't start

### Requirement: Explain in a terminal
`emu6502 explain` SHALL print the entry for a name or an address, with an instruction's bytes, cycles and flags, and with `--json` as data. If nothing has that name, it SHALL suggest entries that mention it and fail. `emu6502 debug` SHALL have the same command, and say what is so in its machine.

#### Scenario: An instruction
- **WHEN** someone runs `emu6502 explain lda`
- **THEN** it prints what `LDA` does, and its bytes and cycles for each addressing mode

#### Scenario: Not a name
- **WHEN** someone runs `emu6502 explain carry`
- **THEN** it names the C flag among others, and exits with an error

### Requirement: DOS programs
`run`, `trace`, `disasm` and `debug` SHALL accept `.COM` and `.EXE` files, and run them on a PC without being told. Whatever follows `--` SHALL be the program's arguments.

#### Scenario: Sorting
- **WHEN** someone runs `emu6502 run SORT.EXE --input names.txt`
- **THEN** it prints the lines of that file in order, as DOS would

#### Scenario: For scripts
- **WHEN** someone adds `--json` to `run`
- **THEN** the result has the exit code, why it stopped, the registers, and what was printed

#### Scenario: Looking before reading
- **WHEN** something is piped to a program that asks DOS whether anything was typed before it reads
- **THEN** DOS says yes, as it does with `--input`

#### Scenario: Commands for the terminal
- **WHEN** a program prints an escape code, and `run` prints to a terminal
- **THEN** the terminal gets the picture that a PC's screen has for it, and not the code

### Requirement: A folder to work in
`--folder` SHALL give the program a copy of the files in a folder. `--save-changes` SHALL write the files that it made or changed into another folder, and SHALL NOT replace a file there.

#### Scenario: Without saving
- **WHEN** a program writes `HELLO.OBJ`, and `--save-changes` isn't given
- **THEN** no file is written, and the command says that `HELLO.OBJ` was made

#### Scenario: A link in the folder
- **WHEN** the folder has a link to a file somewhere else
- **THEN** the program doesn't get that file, and the command names the link

#### Scenario: A file is in the way
- **WHEN** the folder for the changes already has a `HELLO.OBJ`
- **THEN** the command says so and writes nothing

### Requirement: Watching requests
`trace` SHALL be able to print only what a program asks of DOS and the BIOS, with names.

#### Scenario: Which files does it open?
- **WHEN** someone runs `emu6502 trace MASM.EXE --requests`
- **THEN** each line names a request, such as opening a file, with the file's name and how it went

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
