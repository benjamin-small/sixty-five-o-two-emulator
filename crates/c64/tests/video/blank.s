; The screen is switched off, so nothing is fetched and the processor is never
; paused. The stripes show that it runs at full speed.
.include "common.inc"
test:   lda #$0B
        sta control_1
:       jsr sync
        ldx #0
        ldy #0
:       sty border
        iny
        sty border
        iny
        nop
        dex
        bne :-
        ldx #14
        stx border
        jsr finish
        jmp :--
