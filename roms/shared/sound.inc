; How a tune or an effect is written down. `sound.s` plays it.
;
; The NES's sound chip has four voices for a program to play: two pulses, a triangle
; and noise. (A fifth plays recordings, which our games don't use.) A list of what one
; voice does is called a track here, and has these in it:
;
;       tone HALF | STEADY | 5, 6       ; What the notes after this sound like
;       slide 0                         ; What the chip does to their pitch
;       note G4, 14                     ; A note, for this many pictures
;       note REST, 14                   ; Silence, for as long
;       go_to somewhere                 ; Go on from there, often the start again
;       stop                            ; The end. The voice is free again
;
; There are 60 pictures in a second. A track has to end with `go_to` or `stop`.

; The voices, in the chip's own order
PULSE_1  = 0
PULSE_2  = 1
TRIANGLE = 2
NOISE    = 3
VOICES   = 4

; A note's number is how far it is above the lowest C. `Fs4` is F sharp and `Bb4` is B
; flat, both in the octave that starts at middle C.
.repeat 5, i
        .ident(.sprintf("C%d",  i + 2)) = i * 12
        .ident(.sprintf("Cs%d", i + 2)) = i * 12 + 1
        .ident(.sprintf("D%d",  i + 2)) = i * 12 + 2
        .ident(.sprintf("Eb%d", i + 2)) = i * 12 + 3
        .ident(.sprintf("E%d",  i + 2)) = i * 12 + 4
        .ident(.sprintf("F%d",  i + 2)) = i * 12 + 5
        .ident(.sprintf("Fs%d", i + 2)) = i * 12 + 6
        .ident(.sprintf("G%d",  i + 2)) = i * 12 + 7
        .ident(.sprintf("Ab%d", i + 2)) = i * 12 + 8
        .ident(.sprintf("A%d",  i + 2)) = i * 12 + 9
        .ident(.sprintf("Bb%d", i + 2)) = i * 12 + 10
        .ident(.sprintf("B%d",  i + 2)) = i * 12 + 11
.endrepeat
; The noise has no notes, but 16 speeds, from HISS+0 for a hiss to HISS+15 for a
; rumble. Each of them can buzz instead.
HISS = 60
BUZZ = 76

; Everything from here up isn't a note.
REST  = $7F
TONE  = $80
SLIDE = $81
GO_TO = $82
STOP  = $83

; The first number of `tone` goes straight to the voice's first register. For a pulse
; or the noise that is how loud it is, from 0 to 15, and these. The shape is how much
; of each wave is high, which only a pulse has. Less of it sounds thinner.
EIGHTH  = %00000000
QUARTER = %01000000
HALF    = %10000000
STEADY  = %00110000             ; Stay as loud as I say, for as long as I like
; Without STEADY, the chip starts the note as loud as it can and fades it by itself,
; and 0 to 15 is how slowly.
;
; The second number is for `sound.s`: how many pictures until the voice gets one step
; quieter, or 0 to leave it alone. That is how a note that starts quietly can fade,
; which the chip can't do.
;
; The triangle is always as loud. Its number is how long a note sounds, in quarters of
; a picture, or HOLD.
HOLD = %11111111

.macro note pitch, pictures
        .assert pitch <= REST && pictures > 0 && pictures < 256, error, "not a note"
        .byte pitch, pictures
.endmacro
; Up to eight notes on a line, which is easier to read as music. Lengths are in steps,
; and STEP is how many pictures a step takes.
.macro bar pitch, steps, p2, s2, p3, s3, p4, s4, p5, s5, p6, s6, p7, s7, p8, s8
        .ifnblank pitch
            note pitch, (steps) * STEP
            bar p2, s2, p3, s3, p4, s4, p5, s5, p6, s6, p7, s7, p8, s8
        .endif
.endmacro
.macro tone first, fade
        .byte TONE, first, fade
.endmacro
.macro slide how
        .byte SLIDE, how
.endmacro
.macro go_to place
        .byte GO_TO
        .addr place
.endmacro
.macro stop
        .byte STOP
.endmacro
