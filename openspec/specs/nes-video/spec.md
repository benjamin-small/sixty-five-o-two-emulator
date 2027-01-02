# nes-video Specification

## Purpose

Defines what the NES's video chip draws, and when programs and cartridges see it do things.

## Requirements

### Requirement: Backgrounds and sprites
The video chip SHALL draw scrolling backgrounds and 64 sprites, at most eight to a line, with flipping, both sizes, priority and the program's colors.

#### Scenario: Ninth sprite
- **WHEN** nine sprites share a line
- **THEN** the first eight are drawn there and the chip marks that there were too many

### Requirement: Changes partway through
A change to scrolling, colors or shapes while a picture is drawn SHALL show from that point on.

#### Scenario: A fixed status bar
- **WHEN** a program changes the scrolling below its status bar in every picture
- **THEN** the bar stays still and the rest moves

### Requirement: Marks and interrupts
The chip SHALL mark the end of each picture and the first touch of sprite 0, and interrupt the processor, on the same cycle as the real one.

#### Scenario: Waiting for the end of a picture
- **WHEN** the processor is allowed to be interrupted at the end of a picture
- **THEN** it is, once in every picture

### Requirement: Unfinished pictures
A paused machine SHALL show the picture as far as it has been drawn.

#### Scenario: Paused halfway
- **WHEN** an app stops at line 120
- **THEN** the top half is new and the rest is from the picture before
