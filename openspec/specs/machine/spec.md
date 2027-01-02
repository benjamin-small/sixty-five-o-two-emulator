# machine Specification

## Purpose

Gives apps one way to run, inspect, edit and record a whole emulated machine, whatever hardware it models.

## Requirements

### Requirement: Run control
A machine SHALL run by one cycle, by one instruction, for a number of cycles, or until a condition the app supplies. Running until a condition SHALL also stop at a cycle limit or when the processor jams, and SHALL say which happened.

#### Scenario: Breakpoint
- **WHEN** an app runs until the program counter reaches `$0610` at the start of an instruction
- **THEN** the machine stops there before that instruction executes

#### Scenario: Cycle limit
- **WHEN** the condition never becomes true
- **THEN** the machine stops at the limit and reports that the limit was reached

### Requirement: Inspect and edit memory
A machine SHALL let apps read and change any memory address without the side effects of a real bus access, and SHALL separately offer access that includes them.

#### Scenario: Looking changes nothing
- **WHEN** an app inspects all 65,536 addresses
- **THEN** the machine's state is identical before and after

#### Scenario: Editing code while it runs
- **WHEN** an app changes an instruction's bytes in memory before it is fetched
- **THEN** the changed instruction executes

### Requirement: Activity recording
A machine SHALL count reads, writes and opcode fetches for each address and keep the most recent bus cycles in order. Apps SHALL be able to clear, resize or switch off recording.

#### Scenario: Counting a loop
- **WHEN** a loop writes address `$0200` ten times
- **THEN** the write count for `$0200` is 10

#### Scenario: Recording off
- **WHEN** recording is off
- **THEN** counts do not change and the program behaves identically

### Requirement: Snapshots
A machine SHALL save and restore its complete state, and running again from a restored state SHALL give identical results.

#### Scenario: Replay
- **WHEN** a machine is saved, run for 1,000 cycles, restored, and run for 1,000 cycles again
- **THEN** both runs end in the same state

### Requirement: Named memory areas
A machine SHALL describe its memory as named areas so apps can label addresses without knowing the hardware.

#### Scenario: Stack address
- **WHEN** an app looks up `$01F0` on the flat machine
- **THEN** the area is named "Stack"

### Requirement: Screen
A machine with a screen SHALL give apps its current picture as a width, a height and one color number per pixel, along with the red, green and blue values of each color. A machine without one SHALL say so.

#### Scenario: Machine with a screen
- **WHEN** an app asks the C64 for its screen
- **THEN** it gets 384 by 272 color numbers and 16 colors

#### Scenario: Machine without a screen
- **WHEN** an app asks the flat machine for its screen
- **THEN** it is told there is none

### Requirement: Run one frame
A machine with a screen SHALL be able to run until it finishes drawing the current frame, stopping early if the app's condition becomes true or the processor jams.

#### Scenario: One frame at a time
- **WHEN** an app runs one frame twice in a row on the C64
- **THEN** the second takes exactly 19,656 cycles
