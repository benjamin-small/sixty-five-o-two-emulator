; The duckling, which you steer. Left alone for a while, it steers itself.

STICK_UP    = %00001
STICK_DOWN  = %00010
STICK_LEFT  = %00100
STICK_RIGHT = %01000

FASTEST     = 120               ; 128ths of a pixel a turn
PUSH        = 4                 ; How much the speed changes on each turn
DRAG        = 2                 ; How much the water slows it. Both are even, so
                                ; that a speed can come back to exactly 0

place_duckling:
        lda #180
        sta duck_x
        lda #185
        sta duck_y
        lda #$FF                ; Nobody is steering yet
        sta quiet
        lda #100
        sta rest
        jmp choose_duckling_shape

; Read joystick 2, and the keys W, A, S and D. Keys are read by pulling one of
; the keyboard's columns low and seeing which rows follow.
;
; A joystick in the other port looks just like keys. But it shows even when no
; column is pulled low, which a key can't. So look for that first, and if there
; is anything, don't trust the keyboard.
read_controls:
        lda #$FF
        sta CIA1_PORT_A         ; No columns, so only the joysticks show
        lda CIA1_PORT_A
        eor #$FF
        and #STICK_UP | STICK_DOWN | STICK_LEFT | STICK_RIGHT
        sta stick
        lda CIA1_PORT_B
        cmp #$FF
        bne @quiet              ; Someone is holding joystick 1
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
@quiet: lda stick               ; How long since anyone pushed?
        beq :+
        lda #0
        sta quiet
        rts
:       lda turns
        and #3
        bne @done
        lda quiet
        cmp #$FF
        beq @done
        inc quiet
@done:  rts

                                ; W, A, S, D
key_column:
        .byte %11111101, %11111101, %11111101, %11111011
key_row:
        .byte %00000010, %00000100, %00100000, %00000100
key_meaning:
        .byte STICK_UP, STICK_LEFT, STICK_DOWN, STICK_RIGHT

; When nobody has steered for 20 seconds, follow a koi. This only pushes the
; stick, so the duckling can't do anything that you can't.
CLOSE = 4                       ; No need to steer when it is this close

steer_if_alone:
        lda quiet
        cmp #$FF
        bne @done
        lda rest
        beq @follow
        dec rest
        rts
@follow:
        ldx friend
        lda koi_x,x
        sec
        sbc duck_x
        tay
        lda koi_x_high,x
        sbc duck_x_high
        bmi @left
        bne @right              ; Over 255 away
        cpy #CLOSE
        bcc @across
@right: lda #STICK_RIGHT
        bne @push               ; Always
@left:  cmp #$FF
        bne :+
        cpy #<-CLOSE
        bcs @across
:       lda #STICK_LEFT
@push:  sta stick
@across:
        lda koi_y,x
        sec
        sbc duck_y
        bcc @up
        cmp #CLOSE
        bcc @done
        lda #STICK_DOWN
        bne @also               ; Always
@up:    cmp #<-CLOSE
        bcs @done
        lda #STICK_UP
@also:  ora stick
        sta stick
@done:  rts

move_duckling:
        ldx #0                  ; Across
        lda stick
        and #STICK_LEFT
        tay
        lda stick
        and #STICK_RIGHT
        jsr change_speed
        ldx #1                  ; and down
        lda stick
        and #STICK_UP
        tay
        lda stick
        and #STICK_DOWN
        jsr change_speed

        lda duck_speed_x        ; Twice the speed is in 256ths, like the part
        asl
        tay
        lda #0                  ; A speed below zero needs all ones above it
        bcc :+
        lda #$FF
:       sta temp
        tya
        clc
        adc duck_x_part
        sta duck_x_part
        lda temp
        adc duck_x
        sta duck_x
        lda temp
        adc duck_x_high
        sta duck_x_high

        bne @right              ; Is that too far?
        lda duck_x
        cmp #DUCK_LEFT
        bcs @down
        lda #DUCK_LEFT
        bne @stop_x             ; Always
@right: lda duck_x
        cmp #<DUCK_RIGHT + 1
        bcc @down
        lda #<DUCK_RIGHT
@stop_x:
        sta duck_x
        lda #0
        sta duck_x_part
        sta duck_speed_x

@down:  lda duck_speed_y
        asl
        tay
        lda #0
        bcc :+
        lda #$FF
