# Spec Delta

## ADDED Requirements

### Requirement: Sound when asked for
The page SHALL be silent until someone turns sound on with a button beside those that pause and restart. It SHALL offer that only for a computer with sound. Changing the game or the view SHALL keep the choice, and opening the page again SHALL NOT.

#### Scenario: First visit
- **WHEN** someone opens the page and plays without touching the button
- **THEN** nothing is heard

#### Scenario: Turning it on
- **WHEN** someone clicks **Sound off** while Night Train runs
- **THEN** the button says **Sound on** and the train is heard

#### Scenario: No sound to be had
- **WHEN** the browser can't play sound
- **THEN** the button says so and the game goes on

### Requirement: Sound follows the machine
Below real speed the sound SHALL be lower by as much, down to a tenth of it, and silent below that. Pausing, a breakpoint and hiding the page SHALL silence it without a click, and steps SHALL make no sound.

#### Scenario: Half speed
- **WHEN** someone sets half of real speed during a note
- **THEN** the note is heard an octave lower

#### Scenario: Pausing during a note
- **WHEN** the machine pauses during a note
- **THEN** the note fades at once and doesn't hang

#### Scenario: Slower computer
- **WHEN** the browser is slowed four times and an NES plays for ten seconds in any view
- **THEN** the sound has no gaps, and the NES keeps within 2% of real speed

### Requirement: Sound panel
In Split and Inside, the page SHALL show each voice's wave as it plays, with its note and volume where there is room, and the latest writes in words with the routine that made them. It SHALL work with sound off. People SHALL be able to mute a voice, hear one alone, and go to the code behind a write. A write made by hand SHALL say so.

#### Scenario: Which routine did that
- **WHEN** someone pauses as a sound begins, and chooses the write that began it
- **THEN** the code panel shows the instruction that made it

#### Scenario: Hearing one voice
- **WHEN** someone chooses **Only this** beside the triangle
- **THEN** only the triangle is heard, and every wave is still drawn
