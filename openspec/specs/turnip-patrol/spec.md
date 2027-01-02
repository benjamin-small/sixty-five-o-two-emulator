# turnip-patrol Specification

## Purpose

Defines how Turnip Patrol plays: a shooter about a mole defending its turnips from aliens, used to show the emulated processor moving many things at once.

## Requirements

### Requirement: The mole
The mole SHALL run left and right along the patch and shoot peas upwards, with joystick 2 or the A and D keys and the space bar. Pulling down, or S, SHALL make it duck, and while ducked it SHALL NOT move or shoot. A joystick in port 1 SHALL have no effect.

#### Scenario: Shooting on the run
- **WHEN** the player holds right and presses fire
- **THEN** the mole keeps running and a pea leaves from where it was

#### Scenario: Edge of the patch
- **WHEN** the player keeps holding left at the left edge
- **THEN** the mole stops there

#### Scenario: Joystick in the other port
- **WHEN** a joystick in port 1 is pushed in every direction and its button pressed
- **THEN** the mole does nothing

### Requirement: The fleet
Aliens SHALL fly in a fleet that sways from side to side and sinks at each edge, stopping short of the mole. A pea that hits one SHALL remove it and score, and higher rows SHALL score more.

#### Scenario: Hitting an alien
- **WHEN** a pea reaches an alien in the fleet
- **THEN** that alien and the pea are gone, the score rises, and the rest fly on

#### Scenario: Gaps
- **WHEN** a pea passes through a gap where an alien was shot
- **THEN** it carries on to whatever is above

### Requirement: Raiders
Aliens SHALL leave the fleet to steal turnips, at most two at a time. A raider that reaches a turnip SHALL carry it up, and one that leaves over the top with it SHALL take it for good. A raider SHALL score more than the same alien in the fleet.

#### Scenario: Getting away
- **WHEN** a raider carrying a turnip leaves the top of the screen
- **THEN** there is one turnip fewer, and that raider doesn't come back

#### Scenario: Shot on the way down
- **WHEN** a raider is shot before it reaches the patch
- **THEN** no turnip is lost

### Requirement: Rescuing turnips
A turnip SHALL fall when the raider carrying it is shot, drifting to one side. If the mole touches it, it SHALL return to an empty place in the patch and score. Otherwise it SHALL be lost when it lands.

#### Scenario: Caught
- **WHEN** a falling turnip meets the mole
- **THEN** the patch has that turnip again and the score rises

#### Scenario: Shot from right below
- **WHEN** a raider is shot from below, and the mole then stays where it is
- **THEN** a turnip falling from high up lands to one side of it

#### Scenario: Dropped
- **WHEN** a falling turnip lands without meeting the mole
- **THEN** there is one turnip fewer

### Requirement: Slime
The fleet SHALL drop slime. Slime that hits the mole SHALL stop it moving and shooting for about a second, and SHALL do nothing to a mole that has ducked.

#### Scenario: Hit
- **WHEN** slime reaches the mole in the open
- **THEN** the mole ignores the controls for about a second, and no turnip is lost by it

#### Scenario: Ducking
- **WHEN** slime reaches a mole that has ducked
- **THEN** nothing happens to the mole

### Requirement: Fleets and the end
When no aliens are left, one lost turnip SHALL grow back and a faster fleet in another shape SHALL arrive. The game SHALL end when no turnips are left in the patch, falling or being carried, then show the score and return to the demo.

#### Scenario: Clearing a fleet
- **WHEN** the last alien is shot and 5 turnips are left
- **THEN** there are 6 turnips, and the next fleet is a different shape

#### Scenario: Last turnip in the air
- **WHEN** the patch is empty but a raider still carries a turnip
- **THEN** the game goes on until that turnip is caught or lost

### Requirement: Demo
The game SHALL start by playing itself, and SHALL start a real game when the player presses fire or the space bar.

#### Scenario: Left alone
- **WHEN** the game loads and nothing is pressed for 60 seconds of emulated time
- **THEN** the mole has moved, shot aliens and rescued a turnip by itself

### Requirement: Smooth
The game SHALL finish every turn within one frame, however much is on the screen.

#### Scenario: Ten minutes of play
- **WHEN** the demo plays for ten minutes of emulated time
- **THEN** it has taken exactly one turn for each frame

### Requirement: Ordinary C64 program
The game SHALL be a single `.prg` that runs on a PAL C64 with no system software or sprites.

#### Scenario: Another emulator
- **WHEN** the same file is run in VICE
- **THEN** its picture after a minute of the demo is identical

### Requirement: Repeatable
The same input at the same times SHALL always give the same game.

#### Scenario: Replaying input
- **WHEN** a recorded series of joystick moves is played back from the start
- **THEN** the final score and screen are identical
