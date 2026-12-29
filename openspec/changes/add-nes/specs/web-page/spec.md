# Spec Delta

## ADDED Requirements

### Requirement: Either computer
The page SHALL run programs for the C64 and the NES, chosen from one list, in all three views. Links SHALL work for both. What only one of them has SHALL not be shown for the other.

#### Scenario: Changing computers
- **WHEN** someone playing Turnip Patrol chooses Deep Roots
- **THEN** the NES starts, with its own controls, and every panel shows it

### Requirement: Cartridge panel
In Split and Inside, the page SHALL show the cartridge's chips divided into banks, which bank is in each window, and the latest switches with the routine that made them. A switch SHALL be visible as it happens. Choosing a bank or switch SHALL go to it.

#### Scenario: Walking into a new region
- **WHEN** someone watches the Cartridge panel while entering a new region of Deep Roots
- **THEN** the window moves to that region's bank, and the switch is listed

### Requirement: Tiles panel
The page SHALL show the shapes the video chip can see now, in the program's own colors.

#### Scenario: New shapes
- **WHEN** a program puts other shapes in view
- **THEN** the panel shows those

### Requirement: Playing by key and touch
The controller SHALL work from a keyboard and from buttons on the screen, including A, B, Start and Select.

#### Scenario: On a phone
- **WHEN** someone holds a direction and presses A
- **THEN** the game gets both

### Requirement: People's own cartridges
People SHALL be able to open `.nes` files, which SHALL NOT leave their computer. Memory with a battery SHALL be kept in their browser and be there next time.

#### Scenario: A board we don't have
- **WHEN** someone opens a game with an unknown board
- **THEN** the page says so, names it, and what was running goes on
