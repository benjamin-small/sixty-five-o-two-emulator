; Extended color text: 64 characters, each on one of four backgrounds.
.include "common.inc"
test:   lda #$5B
        sta control_1
        lda #2
        sta background+1
        lda #5
        sta background+2
        lda #9
        sta background+3
:       jsr sync
        jsr finish
        jmp :-
