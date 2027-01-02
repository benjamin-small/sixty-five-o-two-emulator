# nes-cartridges Specification

## Purpose

Defines how cartridge files are read, how cartridge hardware changes what the processor and video chip can see, and how people can watch it.

## Requirements

### Requirement: Cartridge files
The library SHALL read `.nes` files in both the original and the 2.0 format. A file that is damaged or needs an unknown board SHALL be refused with a message that says why, and SHALL change nothing.

#### Scenario: Unknown board
- **WHEN** someone opens a file for a board that isn't emulated
- **THEN** they are told its number, and what was running goes on

### Requirement: Boards
The NROM, MMC1, UxROM, CNROM, MMC3 and AxROM boards SHALL work as the real ones do, including how each is told to switch.

#### Scenario: Five writes
- **WHEN** a program sends a bank number to MMC1 one bit at a time
- **THEN** nothing switches until the fifth, and then the new bank is there

#### Scenario: Counting lines
- **WHEN** a program asks MMC3 to interrupt after 40 lines
- **THEN** it does so at that line in every picture that shows something

### Requirement: What is where
An app SHALL be able to ask, at any moment, which chip, bank and byte is behind each window of addresses, for both the processor and the video chip.

#### Scenario: After a switch
- **WHEN** a program puts bank 3 at `$8000`
- **THEN** the window there says bank 3, and reading `$8000` gives that bank's first byte

### Requirement: What changed it
The cartridge SHALL remember its latest switches: when, which instruction, which window, and the bank before and after.

#### Scenario: Finding who switched
- **WHEN** someone pauses after entering a new region of Deep Roots
- **THEN** the latest switch names the bank it left, the bank it entered, and the instruction responsible

### Requirement: Memory that lasts
An app SHALL be able to take the contents of a cartridge's battery-backed memory and put them back later.

#### Scenario: Another day
- **WHEN** an app saves that memory, starts the cartridge afresh, and puts it back
- **THEN** the game finds what was saved

### Requirement: A board that switches everything at once
The GxROM board, mapper 66, SHALL work as the real one does: one write anywhere from `$8000` up chooses which 32 KB of the program and which 8 KB of the shapes are in view.

#### Scenario: One write
- **WHEN** a program on this board writes `$12` to `$8000`
- **THEN** the processor sees program bank 1, and the video chip sees bank 2 of the shapes

#### Scenario: Two games in one
- **WHEN** someone opens a cartridge file for mapper 66
- **THEN** it runs, and the Cartridge panel names the board and says what it does

### Requirement: More boards that choose banks
Cartridges for mappers 206, 11, 34 and 71 SHALL work as the real ones do, and show up wherever boards do.

#### Scenario: A simpler MMC3
- **WHEN** someone opens a cartridge for mapper 206
- **THEN** it runs, and nothing says that it counts the picture's lines

#### Scenario: Two boards with one number
- **WHEN** someone opens a file for mapper 34 in the original format, with 32 KB of shapes
- **THEN** it is a NINA-001, and writing 3 to `$7FFE` puts bank 3 of the shapes in the left half and 3 in its memory

#### Scenario: Off and on
- **WHEN** someone restarts the console with a NINA-001 in it
- **THEN** it is still a NINA-001

#### Scenario: Picking a screen
- **WHEN** a program on mapper 71 writes to `$9000`
- **THEN** from then on one screen shows everywhere, and that write picks which

### Requirement: A picture that switches banks
On the MMC2 and MMC4 boards, mappers 9 and 10, the video chip reading certain shapes SHALL switch which bank it sees, after that read and before the next. Looking at the shapes without running the machine SHALL NOT switch anything.

#### Scenario: The shape that does it
- **WHEN** the video chip draws shape `$FD` from the right half
- **THEN** that shape comes from the bank that was showing, and the next one from the other bank

#### Scenario: One address or eight
- **WHEN** the video chip reads `$0FD9`
- **THEN** an MMC4 switches its left half, and an MMC2 doesn't

#### Scenario: Seeing both
- **WHEN** someone looks at the Cartridge panel with one of these boards
- **THEN** it shows both banks for each half, and which was picked last

#### Scenario: Who did it
- **WHEN** the picture has switched banks many times
- **THEN** the latest switches still list only those that an instruction made

### Requirement: Screens chosen one by one
On the TxSROM board, mapper 118, a program SHALL be able to choose which of the console's two screens shows in each of the four places. An app SHALL be able to ask which that is, on any board.

#### Scenario: Neither side by side nor one above the other
- **WHEN** a program chooses the first screen, the second, the second and the first
- **THEN** that is what the video chip draws, and what the page says

### Requirement: Shapes in ROM and in memory
On the TQROM board, mapper 119, a program SHALL be able to show shapes from ROM and from memory at the same time.

#### Scenario: Both at once
- **WHEN** a program puts a ROM bank in one window and a memory bank in the next
- **THEN** each window says which chip it shows, writing changes only the memory, and the Cartridge panel draws both chips
