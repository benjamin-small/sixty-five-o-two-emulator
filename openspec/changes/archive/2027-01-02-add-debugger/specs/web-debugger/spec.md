# Spec Delta

## Purpose

Defines what the web page's Split and Inside views offer someone who wants to pause a program for a reason, read all of its code, and find out how it got where it is.

## ADDED Requirements

### Requirement: Breakpoints beside the code
In Split and Inside, people SHALL be able to add and remove a breakpoint beside any line of code by mouse, touch or keyboard, and see which lines have one. Doing so SHALL NOT pause or restart the machine. When the machine pauses for a reason, the page SHALL say what it was in words and show the line.

#### Scenario: Clicking beside a line
- **WHEN** someone clicks beside the first line of `take_turnip` while Turnip Patrol runs
- **THEN** the line is marked, the game goes on, and it pauses there when a turnip is next pulled up

#### Scenario: By keyboard
- **WHEN** someone moves to a line in the code with the arrow keys and presses B
- **THEN** a breakpoint is added there, and a screen reader says so

### Requirement: A list of breakpoints
Split and Inside SHALL list every breakpoint, including those set in the console, with what it waits for, its condition, and how often it has paused the machine. People SHALL be able to add one by name or address, choose what it waits for, give it a condition, switch it off, go to its line, and remove it.

#### Scenario: When a variable gets low
- **WHEN** someone adds a breakpoint for changes of `lives` with the condition `lives < 2`
- **THEN** Pellet Eater goes on when lives drop to 2, and pauses when they drop to 1

#### Scenario: A mistake
- **WHEN** someone types a name that doesn't exist
- **THEN** the page says so beside the box, and keeps what they typed

### Requirement: Steps for routines
Split and Inside SHALL offer to step over, step out and run to a chosen line, as well as the steps there are now. If one takes long enough to notice, the page SHALL say what it is waiting for, and Pause SHALL stop it.

#### Scenario: Over a drawing routine
- **WHEN** the machine is paused at a `JSR` and someone steps over it
- **THEN** it pauses at the next line, with the routine's work done

### Requirement: All of memory as code
Split and Inside SHALL let people scroll through all of memory, with instructions where there is code and bytes with characters where there is data. They SHALL be able to go to a name or an address, follow an instruction to the address it names, go back to where they were, and return to the processor. The list SHALL NOT move while someone is reading elsewhere in it.

#### Scenario: Reading ahead while it runs
- **WHEN** someone scrolls to another routine while a game runs
- **THEN** the list stays there until they ask for the processor or the machine pauses

#### Scenario: Data between routines
- **WHEN** someone scrolls to a game's pictures
- **THEN** they see rows of bytes, not made-up instructions

#### Scenario: The whole range
- **WHEN** someone scrolls to the end of the list
- **THEN** it shows address FFFF

### Requirement: Variables by name
Split and Inside SHALL list the running program's variables by name with their values, and let people search them, change them, and pause when one changes. For a program without names, people SHALL be able to add addresses to the list.

#### Scenario: Changing one
- **WHEN** someone changes `mole_x` while paused, then resumes
- **THEN** the mole is somewhere else

### Requirement: How it got here
Inside SHALL show the calls that led to the current instruction, the latest instructions that ran, and the raw stack. Choosing any of them SHALL show its line in the code.

#### Scenario: Who called this
- **WHEN** the machine pauses in `take_turnip`
- **THEN** the list shows it was called from `pull`, and choosing that shows the `JSR`

### Requirement: The chips in words
Inside SHALL show the state of the video chip and both timer chips in words, including the line being drawn, the colors, what the timers are counting, and which interrupts are allowed and waiting.

#### Scenario: A split screen
- **WHEN** Turnip Patrol is paused
- **THEN** the page says which line the video chip will interrupt at next

### Requirement: Stepping back on the page
Split and Inside SHALL offer to step back by one instruction while paused. The screen and every panel SHALL show that moment. When there is nothing further back, the button SHALL be unavailable and say why.

#### Scenario: One step too far
- **WHEN** someone steps past the instruction they wanted to see, then steps back
- **THEN** every panel and the screen show the machine before that instruction

### Requirement: Keys for the debugger
Pausing, resuming, and stepping over, in and out SHALL each have a key that works anywhere on the page, whatever has focus. None of them SHALL be a key that the C64 uses or that types a character. With the code focused, single letters SHALL do the same and more. Those that `emu6502 debug` has too SHALL mean the same there. The page SHALL list every key, and each button SHALL say its own.

#### Scenario: In the middle of a game
- **WHEN** someone playing Pellet Eater presses Ctrl and `\`
- **THEN** the machine pauses, the screen keeps the focus, and the same key resumes the game

#### Scenario: Typing a program
- **WHEN** someone types a line of BASIC with a semicolon and the letters S, C and O
- **THEN** the C64 gets all of it, and goes on running

### Requirement: Controls at the top
Every view SHALL have the controls for running and stepping above the screen, with both in view. On a phone they SHALL be under it, so that the game can be played without scrolling.

#### Scenario: Changing views
- **WHEN** someone goes from Play to Split
- **THEN** the controls are across the top in both

### Requirement: Room for everything
Every panel that Split and Inside have now SHALL still be there, in a tab if not in view. On a phone the panels SHALL stack, and everything SHALL work by touch.

#### Scenario: On a phone
- **WHEN** someone chooses a line of code by touch and presses "Pause here"
- **THEN** a breakpoint is added there
