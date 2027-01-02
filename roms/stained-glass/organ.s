; The organ has three parts. The chip's two pulses play the upper ones, and the console's
; triangle is the pedal. That leaves four of the console's voices, which a game would use for
; everything else.

.include "notes.inc"
name_notes 2, 5                 ; Five octaves, and C2 is 0
SAME = $FF                      ; Go on with the note from before

; The console's triangle
TRIANGLE_ON    = $4008
TRIANGLE_PITCH = $400A
TRIANGLE_START = $400B

BEAT = 46                       ; Pictures, so 78 beats in a minute

start_organ:
        lda #%10111010          ; High for half of each wave, and always as loud: 10 of 15
        sta CHIP_PULSES
        lda #%01110111          ; A quarter sounds thinner, and this is softer: 7
        sta CHIP_PULSES+4
        lda #%00000011          ; Both of them on
        sta CHIP_PULSES_ON
        lda #%11111111          ; The triangle sounds for as long as we like
        sta TRIANGLE_ON
        lda #%00000100
        sta VOICES_ON
        lda #0
        sta chord_at
        lda #1
        sta chord_left
        rts

; Once for every picture: play the next chord, if it is time.
play_organ:
        dec chord_left
        bne @done
        ldy chord_at
        lda music,y
        bne :+
        tay                     ; A chord of no length is the end. Start again
        lda music,y
:       sta chord_left
        lda music+1,y
        ldx #0
        jsr play_pulse
        lda music+2,y
        ldx #4
        jsr play_pulse
        lda music+3,y
        cmp #SAME
        beq :+
        clc                     ; The triangle plays an octave lower than a pulse does with
        adc #12                 ; the same number, so ask for one higher
        jsr find_pitch
        lda pitch
        sta TRIANGLE_PITCH
        lda pitch+1
        sta TRIANGLE_START
:       iny
        iny
        iny
        iny
        sty chord_at
@done:  rts

; Play note A on one of the chip's pulses. X is how far its registers are from the first's.
play_pulse:
        cmp #SAME
        beq @done
        jsr find_pitch
        lda pitch
        sta CHIP_PULSES+2,x
        lda pitch+1
        sta CHIP_PULSES+3,x     ; This is what starts it
@done:  rts

; Work out what makes note A. An octave up, a wave takes half as long. So it is enough to know
; the lowest twelve. Leaves X and Y alone.
find_pitch:
        stx temp
        ldx #0
@octave:
        cmp #12
        bcc @found
        sbc #12
        inx
        bne @octave
@found: stx to                  ; How many times to halve it
        asl a                   ; Two bytes for each note
        tax
        lda lowest+1,x
        sta pitch+1
        lda lowest,x
        ldx to
        beq @whole
:       lsr pitch+1
        ror a
        dex
        bne :-
@whole: sta pitch
        ldx temp
        rts

; A pulse counts this many cycles, and one more, sixteen times for every wave.
;               C2   C#2    D2   Eb2    E2    F2   F#2    G2   Ab2    A2   Bb2    B2
lowest: .word 1709, 1613, 1523, 1437, 1356, 1280, 1208, 1140, 1076, 1016,  959,  905

; The music was written for this. A chord is how many beats it lasts, then its notes from the
; highest down.
.macro chord beats, upper, lower, pedal
        .byte (beats) * BEAT, upper, lower, pedal
.endmacro

music:
        chord 2, C5,  A4,   F3
        chord 1, A4,  F4,   SAME
        chord 1, Bb4, G4,   E3
        chord 1, C5,  A4,   F3
        chord 1, D5,  F4,   Bb2
        chord 2, C5,  SAME, A2
        chord 1, Bb4, G4,   G2
        chord 1, A4,  F4,   D3
        chord 1, G4,  C4,   E3
        chord 1, A4,  SAME, F3
        chord 4, G4,  E4,   C3

        chord 1, G4,  E4,   C3
        chord 1, A4,  F4,   F3
        chord 2, Bb4, G4,   E3
        chord 1, A4,  F4,   F3
        chord 1, Bb4, E4,   G3
        chord 2, C5,  F4,   A3
        chord 1, D5,  SAME, Bb3
        chord 1, C5,  SAME, A3
        chord 1, Bb4, D4,   G3
        chord 1, G4,  E4,   C3
        chord 4, F4,  A3,   F2

        chord 1, F4,  A3,   D3
        chord 1, G4,  Bb3,  E3
        chord 2, A4,  Cs4,  A2
        chord 1, Bb4, D4,   G2
        chord 1, A4,  SAME, F2
        chord 2, G4,  Cs4,  E2
        chord 1, F4,  D4,   D3
        chord 1, E4,  C4,   A2
        chord 1, D4,  A3,   F2
        chord 1, SAME, B3,  G2
        chord 2, E4,  C4,   C3
        chord 2, G4,  E4,   Bb2

        chord 2, C5,  F4,   A2
        chord 1, A4,  SAME, F2
        chord 1, Bb4, G4,   E2
        chord 1, C5,  A4,   F2
        chord 1, D5,  F4,   Bb2
        chord 2, F5,  A4,   D3
        chord 1, E5,  G4,   C3
        chord 1, D5,  Bb4,  G2
        chord 1, C5,  A4,   C3
        chord 1, Bb4, E4,   SAME
        chord 4, A4,  F4,   F2
        .byte 0
        .assert * - music < 256, error, "the music is too long for one register"
