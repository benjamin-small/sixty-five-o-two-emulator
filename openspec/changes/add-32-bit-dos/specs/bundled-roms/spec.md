# Spec Delta

## ADDED Requirements

### Requirement: A program that shows protected mode

The bundled programs SHALL include Crossing, a small DOS program made for this project that switches to protected mode and back and prints what it does at each step, with its source and a guide to reading it.

#### Scenario: The same in DOSBox
- **WHEN** Crossing runs in the PC and in DOSBox
- **THEN** both print the same

#### Scenario: Built again
- **WHEN** CI assembles its source
- **THEN** the result is the same, byte for byte, as the program that is bundled
