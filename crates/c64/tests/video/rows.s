; Scrolled as far as it goes, with all 25 rows showing, so that the lines with
; no characters are not hidden by the border.
.include "common.inc"
test:   lda #$1F
        sta control_1
        lda #$0B
        sta control_2
        lda #$CC
        sta $3FFF
:       jsr sync
        jsr finish
        jmp :-
