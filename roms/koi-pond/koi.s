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
; which sprites touched something, but not what. The duckling is always on its own
; ring, so it always touches something. A koi may only have touched that ring, or
; another koi. So the chip's word is where we start, as it rules out most koi for
; nothing. Then we see if the duckling is near, and only then look closely.
;
; Looking closely takes a while, so do it for one koi a turn, and go round them all.
startle_koi:
        ldx looked_at
        lda #KOI
        sta count
@koi:   inx
        cpx #KOI
        bcc :+
        ldx #0
:       lda koi_hurry,x
        bne @next               ; It is off already
        lda upper_touches
        cpx #KOI_EACH_HALF
        bcc :+
        lda lower_touches
:       and it_and_duckling,x
        cmp it_and_duckling,x
        bne @next               ; One of them touched nothing
        jsr is_near
        bcs @look
@next:  dec count
        bne @koi
        rts
@look:  stx looked_at
        jsr is_touching
        bcs startle
        rts

; The bits for a koi's sprite and for the duckling's.
it_and_duckling:
.repeat 2
    .repeat KOI_EACH_HALF, i
        .byte 1 << (KOI_SPRITE + i) | 1 << DUCK_SPRITE
    .endrepeat
.endrepeat

; Koi X is startled, and turns away from the duckling.
startle:
        lda #RIGHT
        bit across
        bpl :+
        lda #LEFT
:       sta koi_goal,x
        lda #HURRY
        sta koi_hurry,x
        lda #250                ; If the duckling was following a koi, it can
        sta rest                ; look around for a while, and then find
:       jsr random              ; another
        and #15
        cmp #KOI
        bcs :-
        sta friend
        rts

; Set the carry flag if koi X is so near the duckling that they might touch.
; Sprites are 24 pixels by 21. Says how far `across` it is, and down in `temp`.
is_near:
        lda koi_y,x
        sec
        sbc duck_y
        sta temp
        clc
        adc #20                 ; From -20 to 20 is now from 0 to 40
        cmp #41
        bcs @no
        lda koi_x,x
        sec
        sbc duck_x
        sta across
        lda koi_x_high,x
        sbc duck_x_high
        tay
        lda across
        clc
        adc #23                 ; From -23 to 23 is now from 0 to 46
        bcc :+
        iny
:       cpy #0
        bne @no
        cmp #47
        bcs @no
        sec
        rts
@no:    clc
        rts

; Set the carry flag if koi X touches the duckling, after `is_near`.
;
; Go through the rows they share, from the bottom up. In each, a shape goes from its
; first dot to its last. They touch if each starts before the other ends. A row can
; have a gap between two fins, which this counts as part of the koi.
is_touching:
        lda koi_shape,x
        jsr find_shape
        sta koi_starts
        sty koi_starts+1
        ora #ENDS
        sta koi_ends
        sty koi_ends+1

        lda duck_shape
        jsr find_shape
        sta duck_starts
        sty duck_starts+1
        ora #ENDS
        sta duck_ends
        sty duck_ends+1

        lda temp                ; The koi is this much lower, so the duckling's row
        bmi @higher             ; next to its first one is this far down
        clc
        adc duck_starts
        sta duck_starts
        bcc :+
        inc duck_starts+1
:       lda temp
        clc
        adc duck_ends
        sta duck_ends
        bcc :+
        inc duck_ends+1
:       lda #20                 ; The duckling's last row
        sec
        sbc temp
        tay
        lda #<-1
        bne @look               ; Always
@higher:
        clc                     ; The same, but adding a number below 0
        adc duck_starts
        sta duck_starts
        bcs :+
        dec duck_starts+1
:       lda temp
        clc
        adc duck_ends
        sta duck_ends
        bcs :+
        dec duck_ends+1
:       ldy #20
        lda temp                ; Stop before the duckling's first row
        eor #$FF
@look:  sta last_row

@row:   lda (koi_starts),y
        clc
        adc across
        cmp (duck_ends),y
        bcs @next
        lda (koi_ends),y
        clc
        adc across
        cmp (duck_starts),y
        beq @next
        bcs @done               ; They touch, and carry says so
@next:  dey
        cpy last_row
        bne @row
        clc
@done:  rts

; The address of the edges of shape A, with its low byte in A and its high in Y.
find_shape:
        pha
        lsr                     ; 64 bytes each, so 4 to a page
        lsr
        clc
        adc #>EDGES
        tay
        pla
        and #3
        lsr
        ror
        ror
        rts
.assert <EDGES = 0, error, "find_shape relies on it"
