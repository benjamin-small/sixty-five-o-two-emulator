; Everything the game remembers.

; Ways to go. Two apart is the opposite way.
UP      = 0
RIGHT   = 1
DOWN    = 2
LEFT    = 3
NO_WAY  = $FF

; The hamster is actor 0. The owls are 1 to 3.
HAMSTER = 0
HUNTER  = 1
GUARD   = 2
DRIFTER = 3
ACTORS  = 4

; What is going on.
PLAYING   = 0
GET_READY = 1
CAUGHT    = 2
CLEARED   = 3
GAME_OVER = 4

; A place is where paths can meet. Its number is its row times 16, plus its
; column, so it reads easily in hexadecimal: $36 is row 3, column 6.
ROWS        = 7
COLUMNS     = 13
PLACES      = ROWS * 16
NEST        = $36
SPACING     = 24                ; Pixels from one place to the next
PELLETS     = 80

CHEEKS_HOLD = 8
LOADED      = 4                 ; From here the hamster looks stuffed
LIVES       = 3
IMAGE_COUNT = 19                ; Pictures of animals, in art.s

.zeropage
turns:          .res 2          ; Counts every turn of the main loop
seed:           .res 2          ; For `random`

mode:           .res 1          ; PLAYING, GET_READY and so on
pause:          .res 1          ; Turns left before the next mode
demo:           .res 1          ; 1 while the game plays itself
level:          .res 1
lives:          .res 1
score:          .res 3          ; Six decimal digits, two to a byte
unbanked:       .res 1          ; Pellets still to bring home
cheeks:         .res 1          ; Pellets in the hamster's cheeks

stick:          .res 1          ; What the player is pushing: STICK_ bits
fire_before:    .res 1          ; Whether fire was already down last turn
wanted:         .res 1          ; The way the hamster should turn next
walking:        .res 1          ; 0 when the hamster stands still

; Each actor is at a place, or some steps along the way to the next.
place:          .res ACTORS
heading:        .res ACTORS
step:           .res ACTORS     ; Pixels past the place, 0 to 23
step_part:      .res ACTORS     ; and 256ths of a pixel
speed:          .res ACTORS     ; Pixels each turn
speed_part:     .res ACTORS     ; and 256ths
x_at:           .res ACTORS     ; Where it is on the screen. Multicolor pixels
y_at:           .res ACTORS     ; are two wide, so x counts in twos
image:          .res ACTORS     ; Which picture it shows

; The demo's search for its next move, which runs a little at a time.
searching:      .res 1          ; 1 until it has an answer
plan:           .res 1          ; The answer: which way to go
head:           .res 1          ; The next place in `queue` to look at
tail:           .res 1          ; The end of `queue`
budget:         .res 1          ; Places left to look at this turn

; Used for a moment within a routine.
actor:          .res 1
open:           .res 1          ; Ways that can be taken, one bit each
target:         .res 1
best:           .res 1
best_way:       .res 1
here:           .res 1
first:          .res 1
last:           .res 1
temp:           .res 1
code:           .res 1
grow:           .res 1
row:            .res 1
column:         .res 1
columns_left:   .res 1
rows_left:      .res 1
rows_high:      .res 1
offset:         .res 1
fine:           .res 1
tile:           .res 1
busy:           .res 1
color:          .res 1

; Addresses to read and write through.
from:           .res 2
to:             .res 2
cell:           .res 2
spot:           .res 2
under:          .res 2
strip:          .res 2
picture:        .res 2

buffer:         .res 1          ; Which list of tiles we are drawing, 0 or 1
tile_count:     .res 1
tiles_end:      .res 2          ; Where each list ends

.bss
links:          .res PLACES     ; Ways out of each place, one bit each
owl_links:      .res PLACES     ; The same, without the ways into the nest
pellets:        .res PLACES     ; 1 where there is a pellet
carried:        .res CHEEKS_HOLD ; Where each pellet in the cheeks came from
route:          .res PLACES     ; For the demo: how to get to each place
queue:          .res PLACES     ; For the demo: places still to look at

; Each animal covers up to 6 tiles. Two lists of 24: one on the screen, and
; one being drawn.
TILES_EACH = ACTORS * 6
tile_low:       .res TILES_EACH * 2     ; Where on the stage
tile_high:      .res TILES_EACH * 2
tile_code:      .res TILES_EACH * 2     ; Which character
tile_color:     .res TILES_EACH * 2
