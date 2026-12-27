; Changes the border and background as fast as it can for the whole frame. Each
; change shows exactly when the processor made it, so this also checks how long
; it is paused while characters are fetched.
.include "common.inc"
test:   jsr sync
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
        jmp test
