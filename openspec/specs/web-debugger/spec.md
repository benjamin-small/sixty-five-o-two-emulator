# web-debugger Specification

## Purpose

Defines what the web page's Split and Inside views offer someone who wants to pause a program for a reason, read all of its code, and find out how it got where it is.

## Requirements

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

### Requirement: Sprites panel
For a C64, Split and Inside SHALL show each of the eight sprites: its shape in its own colors, its place, where its shape comes from, whether it is behind the picture, what it is touching, and each time it was shown in the last picture. Choosing one SHALL outline it on the screen, and its address SHALL lead to that memory. Its place, color, size, order and whether it is on SHALL be changeable, which pauses. The console SHALL list the same with `sprites`.

#### Scenario: One sprite, two koi
- **WHEN** someone chooses a sprite that Koi Pond uses twice
- **THEN** both of its koi are outlined on the screen

#### Scenario: Moved by hand
- **WHEN** someone types a new x for a sprite, then runs to the next picture
- **THEN** the sprite is drawn there, unless the program has placed it again

#### Scenario: No sprites
- **WHEN** Turnip Patrol runs
- **THEN** the panel says that no sprites are on

### Requirement: Line panel
For a C64, Inside SHALL show the 63 cycles of the line being drawn: what the video chip reads in each half of each cycle, when the processor waits, and which cycle it is now. It SHALL describe the current or chosen cycle in words, and SHALL NOT rely on color alone. The console SHALL list the same with `line`.

#### Scenario: Watching a sprite take its time
- **WHEN** someone steps by cycle into the end of a line with sprites
- **THEN** the panel shows the processor start to wait, then each sprite being read

### Requirement: What the picture is made from
Chips SHALL say where a bitmap's dots and colors come from and how many sprites are on. Bus SHALL say what the processor is waiting for.

#### Scenario: A bitmap
- **WHEN** a program shows a bitmap from `$2000`
- **THEN** Chips says that its dots are read from there

### Requirement: Panes of any size
In Split and Inside, people SHALL be able to move every boundary that has panes on both sides that can change size, by mouse, touch and keyboard. A pane SHALL NOT become too small to show its title. A double click, or Enter, SHALL put a boundary back. Resizing SHALL NOT slow the machine or change it.

#### Scenario: More room for memory
- **WHEN** someone drags the boundary above Memory upwards while a game runs
- **THEN** Memory shows more rows, the panes above it get smaller, and the game keeps its speed

#### Scenario: By keyboard
- **WHEN** someone tabs to the boundary between Routines and Code and presses the right arrow key
- **THEN** Routines gets wider, and a screen reader says the new shares

#### Scenario: A change of mind
- **WHEN** someone presses Escape while dragging a boundary
- **THEN** every pane is as it was before

### Requirement: Folding panes
People SHALL be able to fold any pane to its title and open it again, and to have one pane fill the window until they end that. The room of a folded pane SHALL go to the panes beside it. Anything on the page that shows a panel SHALL open it, wherever it is.

#### Scenario: Folding what isn't needed
- **WHEN** someone double-clicks the title of Source
- **THEN** only a strip with its title is left, and Code gets its room

#### Scenario: A jump to a folded pane
- **WHEN** Memory is folded and someone chooses a variable's name
- **THEN** Memory opens at that variable

#### Scenario: Reading code in a small window
- **WHEN** someone has Code fill the window and asks what uses a line
- **THEN** all panes show again, with Uses open

### Requirement: Moving panes and tabs
People SHALL be able to move any panel into another pane's tabs, to another place among its own, or beside, above or below any pane or all of them. All of this SHALL work by mouse and with only a keyboard, and the page SHALL say what moved where. While dragging, it SHALL show where the pane would go. No panel SHALL ever be lost.

#### Scenario: The stack beside the code
- **WHEN** someone drags the Stack tab to the right edge of Code and lets go
- **THEN** Stack has a pane of its own there, and Calls has the pane that they shared

#### Scenario: Without a mouse
- **WHEN** someone opens the menu of Stack by keyboard and asks to move it to the right of Code
- **THEN** the same happens, and Stack has the keyboard

### Requirement: Panes that stay where they were put
The page SHALL keep each view's arrangement in the browser, and SHALL NOT send it anywhere. It SHALL still fit when the computer, the program, the size of the window or the version of the page changes, and SHALL ignore whatever no longer makes sense. People SHALL be able to put every pane of a view back at once, and to undo that. In one column, and in Play, every panel SHALL be where it usually is.

#### Scenario: Coming back
- **WHEN** someone moves Map beside the stack on a C64, reloads the page and opens an NES game
- **THEN** Map is beside the stack, and Cartridge and Tiles are there too

#### Scenario: Two at once
- **WHEN** Inside is open in two of the browser's tabs, and someone folds Routines in one
- **THEN** it folds in the other too, and what they change there next is kept with it

#### Scenario: A new panel
- **WHEN** a later version adds a panel that a saved arrangement doesn't have
- **THEN** it gets a tab beside the panels it usually shares one with

#### Scenario: Starting over
- **WHEN** someone presses "Put panes back"
- **THEN** the view is as it is for a new visitor, and "Undo" brings their arrangement back

### Requirement: Links to a known arrangement
An address that asks for the usual panes SHALL show them, whatever someone has done with theirs, and SHALL leave their own arrangement as it is. Any other address SHALL open with their own.

#### Scenario: A lesson's link
- **WHEN** someone who has folded Routines opens an address ending `#view=inside&program=turnip-patrol&panes=usual`
- **THEN** Routines is open where it usually is, and "Use my panes" folds it again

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
