; Where the game keeps things in memory.

; Memory. The program itself is at $0801 to $2FFF at most.
SCREEN          = $0400         ; What the video chip shows
CHARSET         = $3000         ; The shapes of the 256 characters
SOLID           = $4000         ; For each byte of picture: which pixels to keep
BACKDROP        = $4400         ; The maze and pellets, without the animals
STAGE           = $4C00         ; The same, plus animals while drawing them
IMAGES          = $5000         ; Each animal picture at four offsets
RAM_START       = $6000         ; Larger variables

; SCREEN, BACKDROP and STAGE have the same layout, and are placed so that one
; address turns into another by setting bits of its high byte.
TO_BACKDROP     = >BACKDROP
TO_STAGE        = >STAGE
TO_COLORS       = >COLORS - >SCREEN     ; This one has to be added
