# Spec Delta

## ADDED Requirements

### Requirement: Suggestions that fit
The commands the console suggests when it opens SHALL work in the program that is running then. When a program with other suggestions starts, it SHALL show those.

#### Scenario: Opened during Turnip Patrol
- **WHEN** someone opens the console while Turnip Patrol runs
- **THEN** it suggests commands that use that game's own names, and each of them works

#### Scenario: Switching games
- **WHEN** someone has used the console in Pellet Eater, then chooses Turnip Patrol
- **THEN** the console says what is running now, and suggests that game's commands

#### Scenario: A program without names
- **WHEN** someone opens the console while running a file of their own
- **THEN** it suggests only commands that need no names
