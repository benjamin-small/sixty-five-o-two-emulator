; Changes the scroll, the text mode and the character set partway across lines.
.include "common.inc"
test:   lda #2
        sta background+1
        lda #7
        sta background+2
        lda #9
        sta background+3
frame:  jsr sync
        ldx #8
:       ldy #200                ; Get into the picture
:       dey
        bne :-
        dex
        bne :--
        jmp lines_start
.align 256
lines_start:
        ldy #60
lines:  ldx #$0B                ; Scroll 3
        stx control_2
        wait 6
        ldx #$18                ; Multicolor
        stx control_2
        wait 7
        ldx #$0D                ; Scroll 5
        stx control_2
        ldx #$5B                ; Extended colors
        stx control_1
        wait 4
        ldx #$1B
        stx control_1
        ldx #$08
        stx control_2
        ldx #$14                ; Characters from ROM
        stx memory
        wait 9
        ldx #$1C
        stx memory
        dey
        bne lines
        jsr finish
        jmp frame
