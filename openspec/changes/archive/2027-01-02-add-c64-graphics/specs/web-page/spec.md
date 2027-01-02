# Spec Delta

## ADDED Requirements

### Requirement: Saying what won't work
The page SHALL NOT warn about sprites or bitmap graphics. When a C64 program plays sound, it SHALL say once that it can't be heard and that the rest should work. Where people open a file, it SHALL say that programs that load from a disk or were made for American C64s may not work.

#### Scenario: A silent game
- **WHEN** someone loads a program that uses sprites and plays a note
- **THEN** the sprites show, and the page mentions only the sound

### Requirement: Real speed with every sprite
The C64 SHALL keep real speed with all eight sprites on almost every line over a bitmap.

#### Scenario: Slower computer
- **WHEN** such a program runs for ten seconds in any view with the browser slowed four times
- **THEN** the C64 has run within 2% of ten seconds' worth of cycles
