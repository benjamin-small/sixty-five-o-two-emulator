; Opens the borders. The top and bottom ones never close, as there are 24 rows when the
; chip looks for the end of 25, and the other way round. The side ones stay open on
; each line where the right moment is hit.
.include "common.inc"
LEAD = 31                       ; To reach the right cycle
test:   lda #$96                ; Shows where the borders were
        sta $3FFF
frame:  jsr sync
        ldy #15                 ; Get to line 17
:       ldx #35
:       dex
        bne :-
        dey
        bne :--
        jmp sides
.align 256
sides:  wait LEAD
        ldx #16
:       lda #0                  ; 2: 38 columns, once 38 are past and before 40 are
        sta control_2           ; 4
        lda #8                  ; 2
        sta control_2           ; 4
        wait 46
        dex                     ; 2
        bne :-                  ; 3, making 63
        lda #249
:       cmp line
        bne :-
        lda #$13                ; 24 rows, too late to end them
        sta control_1
        lda #255
:       cmp line
        bne :-
        lda #$1B
        sta control_1
        jsr finish
        jmp frame
