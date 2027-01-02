# Spec Delta

## ADDED Requirements

### Requirement: One window
Split and Inside SHALL fill the window with panes that meet edge to edge, with every control they have now at the top, and SHALL say at the bottom why the machine paused, what the video chip is drawing and how many cycles have run. Inside SHALL show code, registers, the stack, memory and the screen together without choosing a tab. Panes SHALL NOT change size when what they show changes.

#### Scenario: On a laptop
- **WHEN** someone opens Inside in a window 1280 wide and 800 high
- **THEN** all of those are in view, with nothing cut off at the side of the window

#### Scenario: Resuming
- **WHEN** someone resumes a paused game in Inside
- **THEN** no pane moves or changes size

### Requirement: A strip of all memory
Split and Inside SHALL show across the top what each part of memory holds, such as code, data, variables, the screen, chips and ROM, and where the processor and breakpoints are. Choosing a place in it SHALL show that place in the code. It SHALL have a key to its colors, and a description for screen readers.

#### Scenario: Finding the code
- **WHEN** Turnip Patrol runs and someone chooses the middle of the first stretch of code in the strip
- **THEN** the code shows that address

### Requirement: What happens next
While paused, Split and Inside SHALL say in words what the next instruction will do: what it reads or writes and where, what that changes, whether a branch will be taken, and how many cycles it takes. If an interrupt comes first, it SHALL say so. Running the instruction SHALL then do exactly that. Partway through an instruction, it SHALL say what the last clock cycle did.

#### Scenario: Reading from a list
- **WHEN** Turnip Patrol is paused at `LDY raider_spot,X` with X at 0 and 4 at that address
- **THEN** the page says it reads address 0049, finds 04, that Y becomes 04, and that it takes 4 cycles

#### Scenario: A branch
- **WHEN** the next instruction is `BCC` and the carry flag is 1
- **THEN** the page says that it carries on to the line below instead of jumping

#### Scenario: One cycle at a time
- **WHEN** someone runs the four cycles of `STA $DC00` one by one
- **THEN** the page says for each what was read or written, where, and why

### Requirement: Code that explains itself
In the code, each name SHALL have a line of its own that says what uses it. Jumps and branches SHALL have an arrow to where they go, if that is in view. Each line SHALL show how often it has run lately, and a note where something certain can be said, such as a number in decimal or a variable's value.

#### Scenario: A branch after a comparison
- **WHEN** `BCC` comes straight after `CMP`
- **THEN** its note says that it jumps if less

#### Scenario: A branch after something else
- **WHEN** `BCC` comes after `ADC`
- **THEN** its note says only which flag it looks at

### Requirement: Source beside the code
For a bundled program, Split and Inside SHALL show its source, with comments, at the line for the instruction shown in the code. Choosing a line in either SHALL show the same place in the other. Breakpoints SHALL show in both, and people SHALL be able to add one from either. Where memory no longer holds what the source made, the page SHALL say so. Where there is no source, it SHALL say that too, or give the room to the code.

#### Scenario: Stepping
- **WHEN** someone steps from one instruction to the next in Turnip Patrol
- **THEN** the source moves to the line that made that instruction

#### Scenario: A line that makes many instructions
- **WHEN** the processor is at an instruction that a macro made
- **THEN** the source shows the line that uses the macro

#### Scenario: Someone's own file
- **WHEN** someone opens a program of their own
- **THEN** the code has the room that the source would have, and nothing asks for source

### Requirement: What uses this
People SHALL be able to ask what uses any routine, variable or address, by mouse, touch or keyboard, and get a list of the instructions that call, jump to, read or write it. Choosing one SHALL show its line. The list SHALL say that uses through a pointer aren't in it, and offer to pause at them instead. Inside SHALL also list the variables that the current routine uses, with their values.

#### Scenario: Who changes this variable
- **WHEN** someone chooses `lives` in Pellet Eater and presses X
- **THEN** they see every instruction that names it, with those that write to it marked

### Requirement: The same thing everywhere
Pointing at or choosing a name or line SHALL mark it everywhere it shows in Split and Inside. This SHALL NOT depend on color alone or need a mouse.

#### Scenario: One name in five panes
- **WHEN** someone chooses `raider_spot` in the code
- **THEN** it is marked in the code, the source, the variables and memory

### Requirement: A graph of a routine
Split and Inside SHALL show any routine as blocks of instructions joined by lines, with "yes" and "no" told apart by more than color. No block SHALL cover another. The graph SHALL show where the processor is, have the same breakpoints as the code, and work by mouse, touch and keyboard. Going to another routine SHALL be shown as a way out, which people can follow.

#### Scenario: A choice of what to do
- **WHEN** someone opens the graph of `move_raider`
- **THEN** it shows five branches, with `dive`, `pull` and `climb` as ways out

#### Scenario: Back to the code
- **WHEN** someone chooses a line in the graph and presses Space
- **THEN** the code shows, with that line chosen

### Requirement: Names and comments of your own
People SHALL be able to name any address and write a comment on any line, in bundled programs and their own. These SHALL show wherever the address does, and still be there when the same file is opened again in that browser. People SHALL be able to save them to a text file, open one, and remove any of them. They SHALL NOT be sent anywhere.

#### Scenario: Working out someone else's program
- **WHEN** someone opens their own file, names an address `draw_player`, reloads the page and opens the file again
- **THEN** every instruction that calls it says `JSR draw_player`

#### Scenario: A name that is taken
- **WHEN** someone types a name that another address has
- **THEN** the page says where it is used, and keeps what they typed

### Requirement: Going back by key
With the code or graph focused, Escape SHALL go back to where the person was before their last jump, and once there is nowhere left, to the processor.

#### Scenario: A look at a routine
- **WHEN** someone follows `JSR take_turnip` with Enter and presses Escape twice
- **THEN** the first shows the `JSR` again, and the second shows the processor
