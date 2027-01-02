# Spec Delta

## ADDED Requirements

### Requirement: Sprites panel
For a C64, Split and Inside SHALL show each of the eight sprites: its shape in its own colors, its place, where its shape comes from, whether it is behind the picture, what it is touching, and each time it was shown in the last picture. Choosing one SHALL outline it on the screen, and its address SHALL lead to that memory. Its place, color, size, order and whether it is on SHALL be changeable, which pauses. The console SHALL list the same with `sprites`.

#### Scenario: One sprite, two koi
- **WHEN** someone chooses a sprite that Koi Pond uses twice
- **THEN** both of its koi are outlined on the screen

#### Scenario: Moved by hand
- **WHEN** someone types a new x for a sprite, then runs to the next picture
- **THEN** the sprite is drawn there, unless the program has placed it again

#### Scenario: No sprites
- **WHEN** Turnip Patrol runs
- **THEN** the panel says that no sprites are on

### Requirement: Line panel
For a C64, Inside SHALL show the 63 cycles of the line being drawn: what the video chip reads in each half of each cycle, when the processor waits, and which cycle it is now. It SHALL describe the current or chosen cycle in words, and SHALL NOT rely on color alone. The console SHALL list the same with `line`.

#### Scenario: Watching a sprite take its time
- **WHEN** someone steps by cycle into the end of a line with sprites
- **THEN** the panel shows the processor start to wait, then each sprite being read

### Requirement: What the picture is made from
Chips SHALL say where a bitmap's dots and colors come from and how many sprites are on. Bus SHALL say what the processor is waiting for.

#### Scenario: A bitmap
- **WHEN** a program shows a bitmap from `$2000`
- **THEN** Chips says that its dots are read from there
