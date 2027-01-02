# Spec Delta

## ADDED Requirements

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
