# Spec Delta

## ADDED Requirements

### Requirement: Seeing the C64's sound
In Split and Inside, the Sound panel SHALL show for a C64 what it shows for an NES, and also how each note rises and fades with where it is now, and what the filter takes away. Its buttons SHALL stay in place while the words change.

#### Scenario: Watching a note fade
- **WHEN** someone slows the C64 down as a note dies away
- **THEN** a dot moves along the end of its curve until it reaches the bottom

#### Scenario: A voice in the filter
- **WHEN** a program sends the first voice through the filter
- **THEN** the panel shows which pitches get through, and says that the first voice goes through it

### Requirement: The C64 keeps up with sound on
The C64 SHALL keep real speed with sound on.

#### Scenario: Slower computer
- **WHEN** the browser is slowed four times and a C64 plays three voices through the filter for ten seconds in any view
- **THEN** the sound has no gaps, and the C64 keeps within 2% of real speed

## MODIFIED Requirements

### Requirement: Saying what won't work
The page SHALL NOT warn about sprites, bitmap graphics or sound. Where people open a file, it SHALL say that programs that load from a disk or were made for American C64s may not work.

#### Scenario: A program with everything
- **WHEN** someone loads a program that uses sprites and plays a note
- **THEN** the sprites show, the note is heard if sound is on, and the page says nothing is missing

### Requirement: Choosing what runs
People SHALL be able to choose a bundled program, start the C64 at its prompt, or load a `.prg` file by choosing or dropping it. They SHALL also be able to supply their own system, BASIC and character ROM files. Files SHALL NOT be sent anywhere.

#### Scenario: Wrong file
- **WHEN** someone loads a file that can't be used
- **THEN** the page says why and the current program keeps running

#### Scenario: ROMs that belong together
- **WHEN** someone supplies a ROM that the C64 can't start with until another is supplied
- **THEN** the page says so and the current program keeps running, and both are used once the second arrives
