; What the train sounds like. There is no tune, as the train is the rhythm.
;
; `sound.inc` says how a sound is written, and `sound.s` plays them.

LOUD_BEAT  = 0                  ; What to put in A for `play_effect`
SOFT_BEAT  = 1
OPEN       = 2
SHUT       = 3
SQUEAL     = 4
NO_SQUEAL  = 5
CHIME      = 6

effect_voice:
        .byte NOISE, NOISE, NOISE, NOISE, PULSE_2, PULSE_2, PULSE_1
effect_low:
        .byte <loud_beat, <soft_beat, <open_sound, <shut_sound, <squeal, <silence, <chime
effect_high:
        .byte >loud_beat, >soft_beat, >open_sound, >shut_sound, >squeal, >silence, >chime

; Steam leaves the engine twice for each turn of its wheels, which is every 32 pixels.
; At full speed that is every eight pictures, so a beat has to be over by then.
loud_beat:
        tone STEADY | 8, 1
        note HISS+10, 7
        stop
soft_beat:
        tone STEADY | 5, 1
        note HISS+9, 7
        stop

; The doors let out some air, and stop with a clunk.
open_sound:
        tone STEADY | 5, 6
        note HISS+2, 24
        tone STEADY | 8, 1
        note HISS+13, 8
        stop
shut_sound:
        tone STEADY | 4, 0
        note HISS+3, 10
        tone STEADY | 9, 1
        note HISS+14, 9
        stop

; Brakes. This one never stops by itself, so NO_SQUEAL takes its place when they are let
; go, and that is silence.
squeal: tone EIGHTH | STEADY | 2, 0
@again: note A6, 3
        note Bb6, 2
        go_to @again

; Three notes to say that the doors are open. The last one is left to fade.
chime:  tone HALF | STEADY | 8, 5
        note A5, 14
        note D5, 14
        tone HALF | STEADY | 8, 8
        note E5, 64
        stop

; After every turn on the way: does the train make another sound now?
make_noises:
        lda position            ; Bit 5 changes every 32 pixels
        eor beat_at
        and #%00100000
        beq @brakes
        lda position
        sta beat_at
        and #%01000000          ; Every other beat is louder
        beq :+
        lda #SOFT_BEAT
:       jsr play_effect         ; LOUD_BEAT is 0

@brakes:
        ldx #NO_SQUEAL          ; The brakes are only heard if there is something to
        lda speed               ; slow down
        ora speed_part
        beq @squeal
        lda buttons
        and #BUTTON_B | BUTTON_LEFT
        beq @squeal
        ldx #SQUEAL
@squeal:
        cpx squealing           ; Only when that changes
        beq @done
        stx squealing
        txa
        jmp play_effect
@done:  rts
