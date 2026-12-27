; An interrupt at line 100 changes the colors, and one at line 200 changes them
; back. The main program is a loop of one instruction, so the interrupt always
; arrives at the same moment.
.include "common.inc"
test:   lda #<handler
        sta $FFFE
        lda #>handler
        sta $FFFF
        jsr sync
        lda #100
        sta line
        lda #1
        sta $D01A
        sta $D019
        cli
        jmp *
handler:
        lda line
        cmp #150
        bcs :+
        lda #2
        sta border
        sta background
        lda #200
        sta line
        lsr $D019
        rti
:       lda #14
        sta border
        lda #6
        sta background
        lda #100
        sta line
        lsr $D019
        jsr finish
        rti
