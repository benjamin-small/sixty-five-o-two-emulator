# Spec Delta

## ADDED Requirements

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
