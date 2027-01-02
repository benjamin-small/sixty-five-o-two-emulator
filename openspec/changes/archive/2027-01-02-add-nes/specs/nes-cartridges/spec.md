# Spec Delta

## Purpose

Defines how cartridge files are read, how cartridge hardware changes what the processor and video chip can see, and how people can watch it.

## ADDED Requirements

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
