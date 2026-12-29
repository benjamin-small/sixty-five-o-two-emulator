; What every region's bank has, in the same place in each.

; The game's code is in the bank that stays put, so it can't use a region's own
; names: `maps` means four different things. It looks for them here, at the start
; of whichever bank is in view.
REGION_MOVE            = $8000  ; A jump to the routine that moves a creature
REGION_MAPS            = $8003  ; And then the addresses of these
REGION_SHAPES          = $8005
REGION_CREATURE_SHAPES = $8007
REGION_PALETTES        = $8009
REGION_TITLE           = $800B
REGION_TUNE            = $800D

.macro begin_region maps, shapes, creature_shapes, palettes, title, tune, move
        start_pictures
        jmp move
        .addr maps, shapes, creature_shapes, palettes, title, tune
.endmacro

; A screen is 13 rows of 16 cells, and each cell is one of these.
FLOOR    = 0                    ; .  Bare floor
PLANT    = 1                    ; ,  Something small that doesn't get in the way
WALL     = 2                    ; #
SOIL     = 3                    ; %  Soft enough to dig through
THING    = 4                    ; &  Something large that does get in the way
SEED     = 5                    ; *
BURIED   = 6                    ; S  A seed under soil, which looks like the rest
CREATURE = 7                    ; c  Where one starts out

.macro cells art
        .assert .strlen(art) = 16, error, "a row has 16 cells"
        .repeat 16, i
            .byte (.strat(art, i) = ',') * PLANT + (.strat(art, i) = '#') * WALL + (.strat(art, i) = '%') * SOIL + (.strat(art, i) = '&') * THING + (.strat(art, i) = '*') * SEED + (.strat(art, i) = 'S') * BURIED + (.strat(art, i) = 'c') * CREATURE
        .endrepeat
.endmacro

ROWS  = 13
CELLS = ROWS * 16

; Ways to go, in the same order as the buttons
RIGHT = 0
LEFT  = 1
DOWN  = 2
UP    = 3
