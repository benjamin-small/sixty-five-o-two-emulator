; What the game sounds like. `sid.inc` says how a sound is written down, and `sid.s` plays
; it.
;
; Each effect has a number, and a voice. If two want the same voice, the higher number
; has it.
BEAT     = 0                    ; And 1, 2 and 3: its four notes
SHOOT    = 4
RAID     = 5                    ; A raider sets off
POP      = 6                    ; An alien is hit
STOLEN   = 7                    ; A raider got away with a turnip
SQUASHED = 8
DIZZY    = 9                    ; Hit by slime
CAUGHT   = 10
CLEAR    = 11                   ; The last of a fleet is gone
OVER     = 12
START    = 13

effect_voice:
        .byte 2, 2, 2, 2, 0, 1, 1, 1, 2, 0, 0, 0, 0, 0
effect_low:
        .byte <beat_1, <beat_2, <beat_3, <beat_4, <shoot_sound, <raid_sound, <pop_sound
        .byte <stolen_sound, <squashed_sound, <dizzy_sound, <caught_sound, <clear_sound
        .byte <over_sound, <start_sound
effect_high:
        .byte >beat_1, >beat_2, >beat_3, >beat_4, >shoot_sound, >raid_sound, >pop_sound
        .byte >stolen_sound, >squashed_sound, >dizzy_sound, >caught_sound, >clear_sound
        .byte >over_sound, >start_sound

; The beat under the game: four low notes, over and over. The fewer aliens there are, the
; sooner the next one comes. Every alien makes it a turn later.
QUICKEST_BEAT = 10              ; Turns from one to the next, and one more for each alien

keep_beat:
        lda aliens
        beq @done
        dec next_beat
        bne @done
        clc
        adc #QUICKEST_BEAT
        sta next_beat
        lda beats
        and #3
        inc beats
        jmp play_effect         ; BEAT is 0, so this is one of its four notes
@done:  rts

;                          wave, width, rise, fall, hold, fade
instruments:
THUMP = * - instruments
        instrument     TRIANGLE,     0,    1,    6,    0,    0
PEW = * - instruments
        instrument        PULSE,     5,    1,    5,    0,    0
BURST = * - instruments
        instrument        NOISE,     0,    1,    6,    0,    0
WAIL = * - instruments
        instrument     SAWTOOTH,     0,    3,    9,    0,    0
CHIME = * - instruments
        instrument     TRIANGLE,     0,    1,    8,    0,    0
HORN = * - instruments
        instrument        PULSE,     8,    1,    9,    0,    0

beat_1: like THUMP
        note A2, 9
        stop
beat_2: like THUMP
        note E2, 9
        stop
beat_3: like THUMP
        note G2, 9
        stop
beat_4: like THUMP
        note D2, 9
        stop

shoot_sound:
        like PEW
        slide <-6
        note E6, 8
        stop

pop_sound:
        like BURST
        slide <-3
        note C5, 10
        stop

raid_sound:                     ; Down it comes
        like WAIL
        slide <-1
        note A5, 40
        stop

stolen_sound:                   ; And away it goes
        like WAIL
        slide 1
        note A3, 12
        note C4, 12
        note Eb4, 30
        stop

squashed_sound:
        like BURST
        slide <-1
        note A3, 12             ; High enough to fall for that long
        stop

dizzy_sound:
        like HORN
        note B4, 5
        note Bb4, 5
        note B4, 5
        note Bb4, 5
        note A4, 5
        note Ab4, 12
        stop

caught_sound:
        like CHIME
        note E5, 4
        note A5, 4
        note B5, 4
        note E6, 16
        stop

clear_sound:
        like HORN
        note A4, 7
        note C5, 7
        note E5, 7
        note D5, 14
        note E5, 7
        note A5, 30
        stop

start_sound:
        like HORN
        note A4, 7
        note E4, 7
        note A4, 7
        note C5, 14
        note B4, 7
        note E5, 24
        stop

over_sound:
        like HORN
        note E5, 12
        note D5, 12
        note C5, 12
        note B4, 12
        note Ab4, 12
        note A4, 40
        stop
