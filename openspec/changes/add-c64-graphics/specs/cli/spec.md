# Spec Delta

## ADDED Requirements

### Requirement: Screens that aren't text
When a C64 program shows a bitmap, `emu6502 screen` SHALL print blank rows where the bitmap is instead of making text out of its colors, and SHALL suggest `--png`.

#### Scenario: A bitmap picture
- **WHEN** someone runs `emu6502 screen picture.prg` and it shows a bitmap
- **THEN** 25 blank rows are printed, and standard error says that `--png` saves the picture

#### Scenario: A picture with words below
- **WHEN** a program shows a bitmap on the top half of its screen and text on the bottom half
- **THEN** the rows of the bitmap are blank, and the text is printed as usual
