; Sprites placed where the chip is busy fetching them, which is beyond the right
; border, so the side borders are opened. The place moves by one on each line, in
; one color and then in multicolor. The first sprite is cut short and the second,
; which is fetched later, isn't at first.
;
; The screen is off while line 48 decides whether there will be text, and on
; again before the top border ends. So there are no rows of text to fetch, and
; every line takes the processor the same time.
.include "common.inc"
.include "sprites.inc"
FIRST = 60                      ; The line before the first
COUNT = 126
START = 7                       ; Puts the change of width on cycle 56
PAD   = 5                       ; Makes each turn a line long, with two sprites
test:   make_sprites
        lda #0
        sta $3FFF
        lda #%11
        sta sprites_on
        sta high_places
        sta tall
        lda #FIRST-1
        sta places+1
        sta places+3
frame:  jsr line_up
        lda #$0B
        sta control_1
:       bit control_1           ; Its top bit is set on lines past 255
        bmi :-
        ldx #49
:       cpx line
        bne :-
        lda #$1B
        sta control_1
        ldx #FIRST
:       cpx line
        bne :-
        jmp rows
.align 256
rows:   ldy #START
:       dey
        bne :-
        ldx #0
row:    dec control_2           ; 38 columns, just as 40 would have ended
        inc control_2
        lda next_across,x
        sta places
        sta places+2
        lda next_down,x         ; Start again when it is done
        sta places+1
        sta places+3
        lda next_several,x
        sta several
        wait PAD
        inx
        cpx #COUNT
        bne row
        lda #FIRST-1
        sta places+1
        sta places+3
        jsr finish
        jmp frame
.align 256
next_across:                    ; From 336 to 399
        .repeat COUNT, n
        .byte <(336 + (n .mod 64))
        .endrepeat
next_down:
        .repeat COUNT, n
        .byte FIRST - 1 + 42 * ((n + 32) / 42)
        .endrepeat
.align 256
next_several:
        .repeat COUNT, n
        .byte %11 * ((n / 64) .mod 2)
        .endrepeat
