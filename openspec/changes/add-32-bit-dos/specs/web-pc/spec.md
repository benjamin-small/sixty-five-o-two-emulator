# Spec Delta

## ADDED Requirements

### Requirement: 32-bit programs on the page

The page SHALL run 32-bit DOS programs that bring their extender, with the files that someone chose.

#### Scenario: Opening one
- **WHEN** someone opens a folder with a 32-bit game and its files
- **THEN** it starts like any other DOS program

#### Scenario: An extender in a file of its own
- **WHEN** the program needs `DOS4GW.EXE` and the files don't have it
- **THEN** the page shows what the program printed about that, and someone can add the file and run it again

### Requirement: What a selector means

In Split and Inside, a panel SHALL list the segments that the program has described: selector, base, size, ring, and whether it holds code or data. In real mode it SHALL say that there are none, and why.

#### Scenario: The current ones
- **WHEN** a 32-bit program is paused
- **THEN** the entries that are in segment registers are marked, and choosing one shows its memory

### Requirement: Wide addresses

Panels SHALL show eight digits for offsets in 32-bit segments, and stay readable at every size that the page is tested at.

#### Scenario: Code in a 32-bit segment
- **WHEN** the code panel shows the instruction at offset `00401A2C` of selector `0170`
- **THEN** it reads `0170:00401A2C`

## MODIFIED Requirements

### Requirement: Choosing a DOS program

The page SHALL offer the DOS programs that come with it, and open `.COM` and `.EXE` files that someone chooses or
drops on it. Files SHALL never leave the browser.

#### Scenario: A game with files of its own
- **WHEN** someone chooses a folder, or several files at once, with one program in it
- **THEN** that program starts, and finds the other files

#### Scenario: Several programs
- **WHEN** the files have more than one program
- **THEN** the page asks which to start

#### Scenario: Files that DOS can't have
- **WHEN** some of the files have names that DOS can't use, or are in folders inside the folder
- **THEN** the page says which ones it left out

#### Scenario: Files that DOS can't tell apart
- **WHEN** two of the files would have the same name in DOS
- **THEN** nothing starts, and the page names both

#### Scenario: A program that can't work yet
- **WHEN** someone opens a program for Windows
- **THEN** the page says what kind it is, and that it can't run it
