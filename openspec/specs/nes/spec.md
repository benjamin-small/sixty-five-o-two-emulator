# nes Specification

## Purpose

Defines the emulated Nintendo Entertainment System: its memory, controllers and timing, as seen by programs and by apps that use the library.

## Requirements

### Requirement: A machine like the others
The library SHALL provide an American NES that runs one clock cycle at a time, with every part readable and changeable between cycles. It SHALL work with the same debugger, history and activity record as the other machines.

#### Scenario: Step and change
- **WHEN** an app stops the NES partway through a picture, changes a register and a byte of memory, and carries on
- **THEN** the program goes on from the changed state

#### Scenario: Going back
- **WHEN** an app runs for five seconds and goes back 100 instructions
- **THEN** every register, chip and byte is as it was then

### Requirement: The NES's processor
The processor SHALL match the chip in the NES on every bus cycle, including that decimal sums are not available.

#### Scenario: Decimal flag set
- **WHEN** a program sets the decimal flag and adds 09 and 01
- **THEN** the result is 0A

### Requirement: Memory
The console's 2 KB of memory SHALL repeat up to `$1FFF`, and the video chip's registers up to `$3FFF`. Reading where nothing answers SHALL give what was last on the bus. Looking with `peek` SHALL change nothing.

#### Scenario: Looking at a register that reading would change
- **WHEN** an app peeks at `$2002` while the picture's end is marked there
- **THEN** the mark is still there for the program

### Requirement: Controllers
Two controllers SHALL be read one button at a time, in the real order. Apps SHALL be able to hold any buttons.

#### Scenario: Reading Start
- **WHEN** an app holds Start and a program reads the first controller eight times
- **THEN** only the fourth read says that a button is down

### Requirement: Copying sprites
Writing a page number to `$4014` SHALL copy those 256 bytes to the video chip and pause the processor for 513 or 514 cycles. The bus cycles SHALL show the copying.

#### Scenario: Pausing
- **WHEN** a program starts a copy
- **THEN** its next instruction begins 513 or 514 cycles later

### Requirement: Sound chip timing
The sound chip SHALL count its notes' lengths and interrupt as the real one does, whether or not anyone is listening.

#### Scenario: Waiting on a note
- **WHEN** a program plays a note and waits for `$4015` to say it is over
- **THEN** that happens after the right time

#### Scenario: Nothing missing
- **WHEN** a program plays a note
- **THEN** the machine doesn't report sound as missing
