; Everything the game remembers.

SPRITES = $0200                 ; 64 sprites of 4 bytes, copied to the video chip

.segment "ZEROPAGE"
frame:          .res 1          ; Counts pictures, and starts over after 255
showing:        .res 1          ; 0 while a screen is being drawn in the dark
mode:           .res 1          ; One of the modes below
clock:          .res 1          ; Counts down to whatever is next
buttons:        .res 1          ; Held down now
pressed:        .res 1          ; Held down now, but not in the last turn
chance:         .res 2          ; For choosing at random

bank:           .res 1          ; The bank showing at $8000
screen:         .res 1          ; Which of the world's 16 screens this is
region:         .res 1          ; Which of its four regions, which is also its bank
region_drawn:   .res 1          ; The one whose shapes the video chip has

cell_x:         .res 1          ; The mole's cell, from 0 to 15
cell_y:         .res 1          ; and from 0 to 12
walked:         .res 1          ; How many pixels it has gone towards the next one
next_x:         .res 1          ; The cell in front of it
next_y:         .res 1
facing:         .res 1          ; RIGHT, LEFT, DOWN or UP
mole_x:         .res 1          ; Where it is in pixels
mole_y:         .res 1
digging:        .res 1          ; Counts down while it digs
stuck:          .res 1          ; 1 once it has walked into something
bumped:         .res 1          ; Counts down after it met a creature
entry_x:        .res 1          ; Where it came into this screen
entry_y:        .res 1

found:          .res 1          ; A bit for each of the eight seeds
dug_pages:      .res 1          ; Where the tunnels of this game are kept
dug:            .res 2          ; This screen's part of them

creatures:      .res 1          ; How many there are here
moving:         .res 1          ; The one that is having its turn

demo_at:        .res 2          ; Where the demo has got to

from:           .res 2          ; For copying
count:          .res 1
row:            .res 1
temp:           .res 1
at_x:           .res 1          ; For drawing sprites
at_y:           .res 1
at_tile:        .res 1
at_look:        .res 1
sprite_at:      .res 1

.segment "BSS"
MOST_CREATURES = 4
creature_x:     .res MOST_CREATURES     ; Where each is, in pixels
creature_y:     .res MOST_CREATURES
creature_way:   .res MOST_CREATURES     ; The way it is going
creature_left:  .res MOST_CREATURES     ; Pixels left to the next cell

.align 256
room:           .res CELLS + 16         ; What is in each cell of this screen
outbox:         .res 32                 ; What to change in the picture next

; The cartridge has 8 KB of memory of its own, with a battery. What is here is
; still here after the console has been switched off.
.segment "SAVED"
saved_mark:     .res 5          ; Tells a saved game from a new cartridge's noise
saved_found:    .res 1
saved_screen:   .res 1
saved_x:        .res 1
saved_y:        .res 1
.align 256
saved_dug:      .res 512        ; A bit for each cell of each screen, 32 bytes each
demo_dug:       .res 512        ; The same for the demo, to leave your game alone

; Modes
TITLE   = 0
PLAYING = 1
DEMO    = 2
ENDING  = 3
