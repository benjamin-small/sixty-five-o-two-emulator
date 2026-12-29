# Spec Delta

## ADDED Requirements

### Requirement: A picture that shows off sprites
The library SHALL come with Koi Pond, our own work, with its source and names. It SHALL use a bitmap, show more than eight sprites in a picture, pass some behind the picture, and act on what touches.

#### Scenario: Left alone
- **WHEN** Koi Pond runs
- **THEN** twelve koi swim in it, though the video chip has eight sprites

#### Scenario: A nudge
- **WHEN** someone steers the duckling into a koi
- **THEN** the koi darts away
