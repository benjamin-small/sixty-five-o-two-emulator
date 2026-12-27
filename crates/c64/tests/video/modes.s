; Switches multicolor and extended colors on and off partway across lines, at
; every horizontal scroll in turn.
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
        jmp start_lines
.align 256
start_lines:
        ldx #7                  ; The scroll
scrolls:
        txa
        ora #$08
        sta standard+1
        ora #$10
        sta multicolor+1
        ldy #8
lines:
standard:
        lda #$08
        sta control_2
multicolor:
        lda #$18
        sta control_2
        nop
        and #$0F
        sta control_2
        lda #$5B
        sta control_1
        ora #$10
        nop
        lda #$1B
        sta control_1
        nop
        ora #$10
        lda multicolor+1
        sta control_2
        dey
        bne lines
        dex
        bpl scrolls
        lda #$08
        sta control_2
        jsr finish
        jmp frame
