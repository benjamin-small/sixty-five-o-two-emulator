; Draws everything once, in the dark before the first picture. After that only the story
; moves, and not a byte of it has to be copied for that.

; The chip's memory is laid out like a screen: 32 tiles in a row. The window takes the first 20
; of each, and has the glass and the bank for each of its tiles there.
give_glass:
        lda #<glass_map
        sta from
        lda #>glass_map
        sta from+1
        lda #<CHIP_MEMORY
        sta to
        lda #>CHIP_MEMORY
        sta to+1
        ldx #WINDOW_ROWS + 2
@row:   ldy #WINDOW_WIDTH - 1
:       lda (from),y
        sta (to),y
        dey
        bpl :-
        lda from
        clc
        adc #WINDOW_WIDTH
        sta from
        bcc :+
        inc from+1
:       jsr next_row
        dex
        bne @row
        rts

; Go to the next row of the chip's memory.
next_row:
        lda to
        clc
        adc #32
        sta to
        bcc :+
        inc to+1
:       rts

; Which tile goes where, on the console's own screen. They are counted from 0 in each third.
draw_window:
        lda #$20
        sta PICTURE_ADDRESS
        lda #0
        sta PICTURE_ADDRESS
        ldx #0
@third: lda #0
        sta temp
@row:   ldy #WINDOW_WIDTH
:       lda temp
        sta PICTURE_DATA
        inc temp
        dey
        bne :-
        ldy #32 - WINDOW_WIDTH  ; The story will be in front of this
        jsr draw_nothing
        inx
        cpx #WINDOW_ROWS
        beq @text
        cpx #10
        beq @third
        cpx #20
        beq @third
        bne @row

@text:  ldx #0                  ; A line of text below it, and an empty one
:       lda who_helps,x
        sta PICTURE_DATA
        inx
        cpx #WINDOW_WIDTH
        bne :-
        ldy #32 - WINDOW_WIDTH + 32
        ; Carry on into draw_nothing.

draw_nothing:
        lda #0
:       sta PICTURE_DATA
        dey
        bne :-
        rts

who_helps:
        .byte "  A  COLORS BY      "
NAME_AT = $2000 + WINDOW_ROWS * 32 + 15

; Say whose colors these are.
name_helper:
        lda #>NAME_AT
        sta PICTURE_ADDRESS
        lda #<NAME_AT
        sta PICTURE_ADDRESS
        ldx #0
        lda help
        bne :+
        ldx #4
:       ldy #4
:       lda helpers,x
        sta PICTURE_DATA
        inx
        dey
        bne :-
        rts

helpers:
        .byte "CHIP", "NES "
