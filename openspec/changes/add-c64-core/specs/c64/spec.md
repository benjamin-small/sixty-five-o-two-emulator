# Spec Delta

## Purpose

Defines the emulated Commodore 64 apart from its picture: what the processor sees in memory, the timers, the keyboard and joysticks, and how programs start.

## ADDED Requirements

### Requirement: Memory banking
The C64 SHALL show the processor RAM, ROM or chip registers in each area according to the banking bits at `$0000` and `$0001`. Writes to an area showing ROM SHALL reach the RAM underneath.

#### Scenario: RAM under the system ROM
- **WHEN** a program writes `$42` to `$E000` with the ROM visible, then switches the ROM out
- **THEN** reading `$E000` gives the ROM's byte before the switch and `$42` after it

### Requirement: Timers
Both timer chips SHALL count clock cycles, or the other timer's underflows, reload or stop as programmed, and interrupt the processor when enabled. The first SHALL drive IRQ and the second NMI.

#### Scenario: Regular interrupt
- **WHEN** a program sets the first chip's timer A to 9,999 and enables its interrupt
- **THEN** the processor receives an IRQ every 10,000 cycles for as long as the program acknowledges each one

#### Scenario: Public timer tests
- **WHEN** the timer programs from Wolfgang Lorenz's test suite run
- **THEN** each passes unless `docs/testing.md` lists it as an exclusion with a reason

### Requirement: Keyboard and joysticks
Apps SHALL be able to press and release any C64 key and move either joystick. Programs SHALL see them through the same registers as on a real C64. RESTORE SHALL trigger an NMI.

#### Scenario: Reading a key
- **WHEN** an app presses A and a program scans the keyboard
- **THEN** the program finds the A key's row and column active, and no others

#### Scenario: Joystick
- **WHEN** an app pushes joystick 2 left
- **THEN** bit 2 of `$DC00` reads as 0

### Requirement: Start-up
With the bundled system ROMs, the C64 SHALL start up to a prompt and accept typing. It SHALL also run with no ROMs, or with ROMs the app supplies.

#### Scenario: Reaching the prompt
- **WHEN** the C64 starts with the bundled ROMs and runs for 5 seconds of emulated time
- **THEN** the screen shows a prompt, and keys pressed afterwards appear on it

### Requirement: Loading C64 programs
The C64 SHALL load a `.prg` at the address in its first two bytes and start it. If the program loads at `$0801` and begins with a BASIC line holding `SYS` and an address, it SHALL start there; otherwise it SHALL start where it was loaded, with any ROM or chips that hide that address switched out.

#### Scenario: Program with a BASIC line
- **WHEN** a program loads at `$0801` with the line `10 SYS 2064`
- **THEN** it starts running at `$0810`

#### Scenario: Program under a ROM
- **WHEN** a program without a BASIC line loads at `$A000`
- **THEN** the processor runs the program and not the BASIC ROM

### Requirement: Report unsupported hardware
The C64 SHALL record when a program uses sprites, bitmap graphics or sound, which this version does not emulate, and let apps read that record.

#### Scenario: Program using sprites
- **WHEN** a program turns on a sprite
- **THEN** the program keeps running and the record says sprites were used

### Requirement: Open chips
Every chip register and internal counter SHALL be readable and changeable between cycles without side effects.

#### Scenario: Looking at a timer interrupt
- **WHEN** an app inspects `$DC0D` while a timer interrupt is waiting
- **THEN** the interrupt is still waiting afterwards, although a program reading `$DC0D` would clear it
