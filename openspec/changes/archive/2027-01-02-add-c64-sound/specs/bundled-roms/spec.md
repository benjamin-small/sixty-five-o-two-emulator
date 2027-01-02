# Spec Delta

## ADDED Requirements

### Requirement: C64 programs with sound
Turnip Patrol, Pellet Eater and Koi Pond SHALL have sound of our own making. It SHALL NOT keep any of them from finishing a turn within a picture where it did so before, or change what they draw or how they play.

#### Scenario: Fewer aliens
- **WHEN** aliens are shot in Turnip Patrol until few are left
- **THEN** the beat under the game gets quicker

#### Scenario: Two sounds at once
- **WHEN** more happens in a game than there are voices for
- **THEN** the more important sounds are heard, and none hangs

#### Scenario: Quiet water
- **WHEN** Koi Pond runs with sound on
- **THEN** its tune plays, and one of its voices gets slowly brighter and darker

#### Scenario: The same demo
- **WHEN** any of the three plays by itself for a minute
- **THEN** it ends on the same picture as before it had sound
