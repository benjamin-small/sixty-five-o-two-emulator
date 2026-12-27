; The C64's hardware, and where the game keeps things in memory.

PORT_DIRECTION  = $00           ; The processor's own port chooses what is
PORT            = $01           ; visible: RAM, ROM or chips
NMI_VECTOR      = $FFFA

VIC_CONTROL_1   = $D011         ; The video chip
VIC_LINE        = $D012         ; Which line the beam is drawing
VIC_SPRITES     = $D015
VIC_CONTROL_2   = $D016
VIC_MEMORY      = $D018
VIC_INTERRUPTS  = $D01A
VIC_BORDER      = $D020
VIC_BACKGROUND  = $D021
VIC_SHARED_1    = $D022         ; Two colors every multicolor character shares
VIC_SHARED_2    = $D023
COLORS          = $D800         ; The color of each place on the screen

CIA1_PORT_A     = $DC00         ; Joystick 2, and which keys to look at
CIA1_PORT_B     = $DC01         ; Joystick 1, and those keys
CIA1_DIRECTION_A = $DC02
CIA1_DIRECTION_B = $DC03
CIA1_INTERRUPTS = $DC0D
CIA2_PORT_A     = $DD00
CIA2_DIRECTION_A = $DD02
CIA2_INTERRUPTS = $DD0D

BLACK = 0
WHITE = 1
CYAN = 3
PURPLE = 4
GREEN = 5
YELLOW = 7
ORANGE = 8
BROWN = 9
MULTI = 8                       ; Add to a character's color for multicolor

LAST_LINE       = 251           ; The first line below the text area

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
