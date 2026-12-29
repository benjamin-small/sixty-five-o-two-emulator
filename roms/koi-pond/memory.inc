; Where the program keeps things in memory.
;
; The video chip sees 16K at a time. The program is in the first 16K, so the
; picture gets the second to itself.

RAM_START       = $3000         ; Larger variables
EDGES           = $3400         ; Where each row of each shape starts and ends

VIDEO_BANK      = $4000
SHAPES          = $4000         ; The sprites' shapes, 64 bytes each
SCREEN          = $5C00         ; Two of the colors for each cell of the picture
SHAPE_NUMBERS   = SCREEN + $3F8 ; Which shape each of the eight sprites has
BITMAP          = $6000         ; The picture, a bit or two for every dot

; Shapes by number. Eight ways to face, with each picture in turn.
KOI_SHAPE       = 0
DUCK_SHAPE      = KOI_SHAPE + 8 * KOI_FRAMES
RING_SHAPE      = DUCK_SHAPE + 8 * DUCK_FRAMES
.assert EDGES + RING_SHAPE * 64 <= VIDEO_BANK, error, "the edges don't fit"
