# Spec Delta

## ADDED Requirements

### Requirement: Adapted programs credit their source
A bundled program adapted from someone else's source SHALL come with the original's license and copyright, a link to the exact version it came from, and a list of what was changed. Its name and description SHALL NOT suggest that the original author made or endorses it.

#### Scenario: Checking where BASIC came from
- **WHEN** someone looks at the bundled BASIC or its source
- **THEN** they find Microsoft's copyright and MIT license, the exact original, and our changes beside it

#### Scenario: Reading a change in place
- **WHEN** someone reads a part of the source that differs from the original
- **THEN** a comment there says that it was changed for the C64

### Requirement: Programs say how they are controlled
Each bundled program SHALL say whether it is meant for a joystick or the keyboard.

#### Scenario: Choosing controls for an app
- **WHEN** an app looks at the bundled programs
- **THEN** the games ask for a joystick, and BASIC asks for the keyboard
