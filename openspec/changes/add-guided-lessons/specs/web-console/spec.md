# Spec Delta

## ADDED Requirements

### Requirement: Speed and pictures from the console
The console SHALL be able to set the speed, in clock cycles a second or to that of the real computer, and to finish the picture as the page's Frame button does.

#### Scenario: Slowing down
- **WHEN** someone types `speed 20000`
- **THEN** the machine goes on at 20,000 cycles a second, and the page's speed control shows that

#### Scenario: Back to normal
- **WHEN** someone types `speed real`
- **THEN** the machine runs as fast as a real one

#### Scenario: Finishing pictures
- **WHEN** someone types `frame 5`
- **THEN** the machine pauses after five more pictures, or sooner at a breakpoint
