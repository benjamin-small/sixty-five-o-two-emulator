; New colors for a bitmap on every line. The vertical scroll changes on each one, so
; that the chip fetches a row of colors every time, from another part of memory. It
; only gets the bus after three cycles, so the first three places have wrong colors.
.include "common.inc"
screens = $4000                 ; Eight of them, in the second 16K
bitmap  = $6000
FIRST = 51                      ; The first line to do this on
LINES = 128
LEAD  = 64                      ; To reach the right cycle
test:   lda #2
        sta $DD00
        lda #0
        sta pointer
        lda #>screens
        sta pointer+1
        ldx #64                 ; Fill the whole 16K
        ldy #0
fill_16k:
        tya
        eor pointer+1
        sta (pointer),y
        iny
        bne fill_16k
        inc pointer+1
        dex
        bne fill_16k

frame:  jsr sync
        lda #$38                ; A bitmap, with no row due before line 56
        sta control_1
        lda #$18
        sta control_2
        ldy #40                 ; Get to line 50
:       ldx #22
:       dex
        bne :-
        nop
        dey
        bne :--
        jmp first
.align 256
first:  wait LEAD
lines:  lda places,y            ; 4
        sta memory              ; 4
        lda scrolls,y           ; 4
        sta control_1           ; 4, and paused until cycle 55
        iny                     ; 2
        cpy #LINES              ; 2
        bne lines               ; 3, making 23
        lda #$3B
        sta control_1
        jsr finish
        jmp frame

.align 256
places: .repeat LINES, at
            .byte ((at .mod 8) << 4) | $08
        .endrepeat
scrolls:
        .repeat LINES, at
            .byte $38 | ((FIRST + at) .mod 8)
        .endrepeat
