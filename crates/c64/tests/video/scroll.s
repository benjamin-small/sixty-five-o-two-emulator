; Scrolled 5 pixels right and 1 up, with 38 columns and 24 rows. A pattern in
; the last byte of the chip's memory shows where it has no characters to draw.
.include "common.inc"
test:   lda #$12
        sta control_1
        lda #$05
        sta control_2
        lda #$AA
        sta $3FFF
:       jsr sync
        jsr finish
        jmp :-
