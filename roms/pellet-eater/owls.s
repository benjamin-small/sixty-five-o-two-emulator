; The owls. They never stop and never turn round. At each place they pick a way
; on, and each has its own idea of how:
;
;   the hunter goes wherever brings it closest to the hamster
;   the guard wanders, until the hamster has a load worth taking; then it goes
;     to wait by the nest
;   the drifter picks at random
;
; Always going for the closest way can lead round in circles, so when chasing,
; one choice in four is random too.

move_owls:
        ldx #ACTORS-1
@owl:   stx actor
        jsr advance
        bcc @next
        jsr choose_owl_way
@next:  ldx actor
        dex
        bne @owl                ; 0 is the hamster
        rts

; Pick the way on for owl X, which has just reached a place.
choose_owl_way:
        ldy heading,x
        tya
        eor #2
        tay
        lda way_bit,y           ; The way it came from
        eor #$FF
        ldy place,x
        and owl_links,y
        bne :+
        lda owl_links,y         ; Next to the nest there may be no other
:       sta open

        cpx #DRIFTER
        beq wander
        lda place+HAMSTER
        cpx #HUNTER
        beq chase
        lda cheeks
        cmp #LOADED
        bcc wander
        lda #NEST
        ; Carry on into the chase.

; Take the open way that ends nearest the place in A.
chase:
        sta target
        jsr random
        and #3
        beq wander
        lda #$FF
        sta best
        ldy #3
@way:   lda way_bit,y
        and open
        beq @next
        lda place,x
        clc
        adc way_change,y
        jsr distance
        cmp best
        bcs @next
        sta best
        sty best_way
@next:  dey
        bpl @way
        lda best_way
        sta heading,x
        rts

; Take any open way.
wander:
        jsr random
        and #3
        tay
@try:   lda way_bit,y
        and open
        bne @take
        iny
        tya
        and #3
        tay
        bpl @try                ; Always
@take:  sty heading,x
        rts

; How far the place in A is from the target, in a straight line. By Pythagoras
; that is the square root of rows squared plus columns squared. We only compare
; distances, so there is no need for the root.
distance:
        sta here
        and #$0F
        sta temp
        lda target
        and #$0F
        sec
        sbc temp
        jsr absolute
        sta temp                ; Columns apart
        lda here
        lsr
        lsr
        lsr
        lsr
        sta here
        lda target
        lsr
        lsr
        lsr
        lsr
        sec
        sbc here
        jsr absolute            ; Rows apart
        stx here
        tax
        lda squares,x
        ldx temp
        clc
        adc squares,x
        ldx here
        rts

squares:
.repeat COLUMNS, i
        .byte i * i
.endrepeat

; Owls get faster each level, up to the eighth.
set_owl_speeds:
        ldy level
        cpy #8
        bcc :+
        ldy #8
:       ldx #ACTORS-1
@owl:   lda owl_speed-1,y
        sta speed,x
        lda owl_speed_part-1,y
        sta speed_part,x
        dex
        bne @owl
        rts

owl_speed:
        .byte >240, >264, >288, >308, >328, >344, >360, >376
owl_speed_part:
        .byte <240, <264, <288, <308, <328, <344, <360, <376
