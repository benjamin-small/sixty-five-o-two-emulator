# web-page Specification

## Purpose

Defines the web page where people play C64 and NES programs, and watch and hear the machine run them. `web-pc` adds what is different for DOS programs.

## Requirements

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

### Requirement: Controls that fit the program
The page SHALL start each bundled program with the controls that program is meant for. People SHALL still be able to change them.

#### Scenario: Opening BASIC
- **WHEN** someone chooses BASIC, or opens a link to it, and types with the screen focused
- **THEN** the letters appear on the C64's screen, including W, A, S, D and Space

#### Scenario: Back to a game
- **WHEN** they then choose Pellet Eater
- **THEN** the arrow keys and Space work as a joystick

### Requirement: Typing on a touch screen
When keys act as the C64 keyboard, a touch screen SHALL offer a way to type with the device's own keyboard, and buttons for Run/Stop and the cursor keys.

#### Scenario: A program on a phone
- **WHEN** someone on a phone opens BASIC, brings up the keyboard and types `PRINT 2+2` and Return
- **THEN** every character arrives in order, and the answer is visible above the keyboard

#### Scenario: Stopping on a phone
- **WHEN** a program is running and they touch Run/Stop
- **THEN** the program stops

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

### Requirement: Sound when asked for
The page SHALL be silent until someone turns sound on with a button beside those that pause and restart. It SHALL offer that only for a computer with sound. Changing the game or the view SHALL keep the choice, and opening the page again SHALL NOT.

#### Scenario: First visit
- **WHEN** someone opens the page and plays without touching the button
- **THEN** nothing is heard

#### Scenario: Turning it on
- **WHEN** someone clicks **Sound off** while Night Train runs
- **THEN** the button says **Sound on** and the train is heard

#### Scenario: No sound to be had
- **WHEN** the browser can't play sound
- **THEN** the button says so and the game goes on

### Requirement: Sound follows the machine
Below real speed the sound SHALL be lower by as much, down to a tenth of it, and silent below that. Pausing, a breakpoint and hiding the page SHALL silence it without a click, and steps SHALL make no sound.

#### Scenario: Half speed
- **WHEN** someone sets half of real speed during a note
- **THEN** the note is heard an octave lower

#### Scenario: Pausing during a note
- **WHEN** the machine pauses during a note
- **THEN** the note fades at once and doesn't hang

#### Scenario: Slower computer
- **WHEN** the browser is slowed four times and an NES plays for ten seconds in any view
- **THEN** the sound has no gaps, and the NES keeps within 2% of real speed

### Requirement: Sound panel
In Split and Inside, the page SHALL show each voice's wave as it plays, with its note and volume where there is room, and the latest writes in words with the routine that made them. It SHALL work with sound off. People SHALL be able to mute a voice, hear one alone, and go to the code behind a write. A write made by hand SHALL say so.

#### Scenario: Which routine did that
- **WHEN** someone pauses as a sound begins, and chooses the write that began it
- **THEN** the code panel shows the instruction that made it

#### Scenario: Hearing one voice
- **WHEN** someone chooses **Only this** beside the triangle
- **THEN** only the triangle is heard, and every wave is still drawn

### Requirement: Saying what won't work
The page SHALL NOT warn about sprites, bitmap graphics or sound. Where people open a file, it SHALL say that programs that load from a disk or were made for American C64s may not work.

#### Scenario: A program with everything
- **WHEN** someone loads a program that uses sprites and plays a note
- **THEN** the sprites show, the note is heard if sound is on, and the page says nothing is missing

### Requirement: Real speed with every sprite
The C64 SHALL keep real speed with all eight sprites on almost every line over a bitmap.

#### Scenario: Slower computer
- **WHEN** such a program runs for ten seconds in any view with the browser slowed four times
- **THEN** the C64 has run within 2% of ten seconds' worth of cycles

### Requirement: Seeing the C64's sound
In Split and Inside, the Sound panel SHALL show for a C64 what it shows for an NES, and also how each note rises and fades with where it is now, and what the filter takes away. Its buttons SHALL stay in place while the words change.

#### Scenario: Watching a note fade
- **WHEN** someone slows the C64 down as a note dies away
- **THEN** a dot moves along the end of its curve until it reaches the bottom

#### Scenario: A voice in the filter
- **WHEN** a program sends the first voice through the filter
- **THEN** the panel shows which pitches get through, and says that the first voice goes through it

### Requirement: The C64 keeps up with sound on
The C64 SHALL keep real speed with sound on.

#### Scenario: Slower computer
- **WHEN** the browser is slowed four times and a C64 plays three voices through the filter for ten seconds in any view
- **THEN** the sound has no gaps, and the C64 keeps within 2% of real speed
