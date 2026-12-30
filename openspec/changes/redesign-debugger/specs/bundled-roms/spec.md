# Spec Delta

## ADDED Requirements

### Requirement: Source for the debugger
For each program we wrote or adapted, an app SHALL be able to get its source and the line that each instruction came from. Every instruction SHALL have a line, and automated checks SHALL fail if the lines don't match the source. An app that doesn't ask for the source SHALL NOT have to carry it.

#### Scenario: Source changed without rebuilding
- **WHEN** someone adds a line to a game's source and doesn't run the build script
- **THEN** the checks fail and say what to run
