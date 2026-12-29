; All eight sprites, overlapping each other and the text: small, in more colors,
; wide, tall and both, in front and behind, and partly under every border. They
; are used again in each of six bands.
.include "common.inc"
.include "sprites.inc"
test:   make_sprites
        lda #9
        sta background+1
        lda #13
        sta background+2

frame:  jsr line_up
        ldx #0
bands:  lda starts,x
:       cmp line
        bne :-
        lda controls,x          ; Before the line's first character
        sta control_2
        ldy #14                 ; Move the sprites down
        lda downs,x
:       sta places+1,y
        dey
        dey
        bpl :-
        ldy #14                 ; And across, closer together or further apart
        lda acrosses,x
:       sta places,y
        clc
        adc steps,x
        dey
        dey
        bpl :-
        lda highs,x
        sta high_places
        lda talls,x
        sta tall
        lda wides,x
        sta wide
        lda severals,x
        sta several
        lda behinds,x
        sta behind
        lda #$FF
        sta sprites_on
        inx
        cpx #downs - starts
        bne bands
        jsr finish
        jmp frame

starts:   .byte  20,  58,  88, 118, 172, 224 ; When no sprite is showing
downs:    .byte  34,  66,  96, 126, 180, 240
acrosses: .byte  16,  40, 100,  20,  30,   8
steps:    .byte  10,  26,  17,  30,  21,  34
highs:    .byte   0,   0,   0,   0, $81, $0F
talls:    .byte   0,   0,   0, $FF, $AA,   0
wides:    .byte   0,   0, $FF,   0, $CC, $F0
severals: .byte   0, $FF, $0F, $AA, $F0, $33
behinds:  .byte   0,   0, $55, $33, $FF,   0
controls: .byte $08, $08, $18, $08, $18, $08
