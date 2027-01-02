# Spec Delta

## ADDED Requirements

### Requirement: Explaining what someone points at
The page SHALL explain instructions, what they work on, flags, registers, addresses, chip registers, banks and boards when the pointer rests on one. The explanation SHALL show the start of the entry and, while the machine is paused or slow enough to read, what is so at that moment. It SHALL NOT cover what it is about or leave the window, SHALL stay while the pointer is on either, and SHALL go away with Escape.

#### Scenario: An instruction
- **WHEN** a game is paused and someone rests on `STA patch,Y`
- **THEN** the page says what `STA` does, and which value it would store where if it ran now

#### Scenario: At full speed
- **WHEN** a game runs and someone rests on the Z flag
- **THEN** the page says what the flag is for, and shows no value

#### Scenario: Reading a long one
- **WHEN** someone moves the pointer from a flag into its explanation
- **THEN** it stays

#### Scenario: Panes that moved
- **WHEN** someone has moved the registers to another part of the window
- **THEN** pointing at a flag explains it there

### Requirement: Keeping an explanation open
Someone SHALL be able to open the whole entry, which SHALL stay until they close it, follow the machine as they step, and lead to other entries and back.

#### Scenario: Stepping with one open
- **WHEN** the entry for Z is open and someone steps until Z changes
- **THEN** the entry says so, and hasn't moved

### Requirement: Explanations without a mouse
Everything that explains itself to a pointer SHALL do so by keyboard and by touch, and SHALL be read out by a screen reader. `?` SHALL explain the chosen line or whatever has focus, and SHALL go to the game or the text box if one of those has it. Closing SHALL give focus back.

#### Scenario: In the code
- **WHEN** someone chooses a line with the arrow keys and presses `?`
- **THEN** its instruction is explained, and Escape returns to that line

#### Scenario: On a phone
- **WHEN** someone holds a finger on a flag
- **THEN** it is explained, and it isn't switched

### Requirement: Explanations can be turned off
Someone SHALL be able to turn off explanations for what they point at or move focus to, and the browser SHALL remember that. Asking with `?` SHALL still work.

#### Scenario: An expert
- **WHEN** someone turns them off, reloads, and rests on a flag
- **THEN** nothing shows until they ask

### Requirement: Looking something up
The page SHALL have a list of all entries that can be searched.

#### Scenario: Half a memory
- **WHEN** someone searches for "carry"
- **THEN** the C flag comes first, and `ADC` is among the others

#### Scenario: An address
- **WHEN** a C64 is paused and someone searches for `$0400` and opens the first entry
- **THEN** it is about screen memory, and says what the byte at 0400 holds
