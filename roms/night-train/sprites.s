; Drawing what isn't in the background: the people, the smoke, and the train on the
; map. The video chip has 64 sprites of 8 by 8 pixels.

MARKER = 4                      ; Pictures from `sprite-tiles.s`
SMOKE  = 12

CHIMNEY_X = 171
CHIMNEY_Y = 126

draw_sprites:
        ldx #0
        lda #$FF                ; Put them all below the picture
:       sta SPRITES,x
        inx
        inx
        inx
        inx
        bne :-
        stx sprite_at
        jsr draw_marker
        jsr draw_people
        jmp draw_smoke

; A sprite at X and Y, with picture A and colors `temp`.
draw_sprite:
        pha
        tya
        ldy sprite_at
        sta SPRITES,y
        pla
        sta SPRITES+1,y
        lda temp
        sta SPRITES+2,y
        txa
        sta SPRITES+3,y
        iny
        iny
        iny
        iny
        sty sprite_at
        rts

; Where the train is on the map. A tile there is 512 pixels of the line, so a pixel
; there is 64.
draw_marker:
        lda mode
        cmp #DRIVING
        bne @done
        lda position
        asl a
        lda position+1
        rol a                   ; Divide by 128, then by 2 again. The first stop is
        sta temp                ; 256 pixels along, which is 4 here
        lda position
        asl a
        asl a
        lda temp
        rol a
        clc
        adc #3 * 8 - 4 - 1
        tax
        lda #3
        sta temp
        ldy #22
        lda #MARKER
        jmp draw_sprite
@done:  rts

draw_people:
        ldx people_stop
        jsr find_to_go
        ldx #0
@next:  cpx people
        beq @done
        lda person_y,x
        beq @skip
        lda person_x,x          ; Where they are if the train had stopped there
        clc
        adc to_go
        sta from
        lda to_go+1
        adc #0
        bne @skip               ; Out of sight
        lda from
        cmp #249
        bcs @skip
        jsr draw_person
@skip:  inx
        bne @next
@done:  ldx next_stop
        cpx #STOPS
        bcs :+
        jmp find_to_go
:       rts

draw_person:
        txa
        pha
        and #1                  ; Every other one has a hat, and another coat
        sta temp
        asl a
        sta count
        lda doors
        beq @still
        lda door_clock
        lsr a
        lsr a
        lsr a
        and #1
        ora count
        sta count
@still: lda person_y,x
        tay
        ldx from
        lda count
        jsr draw_sprite
        pla
        pha
        tax
        lda person_y,x
        clc
        adc #8
        tay
        ldx from
        lda count
        ora #8                  ; The legs
        jsr draw_sprite
        pla
        tax
        rts

; A puff of smoke rises, grows, and is left behind.
clear_smoke:
        ldx #PUFFS - 1
        lda #0
:       sta puff_age,x
        dex
        bpl :-
        rts

move_smoke:
        ldx #PUFFS - 1
@next:  lda puff_age,x
        beq @none
        inc puff_age,x
        cmp #48
        bcc :+
        lda #0
        sta puff_age,x
        beq @none
:       lda frame
        lsr a
        bcc :+
        dec puff_y,x
        lda speed               ; Half as fast as the ground
        beq :+
        eor #$FF
        sec
        adc puff_x,x
        sta puff_x,x
:       nop
@none:  dex
        bpl @next

        lda speed               ; The faster it goes, the more there is
        ora #1
        sta temp
        lda puff_wait
        sec
        sbc temp
        sta puff_wait
        bcs @done
        lda #28
        sta puff_wait
        ldx puff_next
        inx
        cpx #PUFFS
        bcc :+
        ldx #0
:       stx puff_next
        lda #1
        sta puff_age,x
        lda #CHIMNEY_X
        sta puff_x,x
        lda #CHIMNEY_Y
        sta puff_y,x
@done:  rts

draw_smoke:
        lda #2
        sta temp
        ldx #PUFFS - 1
@next:  lda puff_age,x
        beq @none
        lsr a
        lsr a
        lsr a
        lsr a
        ora #SMOKE
        sta count
        txa
        pha
        lda puff_y,x
        tay
        lda puff_x,x
        tax
        lda count
        jsr draw_sprite
        pla
        tax
@none:  dex
        bpl @next
        rts
