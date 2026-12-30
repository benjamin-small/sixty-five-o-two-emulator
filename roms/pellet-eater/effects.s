; What the game sounds like. `sid.inc` says how a sound is written down, and `sid.s` plays
; it.
;
; Each effect has a number, and a voice. If two want the same voice, the higher number
; has it.
PELLET  = 0                     ; To 7: one for each pellet in its cheeks, going up
BANK    = 8                     ; Home with a load
HOOT    = 9                     ; An owl has the hamster
CLEAR   = 10                    ; The last pellet is home
OVER    = 11
START   = 12

effect_voice:
        .byte 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 1, 1
effect_low:
        .byte <pellet_1, <pellet_2, <pellet_3, <pellet_4, <pellet_5, <pellet_6, <pellet_7
        .byte <pellet_8, <home_sound, <hoot_sound, <clear_sound, <over_sound, <start_sound
effect_high:
        .byte >pellet_1, >pellet_2, >pellet_3, >pellet_4, >pellet_5, >pellet_6, >pellet_7
        .byte >pellet_8, >home_sound, >hoot_sound, >clear_sound, >over_sound, >start_sound

;                          wave, width, rise, fall, hold, fade
instruments:
NIBBLE = * - instruments
        instrument        PULSE,     4,    1,    4,    0,    0
FLUTE = * - instruments
        instrument     TRIANGLE,     0,    1,    8,    0,    0
OWL = * - instruments
        instrument     TRIANGLE,     0,    5,    9,    0,    0

; Eight notes of a scale, so you can hear how full its cheeks are.
pellet_1:
        like NIBBLE
        note C5, 5
        stop
pellet_2:
        like NIBBLE
        note D5, 5
        stop
pellet_3:
        like NIBBLE
        note E5, 5
        stop
pellet_4:
        like NIBBLE
        note F5, 5
        stop
pellet_5:
        like NIBBLE
        note G5, 5
        stop
pellet_6:
        like NIBBLE
        note A5, 5
        stop
pellet_7:
        like NIBBLE
        note B5, 5
        stop
pellet_8:                       ; Full: twice
        like NIBBLE
        note C6, 5
        note C6, 5
        stop

home_sound:
        like FLUTE
        note C5, 4
        note E5, 4
        note G5, 4
        note C6, 20
        stop

hoot_sound:                     ; Whoo, whoo-hoo
        like OWL
        note G3, 22
        note A3, 10
        slide <-1
        note G3, 24
        stop

clear_sound:
        like FLUTE
        note G4, 7
        note C5, 7
        note E5, 7
        note G5, 14
        note E5, 7
        note G5, 7
        note C6, 34
        stop

start_sound:
        like FLUTE
        note C5, 8
        note C5, 8
        note G5, 8
        note E5, 8
        note C5, 24
        stop

over_sound:
        like FLUTE
        note G4, 14
        note E4, 14
        note D4, 14
        note C4, 40
        stop
