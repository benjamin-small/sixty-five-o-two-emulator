# Spec Delta

## ADDED Requirements

### Requirement: Protected mode

A program SHALL be able to switch to protected mode and back. In it, segments SHALL come from the tables that the program set up, and the processor SHALL
make the checks that Intel's 386 manual gives for loading a segment, using it, and going to another.

#### Scenario: Memory above 1 MB
- **WHEN** a program sets up a segment that starts at 0 and is 4 GB large, switches, and writes at `200000`
- **THEN** the byte is at address `200000`

#### Scenario: Past the end
- **WHEN** a program reads at offset 100h of a segment that is 100h bytes large
- **THEN** interrupt 13 runs, with a code on its stack, and would return to that instruction

#### Scenario: Back to real mode
- **WHEN** a program switches back and asks DOS to print something
- **THEN** it is printed

### Requirement: Rings

The processor SHALL keep code in an outer ring from using inner segments, ports that it may not use, and instructions that only ring 0 may run. Interrupts and
calls through gates SHALL change to the inner ring's own stack, and returning SHALL change back.

#### Scenario: Stopping interrupts in ring 3
- **WHEN** a program in ring 3 runs `CLI`, and ring 0 hasn't allowed that
- **THEN** interrupt 13 runs in ring 0

### Requirement: Pages

With pages switched on, the processor SHALL find each address through the program's page tables, mark those that were used, and interrupt the program for a page that isn't there.

#### Scenario: A page that isn't there
- **WHEN** a program reads at `3F0123`, and that page is marked as missing
- **THEN** interrupt 14 runs, CR2 is `3F0123`, and the instruction runs again once the routine has added the page and returned

### Requirement: 32-bit code

Code and stacks SHALL use 32 bits by default where their segment says so.

#### Scenario: The same bytes
- **WHEN** the bytes `B8 78 56 34 12` run in a 32-bit segment
- **THEN** `EAX` is `12345678`, and they were one instruction

### Requirement: Tasks and virtual mode are named

A program that switches to another task or to virtual 8086 mode SHALL stop with a reason that says which.

#### Scenario: A jump to a task
- **WHEN** a program jumps to a selector that describes a task
- **THEN** it stops at the jump, and the reason names a switch of tasks

## REMOVED Requirements

### Requirement: Protected mode is named

**Reason**: Protected mode now runs.

**Migration**: `Stop::ProtectedMode` no longer exists. Switching tasks and virtual 8086 mode have reasons of their own.
