; How a tune or an effect for the C64's sound chip is written down. `sid.s` plays it.
; docs/sound-c64.md explains the chip.
;
; It has three voices. A list of what one does is called a track here, and has these in it:
;
;       like CHIME              ; What the notes after this sound like
;       slide <-2               ; How their pitch moves
;       note G4, 14             ; A note, for this many turns
;       note KEEP, 14           ; More of the same note
;       note REST, 14           ; Let go of it. It fades as its instrument says
;       go_to somewhere         ; Go on from there, often the start again
;       stop                    ; The end. The voice is free again
;
; There are 50 turns in a second. A track has to end with `go_to` or `stop`.

VOICES = 3

.include "notes.inc"
name_notes 1, 6                 ; Six octaves, and C1 is 0
NOTES = 6 * 12

KEEP  = $7E
REST  = $7F
; Everything from here up isn't a note.
LIKE  = $80
SLIDE = $81
GO_TO = $82
STOP  = $83

; Only one voice starts a note in each turn, so shorter ones could fall behind.
SHORTEST = 3

.macro note pitch, turns
        .assert pitch < NOTES || pitch = KEEP || pitch = REST, error, "not a note"
        .assert turns >= SHORTEST && turns < 128, error, "too short or too long"
        .byte pitch, turns
.endmacro
; Up to eight notes on a line, which is easier to read as music. Lengths are in steps,
; and STEP is how many turns a step takes.
.macro bar pitch, steps, p2, s2, p3, s3, p4, s4, p5, s5, p6, s6, p7, s7, p8, s8
        .ifnblank pitch
            note pitch, (steps) * STEP
            bar p2, s2, p3, s3, p4, s4, p5, s5, p6, s6, p7, s7, p8, s8
        .endif
.endmacro
.macro like what
        .byte LIKE, what
.endmacro
; Add this to the high byte of the pitch in every turn after the first: 15 waves a second
; for each 1. A slide down has to start high enough, as below 0 it comes out at the top.
; There is no time to check that here, so a test does. Only effects can slide, and only a
; tune can use KEEP and REST.
.macro slide by
        .byte SLIDE, by
.endmacro
.macro go_to place
        .byte GO_TO
        .addr place
.endmacro
.macro stop
        .byte STOP
.endmacro

; The waves
TRIANGLE = %00010000
SAWTOOTH = %00100000
PULSE    = %01000000
NOISE    = %10000000
HELD     = %00000001            ; Add this to start a note, and take it off to let go

; What a program's notes can sound like is in a list called `instruments`, one line for
; each. `like` says how far down it one is. A line has a wave, and then numbers from 0 to
; 15:
;
;   width           how much of a pulse is low. 8 is half of it. The other waves have none
;   rise            how slowly a note starts: 1 is 8 ms, 9 is 250 ms and 15 is 8 seconds.
;                   0 is too quick: see below
;   fall            how slowly it falls after that: 0 is 6 ms, 9 is 750 ms, 15 is 24 s
;   hold            the level where it stops falling. 15 is as loud as it gets
;   fade            how slowly it fades once it is let go, as for `fall`
;
; An effect should have a `hold` and `fade` of 0. Then it fades by itself, and the voice
; is ready for another at once.
;
; Why not 0? The chip counts cycles up to a number that says how fast the level moves, and
; for the first cycle of a note it goes by `fall`. With a `rise` of 0 the count goes up to
; 9. If it gets there in that first cycle, nothing notices. Then it goes on to 32,768 and
; round again, and the note is 33 ms late. A larger number is still ahead of it.
.macro instrument wave, width, rise, fall, hold, fade
        .assert rise > 0, error, "some notes would start late"
        .byte wave, width, rise << 4 | fall, hold << 4 | fade
.endmacro
