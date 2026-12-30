; The mole: reading the controls, running, ducking and shooting.

STICK_DOWN  = %00010
STICK_LEFT  = %00100
STICK_RIGHT = %01000
STICK_FIRE  = %10000

; Read joystick 2, and the A, S, D and space keys, into `stick`.
;
; The keyboard is a grid. Pull one column's wire low on port A, and port B
; shows which keys in it are down, as zeros. The joystick shares port A.
;
; A joystick in the other port shares port B, so it looks just like keys. But it
; shows even when no column is pulled low, which a key can't. So look for that
; first, and if there is anything, don't trust the keyboard.
read_controls:
        lda #$FF
        sta CIA1_PORT_A         ; No columns, so only the joysticks show
        lda CIA1_PORT_A
        eor #$FF
        and #STICK_DOWN | STICK_LEFT | STICK_RIGHT | STICK_FIRE
        sta stick
        lda CIA1_PORT_B
        cmp #$FF
        bne @done               ; Someone is holding joystick 1
        ldx #3
@key:   lda key_column,x
        sta CIA1_PORT_A
        lda CIA1_PORT_B
        and key_row,x
        bne :+                  ; 1 means up
        lda key_meaning,x
        ora stick
        sta stick
:       dex
        bpl @key
        lda #$FF
        sta CIA1_PORT_A
@done:  rts

                                ; A, S, D, space
key_column:
        .byte %11111101, %11111101, %11111011, %01111111
key_row:
        .byte %00000100, %00100000, %00000100, %00010000
key_meaning:
        .byte STICK_LEFT, STICK_DOWN, STICK_RIGHT, STICK_FIRE

move_mole:
        lda #0
        sta running
        sta ducking
        lda reload
        beq :+
        dec reload
:       lda dizzy
        beq :+
        dec dizzy
        rts                     ; Seeing stars, so it can't do a thing
:       lda stick
        and #STICK_DOWN
        beq :+
        sta ducking             ; Any number but 0 will do
        rts
:       lda stick
        and #STICK_LEFT
        beq @right
        lda #LEFT
        sta facing
        lda mole_x
        beq @shoot              ; At the edge
        dec mole_x
        inc running
        bne @shoot              ; Always
@right: lda stick
        and #STICK_RIGHT
        beq @shoot
        lda #RIGHT
        sta facing
        lda mole_x
        cmp #RIGHT_EDGE
        bcs @shoot
        inc mole_x
        inc running

@shoot: lda stick
        and #STICK_FIRE
        beq @done
        lda reload
        bne @done
        ldx #FIRST_SLIME-1      ; Is there a place for another pea?
:       lda thing_kind,x
        beq @found
        dex
        bpl :-
@done:  rts
@found: lda #PEA
        sta thing_kind,x
        lda mole_x
        clc
        adc #ANIMAL_WIDTH/2 - 1 ; From the middle of its head
        sta thing_x,x
        lda #MOLE_LINE - 4
        sta thing_y,x
        lda #RELOAD_TURNS
        sta reload
        lda #SHOOT
        jmp play_effect

RELOAD_TURNS = 12
