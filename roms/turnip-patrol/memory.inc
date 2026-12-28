; Where the game keeps things in memory.

; The program itself is at $0801 to $2EFF at most.
CHARSET         = $3000         ; The shapes of the 256 characters
SCREEN_A        = $3800         ; Two screens: one is showing while we draw on
SCREEN_B        = $3C00         ; the other
SOLID           = $4000         ; For each byte of picture: which pixels to keep
IMAGES          = $4100         ; Each picture at four offsets
SHAPE_LOW       = $5400         ; Where in CHARSET each character's shape is
SHAPE_HIGH      = $5500
RAM_START       = $6000         ; Larger variables

; The high bytes of the two screens differ in one bit, so flipping it turns one
; into the other.
OTHER_SCREEN    = >SCREEN_A ^ >SCREEN_B

; Characters. The first 64 are letters and digits.
BLANK           = $20           ; A space, which is also empty sky and plain soil
FLEET_TILE      = $40           ; 6 for each row of the fleet
PUFF_TILE       = $58           ; 4: where an alien was
TURNIP_TILE     = $5C           ; 4: a turnip in the patch
HOLE_TILE       = $60           ; 4: where one was
SOIL_TILE       = $64
FIRST_SPARE     = $80           ; From here on, for things that move
