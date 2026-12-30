; The C64's hardware: where its chips are, and what their numbers mean.

PORT_DIRECTION  = $00           ; The processor's own port chooses what is
PORT            = $01           ; visible: RAM, ROM or chips
NMI_VECTOR      = $FFFA         ; Where the processor looks up what to do when it
IRQ_VECTOR      = $FFFE         ; is interrupted

VIC_SPRITE_X    = $D000         ; Where each sprite is: across, then down, for
VIC_SPRITE_Y    = $D001         ; each of the eight in turn
VIC_SPRITE_HIGH = $D010         ; A ninth bit for how far across each is
VIC_CONTROL_1   = $D011         ; The video chip
VIC_LINE        = $D012         ; Which line the beam is drawing
VIC_SPRITES     = $D015         ; Which sprites to show, a bit for each
VIC_CONTROL_2   = $D016
VIC_SPRITES_TALL = $D017
VIC_MEMORY      = $D018
VIC_INTERRUPTED = $D019         ; Whether it has interrupted us
VIC_INTERRUPTS  = $D01A         ; and whether it may
VIC_SPRITES_BEHIND = $D01B      ; Which are behind the picture
VIC_SPRITES_MULTI = $D01C       ; Which have three colors, and half the dots
VIC_SPRITES_WIDE = $D01D
VIC_SPRITES_TOUCHED = $D01E     ; Which have touched each other, until it is read
VIC_BORDER      = $D020
VIC_BACKGROUND  = $D021
VIC_SHARED_1    = $D022         ; Two colors every multicolor character shares
VIC_SHARED_2    = $D023
VIC_SPRITE_SHARED_1 = $D025     ; Two colors every multicolor sprite shares
VIC_SPRITE_SHARED_2 = $D026
VIC_SPRITE_COLORS = $D027       ; Then each sprite's own
COLORS          = $D800         ; The color of each place on the screen

SOUND_PITCH     = $D400         ; The first voice of the sound chip. The others are
SOUND_PITCH_HIGH = $D401        ; VOICE_SIZE and twice that further on
SOUND_WIDTH_HIGH = $D403        ; How much of a pulse is high
SOUND_WAVE      = $D404         ; Which wave, and whether its note is held
SOUND_RISE      = $D405         ; How fast a note rises, and falls after that
SOUND_HOLD      = $D406         ; Where it stays, and how fast it fades in the end
VOICE_SIZE      = 7
SOUND_EDGE_LOW  = $D415         ; The filter's edge: eighths of a step
SOUND_EDGE      = $D416         ; and whole ones
SOUND_FILTER    = $D417         ; Which voices go through it
SOUND_VOLUME    = $D418         ; How loud, and what the filter lets through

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
RED = 2
CYAN = 3
PURPLE = 4
GREEN = 5
BLUE = 6
YELLOW = 7
ORANGE = 8
BROWN = 9
LIGHT_RED = 10
GRAY = 12
LIGHT_GREEN = 13
LIGHT_BLUE = 14
MULTI = 8                       ; Add to a character's color for multicolor

LAST_LINE       = 251           ; The first line below the text area
