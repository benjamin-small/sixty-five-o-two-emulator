; Small things that fly about: peas, slime, and turnips on their way down. Each
; is one of a few places in a table, which is either in use or free.

move_things:
        ldx #THINGS-1
@thing: ldy thing_kind,x
        beq @next
        stx index
        jsr move_thing
        ldx index
@next:  dex
        bpl @thing
        rts

move_thing:
        dey
        beq move_pea
        dey
        beq @slime
        dey
        beq @turnip
        dec thing_time,x        ; Squashed. Leave it there a while
        beq remove_thing
        rts
@slime: jmp move_slime
@turnip:
        jmp move_turnip

remove_thing:
        lda #NOTHING
        sta thing_kind,x
        rts

; Peas.

move_pea:
        lda thing_y,x
        sec
        sbc #4                  ; Always half a tile, so it fits in one
        sta thing_y,x
        cmp #8
        bcc remove_thing        ; Gone over the top

        ldy #RAIDERS-1
@raider:
        lda raider_state,y
        beq @next
        cmp #POPPED
        bcs @next
        lda thing_x,x
        sec
        sbc raider_x,y
        cmp #ANIMAL_WIDTH       ; To its left is a huge number, so no as well
        bcs @next
        lda thing_y,x
        clc
        adc #4                  ; The pea's own height
        sec
        sbc raider_y,y
        cmp #ALIEN_HEIGHT + 4
        bcs @next
        jsr remove_thing
        tya
        tax
        jmp pop_raider
@next:  dey
        bpl @raider

        jsr alien_at
        bcc @done
        jsr remove_thing
        tya
        tax
        lda #POP
        jsr play_effect
        txa
        lsr
        lsr
        lsr
        pha
        jsr pop_alien
        pla
        tay
        lda alien_points,y
        ldx #0
        jmp add_score
@done:  rts

alien_points:
        .byte $40, $30, $20, $10

; Slime.

; Some alien drops some, if it is time and there is room.
drop_slime:
        lda next_slime
        beq :+
        dec next_slime
        rts
:       lda aliens
        beq @done
        ldx #FIRST_TURNIP-1
:       lda thing_kind,x
        beq @found
        dex
        cpx #FIRST_SLIME
        bcs :-
@done:  rts
@found: stx index
        jsr pick_alien
        ldx index
        clc
        adc #2                  ; From its middle, moved to fit in one tile
        and #%11111100
        sta thing_x,x
        tya
        asl
        asl
        asl
        adc #8                  ; Carry is clear
        sta thing_y,x
        lda #SLIME
        sta thing_kind,x
        jsr random
        and #31
        clc
        adc slime_wait
        sta next_slime
        rts

move_slime:
        inc thing_y,x
        inc thing_y,x
        lda thing_y,x
        cmp #SOIL_LINE - 6
        bcs @gone               ; Into the soil
        cmp #MOLE_LINE
        bcc @done
        lda ducking
        bne @done
        lda dizzy
        bne @done
        jsr touching_mole
        bcs @done
        lda #DIZZY_TURNS
        sta dizzy
        lda #DIZZY
        jsr play_effect
@gone:  jmp remove_thing
@done:  rts

DIZZY_TURNS = 50

; Is thing X level with the mole's body? Carry is clear if so.
touching_mole:
        lda thing_x,x
        clc
        adc #3                  ; From overlapping by one pixel on the left
        sec
        sbc mole_x
        cmp #ANIMAL_WIDTH + 3   ; to one on the right
        rts

; Turnips.

; Raider X lets go of its turnip. Each raider has its own place for one. Keeps X.
drop_turnip:
        lda raider_x,x
        clc
        adc #2                  ; From its middle
        sta thing_x + FIRST_TURNIP,x
        lda raider_y,x
        clc
        adc #8
        sta thing_y + FIRST_TURNIP,x
        lda #0
        sta thing_time + FIRST_TURNIP,x
        lda #TURNIP
        sta thing_kind + FIRST_TURNIP,x
        jsr random
        and #1                  ; LEFT or RIGHT
        sta tumble_way,x
        rts

; A turnip tumbles to one side as it falls. If it fell straight, it would always
; land on whoever shot it down.
move_turnip:
        inc thing_time,x
        lda thing_time,x
        lsr
        bcc @fall               ; Sideways every other turn
        lda tumble_way - FIRST_TURNIP,x
        beq @left
        inc thing_x,x
        lda thing_x,x
        cmp #160 - 4
        bcc @fall
        dec tumble_way - FIRST_TURNIP,x ; Turn back at the edge. RIGHT is 1
        bcs @fall               ; Always
@left:  dec thing_x,x
        bne @fall
        inc tumble_way - FIRST_TURNIP,x

@fall:  lda thing_time,x        ; The longer it falls, the faster it goes
        lsr
        lsr
        lsr
        lsr
        cmp #3
        bcc :+
        lda #2
:       sec                     ; One more
        adc thing_y,x
        sta thing_y,x
        cmp #MOLE_LINE - 4
        bcc @done
        jsr touching_mole
        bcc @caught
        lda thing_y,x
        cmp #SOIL_LINE - 8
        bcc @done
        lda #SOIL_LINE - 8      ; Splat
        sta thing_y,x
        lda thing_x,x           ; It has only one picture, so move it to the
        clc                     ; nearest tile
        adc #2
        and #%11111100
        sta thing_x,x
        lda #SPLAT
        sta thing_kind,x
        lda #40
        sta thing_time,x
        lda #SQUASHED
        jsr play_effect
        jmp say_squashed
@done:  rts
@caught:
        jsr remove_thing
        jsr plant_turnip
        lda #$00
        ldx #$01
        jsr add_score
        lda #CAUGHT
        jsr play_effect
        jmp say_caught
