; Pictures drawn dot by dot, in both color modes and scrolled, then the mixtures of
; modes that show black, then characters. Each band starts between two lines.
.include "common.inc"
bitmap = $2000
test:   lda #2
        sta background+1
        lda #7
        sta background+2
        lda #<bitmap            ; Every byte in turn, in a new order in each page
        sta pointer
        lda #>bitmap
        sta pointer+1
        ldx #32
        ldy #0
dots:   tya
        eor pointer+1
        sta (pointer),y
        iny
        bne dots
        inc pointer+1
        dex
        bne dots

frame:  jsr sync
        ldx #0
bands:  lda starts,x
:       cmp line                ; Now on the line before the band
        bne :-
        lda controls_1,x
        ldy #7
:       dey                     ; 34 cycles, to get past the picture
        bne :-
        sta control_1
        lda controls_2,x
        sta control_2
        lda places,x
        sta memory
        inx
        cpx #starts_end - starts
        bne bands
        jsr finish
        jmp frame

starts:     .byte  40,  74,  98, 122, 146, 162, 178, 194, 218
starts_end:
controls_1: .byte $3B, $3B, $3B, $3B, $7B, $7B, $5B, $1B, $3B
controls_2: .byte $08, $18, $1D, $0B, $08, $18, $18, $08, $08
places:     .byte $18, $18, $18, $18, $18, $18, $14, $14, $18
