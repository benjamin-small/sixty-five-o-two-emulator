; Everything the program remembers. The rest is in the chip's memory, and stays there.

.segment "ZEROPAGE"
frame:          .res 1          ; Counts pictures, and starts over after 255
buttons:        .res 1          ; Held down now
pressed:        .res 1          ; Held down now, but not in the last picture
help:           .res 1          ; HELP or NO_HELP. A changes it

story_line:     .res 1          ; The line of the story at the top of the screen
story_wait:     .res 1          ; Pictures until it goes up by a row

third:          .res 1          ; The third of the window that comes next, without help

chord_at:       .res 1          ; Where the organ is in `music`
chord_left:     .res 1          ; Pictures until the next chord
pitch:          .res 2

from:           .res 2
to:             .res 2
temp:           .res 1

WINDOW_WIDTH = 20               ; The rest of each row of 32 tiles is for the story
WINDOW_ROWS  = 28
LETTERS      = 3                ; The bank with the letters. The window is in 0, 1 and 2

; The console has four sets of three colors, and every set has black too.
RED    = 0
BLUE   = 1
GREEN  = 2
VIOLET = 3
