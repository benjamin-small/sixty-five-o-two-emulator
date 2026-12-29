; The sounds of things that happen. `sound.inc` says how they are written.
;
; Each is for one voice, which it borrows from the tune. They start as loud as the chip
; can go and are over quickly, so they stand out from a tune that is quiet all along.

DIG   = 0                       ; What to put in A for `play_effect`
KNOCK = 1
THUMP = 2
FIND  = 3
FALL  = 4

effect_voice:
        .byte NOISE, NOISE, NOISE, PULSE_2, PULSE_2
effect_low:
        .byte <dig_sound, <knock_sound, <thump_sound, <find_sound, <fall_sound
effect_high:
        .byte >dig_sound, >knock_sound, >thump_sound, >find_sound, >fall_sound

; Three scrapes, each lower than the last. They take as long as the digging does.
dig_sound:
        tone 1, 0               ; No STEADY, so the chip makes each one fade
        note HISS+6, 6
        note HISS+7, 6
        note HISS+9, 6
        stop

; The mole's nose against a wall. This happens a lot, so it is quiet and short.
knock_sound:
        tone STEADY | 6, 1
        note HISS+12, 6
        stop

; A creature is worse.
thump_sound:
        tone 3, 0
        note HISS+14, 20
        stop

; A seed. These two notes are in every region's key, so it fits any of the tunes.
find_sound:
        tone HALF | STEADY | 9, 0
        note D5, 4
        note A5, 4
        tone HALF | STEADY | 9, 3
        note D6, 24
        stop

; One note, which the chip bends down until it is too low to play, by a sixteenth
; for every picture.
fall_sound:
        slide %10010100
        tone QUARTER | STEADY | 9, 5
        note A4, 40
        stop
