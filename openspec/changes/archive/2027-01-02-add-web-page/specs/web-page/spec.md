# Spec Delta

## Purpose

Defines the web page where people play C64 programs and watch the processor run them.

## ADDED Requirements

### Requirement: Opens on a running game
The page SHALL open with Turnip Patrol playing itself at real speed in the Play view, with live registers, flags and memory beside it, and no click needed.

#### Scenario: First visit
- **WHEN** someone opens the page
- **THEN** the game is moving within two seconds on a typical home connection, and the registers are changing

#### Scenario: Starting to play
- **WHEN** they press Space without clicking anything first
- **THEN** a real game starts, and the arrow keys and WASD move the mole

### Requirement: Real speed
At its fastest setting the C64 SHALL run at the speed of a real one whatever the screen's refresh rate. After the page has been hidden, it SHALL carry on from where it was without rushing.

#### Scenario: Slower computer
- **WHEN** the browser is slowed four times and the page runs for ten seconds in any view
- **THEN** the C64 has run within 2% of ten seconds' worth of cycles

### Requirement: Three views
The page SHALL offer Play, Split and Inside views of the same machine. Switching SHALL NOT pause, restart or change it. The address SHALL record the view and the bundled program, and opening such an address SHALL restore them.

#### Scenario: Switching mid-game
- **WHEN** someone switches from Play to Inside during a game
- **THEN** the game carries on with the same score, now in a smaller screen

#### Scenario: Shared link
- **WHEN** someone opens an address ending `#view=inside&program=pellet-eater`
- **THEN** the page opens in the Inside view with Pellet Eater running

### Requirement: Speed and stepping
People SHALL be able to set any speed from one cycle a second to real time, pause, and step by one cycle, instruction or frame. Below real speed, the screen SHALL show the picture as it is drawn, with the drawing position marked.

#### Scenario: One cycle at a time
- **WHEN** the machine is paused and someone steps one cycle
- **THEN** one cycle runs, and the page shows its address, value, direction and purpose

### Requirement: Watching the processor
Across the views, the page SHALL show the registers and flags; the code around the current instruction with routine names where known; which routines use the most time; all of memory with recent reads, writes and running code told apart; the bytes at a chosen address; recent bus cycles; and the stack.

#### Scenario: Finding where time goes
- **WHEN** Pellet Eater runs in the Split view
- **THEN** its busiest routines are listed by name with their share of the time

#### Scenario: Paused partway through an instruction
- **WHEN** the machine is paused after the first cycle of a three-byte instruction
- **THEN** the code panel marks that instruction, not the bytes in the middle of it

### Requirement: Changing things
While the machine is paused, people SHALL be able to change any register, flag or byte of memory, and run on from there. Starting an edit while it is running SHALL pause it.

#### Scenario: Changing a register
- **WHEN** someone pauses, changes X to 10 and steps an instruction that uses X
- **THEN** the instruction uses 10

#### Scenario: Mistyped value
- **WHEN** someone types `XYZ` for a byte
- **THEN** nothing changes and the page says what it accepts

### Requirement: Choosing what runs
People SHALL be able to choose a bundled program, start the C64 at its prompt, or load a `.prg` file by choosing or dropping it. They SHALL also be able to supply their own system, BASIC and character ROM files. Files SHALL NOT be sent anywhere.

#### Scenario: Program that needs missing hardware
- **WHEN** a loaded program plays sound
- **THEN** it keeps running and the page says that sound isn't supported yet, but the rest should work

#### Scenario: Wrong file
- **WHEN** someone loads a file that can't be used
- **THEN** the page says why and the current program keeps running

#### Scenario: ROMs that belong together
- **WHEN** someone supplies a ROM that the C64 can't start with until another is supplied
- **THEN** the page says so and the current program keeps running, and both are used once the second arrives

### Requirement: Usable by keyboard, touch and with less motion
Every control SHALL work by keyboard and have a name for screen readers. The game SHALL receive keys only while its screen has focus, and Tab SHALL always move on. On a touch screen, the game SHALL have on-screen controls. When the system asks for reduced motion, panels SHALL update at most twice a second without fading. No large area SHALL flash more than three times a second.

#### Scenario: Typing while the page is busy
- **WHEN** someone types a line at the C64 prompt and the page stalls partway, or they type faster than a C64 can read
- **THEN** every character arrives, in order

#### Scenario: Leaving the game by keyboard
- **WHEN** the screen has focus and someone presses Tab
- **THEN** focus moves to the next control and further keys don't reach the game

#### Scenario: On a phone
- **WHEN** the page opens at 375 pixels wide
- **THEN** the screen fits, nothing scrolls sideways, and a game can be started and played by touch

### Requirement: Private and self-contained
The page SHALL load nothing from other sites and SHALL NOT track visitors. It SHALL credit the bundled software and link to its licenses and source.

#### Scenario: Watching the network
- **WHEN** someone uses every feature with the network recorded
- **THEN** every request goes to the page's own address
