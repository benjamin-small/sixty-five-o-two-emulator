; Everything the program remembers.
;
; Places are in the video chip's own numbers for sprites. Across, the picture
; starts at 24 and ends at 343, which is too big for a byte, so there is a high
; byte too. Down, a sprite at 138 is drawn from line 139.

; Ways to face, going round as a clock does.
RIGHT      = 0
DOWN_RIGHT = 1
DOWN       = 2
DOWN_LEFT  = 3
LEFT       = 4
UP_LEFT    = 5
UP         = 6
UP_RIGHT   = 7

; Lines of the picture, as the video chip counts them.
PICTURE_LINE    = 51            ; The first
REFLECTION_LINE = 99            ; Where the sky ends and its reflection starts
POND_LINE       = 139           ; Where that ends

; There are twelve koi and six sprites to show them, so each sprite is used
; twice. Six koi stay in the upper half of the pond and six in the lower. Between
; them there has to be time to change the sprites, and that is these lines.
KOI             = 12
KOI_EACH_HALF   = 6
UPPER_TOP       = POND_LINE - 1
UPPER_BOTTOM    = 168           ; Its last line is 21 further down
CHANGE_LINE     = UPPER_BOTTOM + 22
LOWER_TOP       = CHANGE_LINE + 9
LOWER_BOTTOM    = 229
.assert LOWER_BOTTOM + 21 = 250, error, "it has to end with the picture"

; How far across a koi can go. The border hides it as it turns around.
KOI_LEFT        = 8
KOI_RIGHT       = 336
; The duckling always shows.
DUCK_LEFT       = 32
DUCK_RIGHT      = 311

; Which sprite is which. The lowest is in front.
DUCK_SPRITE     = 0
RING_SPRITE     = 1
KOI_SPRITE      = 2             ; and the next five

HURRY           = 48            ; How many turns a startled koi hurries for
SPRINT          = 32            ; It goes twice as fast until this many are left

; The reflection moves sideways in steps of two lines. The last step puts the
; picture back where it was.
STEPS           = 20

; Colors of a dot. The video chip looks each up in a different place.
BACK  = %00                     ; The background color, for the whole screen
FIRST = %01                     ; The screen's high four bits, for each cell
SECOND = %10                    ; The screen's low four bits
THIRD = %11                     ; Color memory

.zeropage
turns:          .res 1          ; Counts every turn of the main loop
seed:           .res 2          ; For `random`

stick:          .res 1          ; What the player is pushing: STICK_ bits
quiet:          .res 1          ; Goes up every 4 turns while nobody pushes

; The duckling. It has speed, so it takes a while to get going and to stop.
duck_x:         .res 1
duck_x_high:    .res 1
duck_y:         .res 1
duck_x_part:    .res 1          ; 256ths of a pixel
duck_y_part:    .res 1
duck_speed_x:   .res 1          ; 128ths of a pixel a turn, below 0 for left
duck_speed_y:   .res 1          ; or up
duck_heading:   .res 1
duck_shape:     .res 1
duck_goal:      .res 1          ; The way it is turning to
behind:         .res 1          ; 1 while it is among the reeds
friend:         .res 1          ; The koi it follows when nobody steers
rest:           .res 1          ; Turns until it follows one again

ring_x:         .res 1          ; The ring it leaves on the water
ring_x_high:    .res 1
ring_y:         .res 1
ring_age:       .res 1          ; 0 if there isn't one

front_high:     .res 1          ; The ninth bits of where those two are
shown_high:     .res 1          ; and as they were when we last placed them

upper_touches:  .res 1          ; What the video chip saw touch, a bit for each
lower_touches:  .res 1          ; sprite, in each half of the pond
looked_at:      .res 1          ; The last koi we looked at closely
across:         .res 1          ; How far it is from the duckling, below 0 if it is
last_row:       .res 1          ; to the left. And where to stop looking
koi_starts:     .res 2          ; Where each row of its shape starts and ends, and
koi_ends:       .res 2          ; the same for the duckling's
duck_starts:    .res 2
duck_ends:      .res 2

; Used for a moment within a routine.
index:          .res 1
temp:           .res 1
count:          .res 1
row:            .res 1
bits:           .res 1
from:           .res 2
to:             .res 2

; For drawing the picture.
pen_x:          .res 1          ; Across, in double pixels, 0 to 159
pen_y:          .res 1          ; Down, 0 to 199
ink:            .res 1          ; BACK, FIRST, SECOND or THIRD
left_edge:      .res 1
width:          .res 1          ; In bytes of four dots
height:         .res 1
lean:           .res 1
lean_part:      .res 1
bend:           .res 1

.bss
; The koi. The first six are in the upper half.
koi_x:          .res KOI
koi_x_high:     .res KOI
koi_y:          .res KOI
koi_part:       .res KOI        ; 256ths of a step
koi_heading:    .res KOI
koi_goal:       .res KOI        ; Which way it is turning to
koi_timer:      .res KOI        ; Turns until it chooses another
koi_hurry:      .res KOI        ; Turns left of rushing off, or 0 if calm
koi_shape:      .res KOI

upper_high:     .res 1          ; The ninth bits of how far across they are, one
lower_high:     .res 1          ; for each sprite

ripple:         .res STEPS      ; How far to shift each step of the reflection

; The tune.
TRACKS = 6                      ; For `sid.s`: a tune, and effects that borrow its voices
edge:           .res 1          ; Where the filter's edge is
edge_part:      .res 1          ; and how many eighths further
edge_way:       .res 1          ; 1 if it is going up, and 0 if down

; For making shapes.
pictures_at:    .res 2
frames:         .res 1
heading:        .res 1
low_bit:        .res 1
high_bit:       .res 1
pair:           .res 1
row_start:      .res 1
row_end:        .res 1
