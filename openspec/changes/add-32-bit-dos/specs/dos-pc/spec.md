# Spec Delta

## ADDED Requirements

### Requirement: Programs that bring a DOS extender

The PC SHALL run a 32-bit DOS program with the extender that it brings, unchanged. The program's requests to DOS and the BIOS SHALL be done as for other programs.

#### Scenario: A 32-bit game
- **WHEN** the free first episode of *DOOM* runs with its files
- **THEN** it shows its title and plays its demo

#### Scenario: Another extender
- **WHEN** a 32-bit program runs with DOS/32A
- **THEN** it ends with the same text and code as in DOSBox

### Requirement: Memory above 1 MB

The PC SHALL have 16 MB of memory. Programs SHALL be able to ask the BIOS how much of it is above 1 MB, and switch address line 20.

#### Scenario: Asking
- **WHEN** a program asks with `INT 15h`, `AH` 88h
- **THEN** it is told of 15,360 KB

#### Scenario: Line 20 off
- **WHEN** a program writes to `100000` while line 20 is off
- **THEN** the byte at 0 changes, as on the first PCs

### Requirement: Looking for helpers and free interrupts

When a program asks whether another program is there to help it with memory, the PC SHALL say no, and the program SHALL go on. Interrupts that nothing uses SHALL all lead to the same address, as on a real PC.

#### Scenario: Asking for VCPI
- **WHEN** a program calls `INT 67h` with `AH` DEh
- **THEN** it is told that there is no such request, and goes on

#### Scenario: A free interrupt
- **WHEN** an extender looks for two interrupts with the same address, to take one of them
- **THEN** it finds them

### Requirement: Linear and physical addresses

An app SHALL be able to look at memory by the address that the program uses and by where it really is, and to find the second from the first.

#### Scenario: A page somewhere else
- **WHEN** a program's page tables lead `400000` to `250000`
- **THEN** looking at `400000` gives the byte that memory has at `250000`, and the app can ask where `400000` leads

## MODIFIED Requirements

### Requirement: Unknown requests stop

When a program asks DOS or the BIOS for something that isn't there, it SHALL stop, and the reason SHALL name the interrupt, the number of the request, and the address. Asking only whether something is there SHALL NOT stop it.

#### Scenario: Asking for more memory than a PC started with
- **WHEN** a program asks for memory with `INT 67h`, `AH` 43h, which belongs to a kind of memory card that ours lacks
- **THEN** it stops, and the reason names interrupt 67

#### Scenario: An interrupt that nothing uses
- **WHEN** a program calls `INT 60h`, and no program has put a routine there
- **THEN** it stops, and the reason names interrupt 60
