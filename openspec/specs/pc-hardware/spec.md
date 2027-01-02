# pc-hardware Specification

## Purpose

The parts of a PC that interrupt a program: its keyboard, its timer, and the chip that decides which of them is
heard first.

## Requirements

### Requirement: Keys go down and up

An app SHALL be able to press and release each key of a PC's keyboard. The program SHALL be interrupted for
both, and find the key's number where a real keyboard leaves it. Unless the program handles that itself, the key SHALL
also be there for the BIOS and DOS to read as a character.

#### Scenario: Two keys at once
- **WHEN** a game with its own keyboard routine runs, and the left arrow and the space bar are both held
- **THEN** it is told of both, and of each release

#### Scenario: Typing
- **WHEN** Shift and `A` are pressed while a program waits for a character from DOS
- **THEN** it gets `A`

#### Scenario: Nobody reads
- **WHEN** more keys are pressed than the BIOS has room for
- **THEN** the extra ones are dropped, as on a real PC, and nothing else is lost

### Requirement: A timer

The PC SHALL have a timer that interrupts 18.2 times in each second of its time, or as often as the program asks. Time
SHALL come only from the instructions that ran.

#### Scenario: A faster timer
- **WHEN** a program sets the timer to 100 times a second and counts for a second of the PC's time
- **THEN** it counts 100, give or take one

#### Scenario: The same again
- **WHEN** a game is run twice with the same keys pressed at the same ticks
- **THEN** both end with the same memory and the same picture

### Requirement: Interrupts wait their turn

An interrupt SHALL wait while the program has them switched off, has masked that one, or hasn't finished with one
that matters as much or more.

#### Scenario: Switched off
- **WHEN** the timer is due while a program has interrupts off
- **THEN** it comes as soon as the program allows it, and only once

### Requirement: Waiting costs nothing

A program that stops the processor until the next interrupt, or asks the BIOS to wait for a key, SHALL go on when that
comes. Until then the PC's time SHALL still pass.

#### Scenario: Until the next interrupt
- **WHEN** a program halts the processor with interrupts on
- **THEN** it goes on after the next timer interrupt

#### Scenario: Never
- **WHEN** a program halts the processor with interrupts off
- **THEN** the PC stops, and says that nothing can wake it

### Requirement: Ports that nothing answers

Reading a port with nothing behind it SHALL give FFh, as on a real PC. An app SHALL be able to see which
ports a program tried.

#### Scenario: Looking for a sound card
- **WHEN** a game looks for a sound card at port 388h
- **THEN** it finds none and goes on, and the list of tried ports has 388h
