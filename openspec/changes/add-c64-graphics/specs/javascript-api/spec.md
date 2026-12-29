# Spec Delta

## ADDED Requirements

### Requirement: Sprites in JavaScript
JavaScript SHALL be able to read and change each sprite's state and the records of touches, and to read what the chip read on each cycle and every sprite shown in a picture.

#### Scenario: Moving through a line
- **WHEN** a script steps one cycle at a time through a line with sprites
- **THEN** it can say what the video chip read on each, and when the processor waited
