# Spec Delta

## ADDED Requirements

### Requirement: DOS programs to try
The project SHALL come with some of Microsoft's own DOS tools, unmodified, with their license and where they came from, and with a DOS program of our own with its source.

#### Scenario: Building ours
- **WHEN** someone runs the build script for our program
- **THEN** Microsoft's assembler and linker run in the emulator, and make the same bytes as the committed program
