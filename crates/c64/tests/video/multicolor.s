; Multicolor text. Colors 8 to 15 give wide pixels in four colors; colors 0 to
; 7 look like standard text.
.include "common.inc"
test:   lda #$18
        sta control_2
        lda #2
        sta background+1
        lda #7
        sta background+2
:       jsr sync
        jsr finish
        jmp :-