:       sta temp
        tya
        clc
        adc duck_y_part
        sta duck_y_part
        lda temp
        adc duck_y
        cmp #UPPER_TOP
        bcs :+
        lda #UPPER_TOP
        bne @stop_y             ; Always
:       cmp #LOWER_BOTTOM+1
        bcc @moved
        lda #LOWER_BOTTOM
@stop_y:
        ldy #0
        sty duck_y_part
        sty duck_speed_y
@moved: sta duck_y

        jsr turn_duckling
        jsr choose_duckling_shape
        jsr spread_ring
        ; Carry on, to see if it is in the reeds.

; Leaves float under the duckling, but reeds stand in front of it. For each
; sprite the video chip can only be told one thing, in front of the picture or
; behind all of it, so it depends on where the duckling is.
REEDS_LINE  = PICTURE_LINE + REEDS_ROW*8
REEDS_LEFT  = 24 + REEDS_WIDTH*8 ; Where those on the left end
REEDS_RIGHT = 24 + 320 - REEDS_WIDTH*8

check_reeds:
        lda #0
        sta behind
        lda duck_y
        cmp #REEDS_LINE - 21
        bcc @done
        lda duck_x_high
        bne @right
        lda duck_x
        cmp #REEDS_LEFT
        bcc @in
        bcs @done               ; Always
@right: lda duck_x
        cmp #<(REEDS_RIGHT - 24)
        bcc @done
@in:    inc behind
@done:  rts
.assert REEDS_RIGHT - 24 > 255, error, "check_reeds compares only the low byte"

; Change a speed, across if X is 0 and down if it is 1. Y is not 0 to go left or
; up, and the zero flag is clear to go right or down.
change_speed:
        bne @more
        tya
        bne @less
        lda duck_speed_x,x      ; Nobody is pushing, so slow down
        beq @done
        bmi :+
        sec
        sbc #DRAG
        sta duck_speed_x,x
        rts
:       clc
        adc #DRAG
        sta duck_speed_x,x
        rts
@more:  lda duck_speed_x,x
        clc
        adc #PUSH
        bmi @set
        cmp #FASTEST
        bcc @set
        lda #FASTEST
        bne @set                ; Always
@less:  lda duck_speed_x,x
        sec
        sbc #PUSH
        bpl @set
        cmp #<-FASTEST
        bcs @set
        lda #<-FASTEST
@set:   sta duck_speed_x,x
@done:  rts
.assert duck_speed_y = duck_speed_x + 1, error, "change_speed relies on it"

; Turn a step towards the way it is being pushed.
turn_duckling:
        ldy stick
        lda heading_of,y
        bmi :+                  ; It keeps the last when nobody is pushing
        sta duck_goal
:       lda turns
        and #3
        bne @done
        lda duck_goal
        sec
        sbc duck_heading
        and #7
        beq @done
        cmp #4
        lda duck_heading
        bcs @back
        adc #1
        bcc @turn               ; Always
@back:  sbc #1
@turn:  and #7
        sta duck_heading
@done:  rts

NOWHERE = $FF
heading_of:                     ; For each mix of up, down, left and right
        .byte NOWHERE, UP, DOWN, NOWHERE
        .byte LEFT, UP_LEFT, DOWN_LEFT, LEFT
        .byte RIGHT, UP_RIGHT, DOWN_RIGHT, RIGHT
        .byte NOWHERE, UP, DOWN, NOWHERE

; It paddles while it is being pushed.
choose_duckling_shape:
        lda stick
        beq :+
        lda turns
        lsr
        lsr
        lsr
        and #1
:       clc
        adc #DUCK_SHAPE
        adc duck_heading
        adc duck_heading
        sta duck_shape
        rts

; It leaves a ring behind on the water as it swims, which spreads and is gone.
RING_TURNS = 8                  ; for each size

spread_ring:
        lda ring_age
        beq @none
        inc ring_age
        cmp #RING_SIZES * RING_TURNS
        bne @done
        lda #0
        sta ring_age
        rts
@none:  lda stick
        beq @done
        inc ring_age
        lda #DRIP
        jsr play_effect
        lda duck_x
        sta ring_x
        lda duck_x_high
        sta ring_x_high
        lda duck_y
        sta ring_y
@done:  lda ring_x_high         ; Gather the ninth bits of both
        asl
        ora duck_x_high
        sta front_high
        rts
