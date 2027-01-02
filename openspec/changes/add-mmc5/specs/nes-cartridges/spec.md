# Spec Delta

## ADDED Requirements

### Requirement: The MMC5's banks
Cartridges for mapper 5 SHALL run, with every size of bank that the chip has. Banks SHALL be numbered in pieces of 8 KB for the program and 1 KB for shapes, whatever size is in use.

#### Scenario: Changing the size
- **WHEN** a program goes from two pieces of 16 KB to four of 8 KB, and the same bytes stay in view
- **THEN** every window has the same bank number as before, and a breakpoint for one bank still stops there

#### Scenario: Memory among the program
- **WHEN** a program puts cartridge memory at `$8000`
- **THEN** that window says that it shows program RAM, and writing there changes it, unless the program has protected it

#### Scenario: Protected memory
- **WHEN** a program has not written 2 to `$5102` and 1 to `$5103`
- **THEN** writing to cartridge memory changes nothing

#### Scenario: A file that doesn't say
- **WHEN** someone opens a cartridge for mapper 5 in the original format
- **THEN** it has 64 KB of memory

### Requirement: Shapes for sprites and for the background
On the MMC5, while sprites are 16 lines tall, sprites and the background SHALL each have their own banks of shapes. An app SHALL be able to ask what each sees, on any board.

#### Scenario: Two sets
- **WHEN** sprites are tall, and a program has chosen bank 3 for sprites and bank 8 for the background
- **THEN** each is drawn with its own, and an app gets a different answer for each

#### Scenario: Other boards
- **WHEN** an app asks the same of an MMC3
- **THEN** both answers are the same

### Requirement: Screens from the chip
The MMC5 SHALL be able to show its own 1 KB of memory as a screen, or one tile everywhere, in any of the four places. An app SHALL be able to tell these from the console's screens.

#### Scenario: Filling
- **WHEN** a program chooses tile 37, colors 3 and fill mode for a place
- **THEN** that whole screen is tile 37 in those colors, and no memory has changed

#### Scenario: Code in the chip
- **WHEN** a program copies a routine to `$5C00` and calls it
- **THEN** it runs, and the debugger shows its code

### Requirement: Knowing the line
The MMC5 SHALL work out which line is being drawn from what the video chip reads, and interrupt the processor at the line a program asks for. Looking at the machine SHALL NOT disturb the count.

#### Scenario: A line
- **WHEN** a program asks for an interrupt at line 40
- **THEN** it comes as line 40 begins to be drawn, in every picture that shows something, even if the program never moves the video chip's address

#### Scenario: No such line
- **WHEN** a program asks for line 0, or for 240 or more
- **THEN** no interrupt comes

#### Scenario: Between pictures
- **WHEN** a program reads `$5204` after the last line, or after it has switched the picture off
- **THEN** it learns that no picture is being drawn

### Requirement: Multiplying
A program SHALL get the product of any two bytes that it writes to `$5205` and `$5206` by reading the same two addresses.

#### Scenario: A product
- **WHEN** a program writes 200 and 100
- **THEN** it reads `$20` and `$4E`, which is 20,000

### Requirement: Each tile by itself
On the MMC5, a program SHALL be able to give each tile of the background its own set of colors and its own bank of shapes.

#### Scenario: Neighbors
- **WHEN** four tiles that touch have different colors and banks in the chip's memory
- **THEN** each is drawn in its own, and sprites are as they would be without this

### Requirement: A split screen
On the MMC5, a program SHALL be able to have the columns on one side of the picture come from the chip's own memory, with their own scrolling and shapes.

#### Scenario: One side scrolls
- **WHEN** a program splits the screen at column 10 and moves that part 100 lines
- **THEN** columns 0 to 9 show the chip's memory from the row with line 100 on, and the rest stays as it was

#### Scenario: Lines within a tile
- **WHEN** the lowest three bits of the split's scrolling differ from the video chip's own
- **THEN** each tile is drawn from the line that the video chip asks for, as on Nintendo's boards
