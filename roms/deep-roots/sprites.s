; Drawing what moves. The video chip has 64 sprites of 8 by 8 pixels, and the mole
; and the creatures take four each.

TURNED = %01000000              ; Shows a sprite the other way round

mole_colors:
        .byte $36, $30, $17     ; Pink, white and brown

;             right left down up
mole_tiles:
        .byte 0,    0,   8,   16
crumb_tile = 24

draw_sprites:
        jsr hide_sprites
        lda bumped
        and #%00000100          ; Blink after a bump
        bne @creatures
        lda mole_x
        sta at_x
        lda mole_y
        sta at_y
        ldx facing
        lda mole_tiles,x
        sta at_tile
        lda walked
        ora digging
        and #%00001000          ; Another picture for every other step
        beq :+
        lda at_tile
        ora #4
        sta at_tile
:       lda #0
        cpx #LEFT
        bne :+
        lda #TURNED
:       sta at_look
        jsr draw_picture
        lda digging
        beq @creatures
        jsr draw_crumbs

@creatures:
        ldx creatures
@next:  dex
        bmi @done
        lda creature_x,x
        sta at_x
        lda creature_y,x
        sta at_y
        lda frame
        lsr a
        lsr a
        and #%00000100
        ora #CREATURE_TILES
        sta at_tile
        lda creature_way,x
        lsr a
        lda #1                  ; The second set of colors for sprites
        bcc :+
        ora #TURNED
:       sta at_look
        stx moving
        jsr draw_picture
        ldx moving
        jmp @next
@done:  rts

; Put all sprites below the picture.
hide_sprites:
        ldx #0
        stx sprite_at
        lda #$FF
:       sta SPRITES,x
        inx
        inx
        inx
        inx
        bne :-
        rts

; Four sprites that make a picture. The left two change places with the right two
; if it is turned.
draw_picture:
        lda at_y
        clc
        adc #31                 ; Below the status. They show a line late
        sta at_y
        bit at_look
        bvs @turned
        jsr draw_tile           ; Top left
        jsr right_8
        jsr draw_tile
        jsr down_8_left_8
        jsr draw_tile
        jsr right_8
        jmp draw_tile
@turned:
        jsr right_8
        jsr draw_tile
        jsr left_8
        jsr draw_tile
        jsr right_8
        lda at_y
        clc
        adc #8
        sta at_y
        jsr draw_tile
        jsr left_8
        jmp draw_tile

down_8_left_8:
        lda at_y
        clc
        adc #8
        sta at_y
left_8: lda at_x
        sec
        sbc #8
        sta at_x
        rts
right_8:
        lda at_x
        clc
        adc #8
        sta at_x
        rts

; One sprite, and go on to the next tile.
draw_tile:
        ldy sprite_at
        lda at_y
        sta SPRITES,y
        lda at_tile
        sta SPRITES+1,y
        lda at_look
        sta SPRITES+2,y
        lda at_x
        sta SPRITES+3,y
        iny
        iny
        iny
        iny
        sty sprite_at
        inc at_tile
        rts

; Soil flies out of where it is digging.
draw_crumbs:
        ldx facing
        lda way_x,x
        jsr times_16
        clc
        adc mole_x
        sta at_x
        lda way_y,x
        jsr times_16
        clc
        adc mole_y
        clc
        adc #31
        sec
        sbc digging             ; They start low and fly up
        clc
        adc #DIGGING_TIME
        sta at_y
        lda #crumb_tile
        sta at_tile
        lda #0
        sta at_look
        jsr draw_tile
        jsr right_8
        jmp draw_tile
