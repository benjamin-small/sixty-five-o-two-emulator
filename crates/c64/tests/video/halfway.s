; Switches between 24 and 25 rows as fast as it can near the top and bottom, and between
; 38 and 40 columns in between. Each border opens or closes if any switch lands right.
.include "common.inc"
test:   lda #$69
        sta $3FFF
        lda #$1F                ; Scrolled down 7, so the first row is at line 55
        sta control_1
frame:  jsr sync
        ldy #25                 ; Get to line 47
:       ldx #35
:       dex
        bne :-
        dey
        bne :--
        lda #$1F                ; 25 rows
        ldx #$17                ; 24 rows
        jsr rows
        lda #$08                ; 40 columns
        ldx #$00                ; 38 columns
        ldy #152
:       .repeat 8
            sta control_2
            stx control_2
        .endrepeat
        nop
        dey
        bne :-
        sta control_2
        lda #$1F
        ldx #$17
        jsr rows
        jsr finish
        jmp frame

rows:   ldy #11
:       .repeat 6
            sta control_1
            stx control_1
        .endrepeat
        nop
        dey
        bne :-
        rts
