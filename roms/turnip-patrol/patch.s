; The turnip patch.

; Draw the soil on both screens, and color every row. Nothing here moves.
draw_scenery:
        ldx #0
        lda #BLANK
:       sta SCREEN_A,x
        sta SCREEN_A+$100,x
        sta SCREEN_A+$200,x
        sta SCREEN_A+$2E8,x
        sta SCREEN_B,x
        sta SCREEN_B+$100,x
        sta SCREEN_B+$200,x
        sta SCREEN_B+$2E8,x
        inx
        bne :-
        ldy #24
:       lda row_colors,y
        jsr color_row
        dey
        bpl :-
        ldx #39
:       txa
        and #3
        clc
        adc #SOIL_TILE
        sta SCREEN_A + 23*40,x
        sta SCREEN_B + 23*40,x
        dex
        bpl :-
        rts

row_colors:
        .byte WHITE             ; The status line
.repeat 20
        .byte GREEN + MULTI     ; Sky
.endrepeat
        .byte GREEN + MULTI     ; Leaves
        .byte PURPLE + MULTI    ; Turnips
        .byte RED + MULTI       ; Soil
        .byte YELLOW            ; Messages

; A turnip in every spot.
fill_patch:
        ldx #SPOTS-1
:       lda #1
        sta patch,x
        lda #2
        sta spot_stale,x
        dex
        bpl :-
        rts

; Remove the turnip in spot Y.
take_turnip:
        lda #0
        beq set_spot            ; Always

; After clearing a fleet, a lost turnip grows back.
grow_turnip:
; Put a turnip in an empty spot, if there is one.
plant_turnip:
        ldy #SPOTS-1
:       lda patch,y
        beq @empty
        dey
        bpl :-
        rts
@empty: lda #1
set_spot:
        sta patch,y
        lda #2
        sta spot_stale,y
        rts

; Put the spots that have changed on the hidden screen.
draw_patch:
        ldx #SPOTS-1
@spot:  lda spot_stale,x
        beq @next
        dec spot_stale,x
        ldy #TURNIP_TILE
        lda patch,x
        bne :+
        ldy #HOLE_TILE
:       sty code
        lda spot_x,x
        ldy #PATCH_ROW
        jsr find_cell
        ldy #0
        lda code
        sta (cell),y
        iny
        clc
        adc #2
        sta (cell),y
        ldy #40
        sbc #0                  ; Carry is clear, so this takes 1 away
        sta (cell),y
        iny
        adc #1                  ; Carry is set, so this adds 2
        sta (cell),y
@next:  dex
        bpl @spot
        rts

spot_x:
.repeat SPOTS, i
        .byte (i*5 + 1) * 4
.endrepeat
