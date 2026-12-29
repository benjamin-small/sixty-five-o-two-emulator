; The koi. Each swims the way it faces, and now and then turns to a new way.

place_koi:
        ldx #KOI-1
:       lda first_x,x
        sta koi_x,x
        lda first_y,x
        sta koi_y,x
        lda first_heading,x
        sta koi_heading,x
        sta koi_goal,x
        jsr choose_time
        jsr choose_koi_shape
        dex
        bpl :-
        rts

first_x:
        .byte 40, 90, 130, 180, 215, 250, 60, 95, 150, 175, 205, 240
first_y:
        .byte 150, 162, 140, 166, 145, 158, 202, 222, 210, 226, 200, 215
first_heading:
        .byte RIGHT, UP_RIGHT, LEFT, DOWN_LEFT, RIGHT, LEFT
        .byte RIGHT, LEFT, DOWN_RIGHT, RIGHT, LEFT, UP_LEFT

move_koi:
        ldx #KOI-1
@koi:   lda koi_hurry,x
        beq @calm
        dec koi_hurry,x
        cmp #SPRINT+1
        bcc :+
        jsr swim
:       jsr swim
        lda turns               ; It turns quickly too, every other turn
        lsr
        bcs @shape
        jsr turn_koi
        jmp @shape
@calm:  lda koi_part,x          ; A pixel every two or three turns
        clc
        adc koi_pace,x
        sta koi_part,x
        bcc :+
        jsr swim
:       dec koi_timer,x
        bne :+
        jsr choose_goal
:       txa                     ; Turn a little every 8 turns, but not all of
        eor turns               ; them at once
        and #7
        bne @shape
        jsr turn_koi
@shape: jsr choose_koi_shape
        dex
        bpl @koi
        ; Carry on, to gather their ninth bits.

        ldx #KOI_EACH_HALF-1
:       lda koi_x_high,x
        lsr
        rol upper_high
        lda koi_x_high + KOI_EACH_HALF,x
        lsr
        rol lower_high
        dex
        bpl :-
        asl upper_high          ; The first koi's is now bit 0, so make room for
        asl upper_high          ; the sprites before it
        asl lower_high
        asl lower_high
        rts

koi_pace:                       ; 256ths of a pixel a turn
        .byte 104, 122,  96, 130, 112, 90, 118, 100, 126, 94, 108, 134

; Move koi X one pixel the way it faces.
swim:
        ldy koi_heading,x
        lda way_across,y
        beq @down
        bmi @left
        inc koi_x,x
        bne :+
        inc koi_x_high,x
:       lda koi_x_high,x        ; Far enough?
        beq @down
        lda koi_x,x
        cmp #<KOI_RIGHT + 1
        bcc @down
        dec koi_x,x
        lda #LEFT
        sta koi_goal,x
        bne @down               ; Always
@left:  lda koi_x,x
        bne :+
        dec koi_x_high,x
:       dec koi_x,x
        lda koi_x_high,x
        bne @down
        lda koi_x,x
        cmp #KOI_LEFT
        bcs @down
        inc koi_x,x
        lda #RIGHT
        sta koi_goal,x
@down:  lda way_down,y
        beq @done
        clc
        adc koi_y,x
        cmp koi_top,x
        bcc @edge
        cmp koi_bottom,x
        beq :+
        bcs @edge
:       sta koi_y,x
@done:  rts
@edge:  ldy koi_goal,x          ; Swim along it instead
        lda level_way,y
        sta koi_goal,x
        rts

                                ; Right, then round as a clock goes
way_across:
        .byte 1, 1, 0, <-1, <-1, <-1, 0, 1
way_down:
        .byte 0, 1, 1, 1, 0, <-1, <-1, <-1
level_way:
        .byte RIGHT, RIGHT, RIGHT, LEFT, LEFT, LEFT, LEFT, RIGHT
koi_top:
        .res KOI_EACH_HALF, UPPER_TOP
        .res KOI_EACH_HALF, LOWER_TOP
koi_bottom:
        .res KOI_EACH_HALF, UPPER_BOTTOM
        .res KOI_EACH_HALF, LOWER_BOTTOM

; Turn koi X one step towards its goal, whichever way round is shorter.
turn_koi:
        lda koi_goal,x
        sec
        sbc koi_heading,x
        and #7
        beq @done
        cmp #4
        lda koi_heading,x
        bcs @back
        adc #1
        bcc @turn               ; Always
@back:  sbc #1
@turn:  and #7
        sta koi_heading,x
@done:  rts

; Choose a new way for koi X to go, not far from the way it is going.
choose_goal:
        jsr random
        and #7
        tay
        lda koi_heading,x
        clc
        adc wander,y
        and #7
        sta koi_goal,x
        ; Carry on, to choose for how long.
choose_time:
        jsr random
        and #127
        clc
        adc #40
        sta koi_timer,x
        rts

wander: .byte 0, 1, 7, 1, 7, 2, 6, 4

; Its tail swings to one side, back to the middle, and to the other.
choose_koi_shape:
        txa                     ; Each has its own rhythm
        asl
        asl
        adc turns
        ldy koi_hurry,x
        bne @fast
        lsr
        lsr
@fast:  lsr
        and #3
        tay
        lda tail,y
        ldy koi_heading,x
        clc
        adc three_times,y
        sta koi_shape,x
        rts
.assert KOI_SHAPE = 0, error, "choose_koi_shape doesn't add it"

tail:   .byte 0, 1, 0, 2
three_times:
.repeat 8, i
        .byte i * KOI_FRAMES
.endrepeat

; Startle any koi that the duckling touches.
;
; The video chip notices when dots of two sprites are in the same place. It says
; which sprites touched something, but not what. If one koi touches the duckling
; and two others touch each other, all four look the same. So for each it names,
; see if the duckling is near.
startle_koi:
        ldx #0
        lda upper_touches
        jsr @half
        ldx #KOI_EACH_HALF
        lda lower_touches

@half:  lsr                     ; The duckling is sprite 0
        bcc @done               ; It touched nothing
        lsr                     ; Its ring doesn't matter
        sta bits
        lda #KOI_EACH_HALF
        sta count
@koi:   lsr bits
        bcc @next
        lda koi_hurry,x
        bne @next               ; It is off already
        jsr startle_if_near
@next:  inx
        dec count
        bne @koi
@done:  rts
.assert DUCK_SPRITE = 0 && RING_SPRITE = 1 && KOI_SPRITE = 2, error, "startle_koi relies on it"

; Sprites are 24 pixels by 21, and either may have moved since they touched.
NEAR_ACROSS = 24 + 2
NEAR_DOWN   = 21 + 2

startle_if_near:
        lda koi_y,x
        sec
        sbc duck_y
        bcs :+
        eor #$FF                ; Below zero, so turn it round
        adc #1
:       cmp #NEAR_DOWN
        bcs @done
        lda koi_x,x
        sec
        sbc duck_x
        tay
        lda koi_x_high,x
        sbc duck_x_high
        bmi @left
        bne @done
        cpy #NEAR_ACROSS
        bcs @done
        lda #RIGHT              ; Away from the duckling
        beq @startle            ; Always
@left:  cmp #$FF
        bne @done
        cpy #<-NEAR_ACROSS
        bcc @done
        lda #LEFT
@startle:
        sta koi_goal,x
        lda #HURRY
        sta koi_hurry,x
        lda #250                ; If the duckling was following a koi, it can
        sta rest                ; look around for a while, and then find
:       jsr random              ; another
        and #15
        cmp #KOI
        bcs :-
        sta friend
@done:  rts
