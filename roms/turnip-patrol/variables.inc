; Everything the game remembers.
;
; Across the screen, everything is measured in double pixels, 0 to 159, because
; a multicolor pixel is two wide. Down the screen it is in lines, 0 to 199.

; What is going on.
PLAYING   = 0
ARRIVING  = 1                   ; A fleet is flying in
CLEARED   = 2                   ; It has all been shot
WIPING    = 3                   ; Clearing the sky for the next
GAME_OVER = 4

; The screen's rows, from the top.
FLEET_TOP    = 2                ; Where a fleet starts
FLEET_LOWEST = 8                ; and how far down it can sink
MOLE_ROW     = 19
PATCH_ROW    = 21               ; The first row of soil
MOLE_LINE    = MOLE_ROW * 8
SOIL_LINE    = PATCH_ROW * 8

ANIMAL_WIDTH = 8                ; The mole and the aliens
SHORT = 9                       ; How many lines an alien has
TALL  = 16                      ; The mole, or an alien with a turnip
RIGHT_EDGE   = 160 - ANIMAL_WIDTH

; The fleet is 4 rows of 8. An alien's number is its row times 8, plus its
; column.
FLEET_ROWS    = 4
FLEET_COLUMNS = 8
ALIENS        = FLEET_ROWS * FLEET_COLUMNS
ALIEN_SPACING = 12

; A fleet with its left side shot away can fly far off the left of the screen.
; This is added to where its rows are, so that they never go below zero.
FLEET_OFFSET  = 96

; Ways for the fleet to go.
LEFT  = 0
RIGHT = 1
DOWN  = 2

; What a raider is doing.
NOT_RAIDING = 0
DIVING      = 1
PULLING     = 2                 ; Tugging at a turnip
CLIMBING    = 3                 ; Carrying it off
POPPED      = 4                 ; Shot
LEAVING     = 5                 ; Off home with it
RAIDERS     = 2

; Small things that fly about. Each kind has its own places in one table.
NOTHING = 0
PEA     = 1
SLIME   = 2
TURNIP  = 3                     ; One that is falling
SPLAT   = 4                     ; One that wasn't caught
FIRST_PEA    = 0
FIRST_SLIME  = 2
FIRST_TURNIP = 5
THINGS       = 7

SPOTS   = 8                     ; Places for turnips in the patch
PUFFS   = 2

; Pictures, in the order they come in art.s.
ALIEN_IMAGE  = 0                ; For each kind: two, then two with a turnip
MOLE_IMAGE   = 16               ; Two facing right, then two facing left
DUCK_IMAGE   = 20
DIZZY_IMAGE  = 21               ; Two
POP_IMAGE    = 23
LEAVE_IMAGE  = 24
IMAGE_COUNT  = 25
SMALL_SHAPES = 14               ; Pictures of small things

.zeropage
turns:          .res 2          ; Counts every turn of the main loop
seed:           .res 2          ; For `random`

mode:           .res 1          ; PLAYING, ARRIVING and so on
pause:          .res 1          ; Turns left before the next mode
demo:           .res 1          ; 1 while the game plays itself
level:          .res 1          ; Which fleet this is, from 1
score:          .res 3          ; Six decimal digits, two to a byte

stick:          .res 1          ; What the player is pushing: STICK_ bits
fire_before:    .res 1          ; Whether fire was already down last turn

mole_x:         .res 1
facing:         .res 1          ; LEFT or RIGHT
running:        .res 1          ; 1 if it moved this turn
ducking:        .res 1          ; 1 while it is in its burrow
dizzy:          .res 1          ; Turns until it gets over being slimed
reload:         .res 1          ; Turns until it can shoot again

; The fleet. Its rows move one at a time, so each has its own place.
aliens:         .res 1          ; How many are left in the fleet
row_x:          .res FLEET_ROWS ; Plus FLEET_OFFSET
row_top:        .res FLEET_ROWS ; In rows of the screen
row_stale:      .res FLEET_ROWS ; How many of the two screens it is wrong on
row_sank:       .res FLEET_ROWS ; The same, for the row it just left
row_moved:      .res FLEET_ROWS ; 1 if its shapes need changing
row_color:      .res FLEET_ROWS ; 1 if the colors behind it do
next_row:       .res 1          ; Which row moves next
fleet_way:      .res 1          ; LEFT, RIGHT or DOWN
fleet_turn:     .res 1          ; The way to go after going down
fleet_part:     .res 1          ; Adds up `fleet_speed` until a row is due
flap:           .res 1          ; Counts each time the whole fleet has moved
fleet_text:     .res 2          ; Where this fleet's shape is, in levels.s
next_beat:      .res 1          ; Turns until the next beat of its tune
beats:          .res 1          ; How many there have been

; This level's difficulty, copied from levels.s.
fleet_speed:    .res 1          ; 256ths of a row to move each turn
raid_wait:      .res 1          ; Turns between raids
slime_wait:     .res 1          ; and between drops of slime
raider_speed:   .res 1          ; 256ths of a line each turn
next_raid:      .res 1          ; Turns until the next
next_slime:     .res 1

raider_state:   .res RAIDERS
raider_kind:    .res RAIDERS    ; Which row of the fleet it came from
raider_x:       .res RAIDERS
raider_y:       .res RAIDERS
raider_part:    .res RAIDERS    ; 256ths of a line
raider_middle:  .res RAIDERS    ; It swoops from side to side of this
raider_spot:    .res RAIDERS    ; The turnip it is after
raider_time:    .res RAIDERS    ; Turns it has been doing this

thing_kind:     .res THINGS     ; NOTHING if this place is free
thing_x:        .res THINGS
thing_y:        .res THINGS
thing_time:     .res THINGS
tumble_way:     .res RAIDERS    ; LEFT or RIGHT, for each falling turnip

puff_alien:     .res PUFFS
puff_time:      .res PUFFS      ; 0 if this place is free

; Used for a moment within a routine.
index:          .res 1
temp:           .res 1
code:           .res 1
grow:           .res 1
last:           .res 1
columns_left:   .res 1
rows_left:      .res 1
rows_high:      .res 1
offset:         .res 1
height:         .res 1
shape:          .res 1
fine:           .res 1
tile:           .res 1
busy:           .res 1

; Addresses to read and write through.
from:           .res 2
to:             .res 2
cell:           .res 2
under:          .res 2
strip:          .res 2
picture:        .res 2

buffer:         .res 1          ; Which screen we are drawing on, 0 or 1
hidden:         .res 1          ; The high byte of its address
tile_count:     .res 1
tiles_end:      .res 2          ; Where each screen's list ends

.bss
alive:          .res ALIENS     ; 1 for each alien still in the fleet
column_count:   .res FLEET_COLUMNS ; How many are left in each column

; The characters that make up the fleet: for each row of aliens, two lines of
; 26. That is 3 for each alien, and a blank at each end to clean up behind it.
MAP_WIDTH = FLEET_COLUMNS * 3 + 2
fleet_map:      .res FLEET_ROWS * 2 * MAP_WIDTH

patch:          .res SPOTS      ; 1 where there is a turnip
spot_stale:     .res SPOTS      ; How many of the two screens it is wrong on

; Every tile with something moving on it, and what was there before. There is a
; list for each screen.
TILES_EACH = 6 + RAIDERS * 9 + THINGS * 2
tile_low:       .res TILES_EACH * 2
tile_high:      .res TILES_EACH * 2
tile_under:     .res TILES_EACH * 2
