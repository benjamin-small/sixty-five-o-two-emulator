; The same changes of color as in stripes.s, with sprites on every line. They
; start and end at different places, so that lines have all kinds of groups of
; them, on lines with new characters and without. Each stripe shows how long the
; processor was held up.
.include "common.inc"
.include "sprites.inc"
test:   make_sprites
        ldx #15
:       lda where,x
        sta places,x
        dex
        bpl :-
        lda #0
        sta high_places
        lda #%10100100
        sta tall
        lda #$FF
        sta sprites_on
again:  jsr line_up
        ldx #100
:       .repeat 6
            inc border
            inc background
            dec border
            dec background
        .endrepeat
        dex
        beq :+
        jmp :-
:       ldx #14
        stx border
        ldx #6
        stx background
        jsr finish
        jmp again
where:  .byte  40,  60,  70, 100, 100, 118, 130, 140, 160,  80, 190, 135, 220, 50, 250, 170
