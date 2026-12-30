; What the pond sounds like. `sid.inc` says how a tune is written down, and `sid.s` plays
; it.

; The only effect: a drip, as the duckling starts another ring. It borrows the tune's
; third voice, which plays the least.
DRIP = 0
effect_voice:
        .byte 2
effect_low:
        .byte <drip_sound
effect_high:
        .byte >drip_sound

;                          wave, width, rise, fall, hold, fade
instruments:
DEEP = * - instruments          ; Long and low, through the filter
        instrument     SAWTOOTH,     0,   10,   10,    9,   11
REED = * - instruments
        instrument        PULSE,     3,    7,   10,    3,   10
BELL = * - instruments
        instrument     TRIANGLE,     0,    2,   11,    0,   10
DROP = * - instruments
        instrument     TRIANGLE,     0,    1,    6,    0,    0

drip_sound:
        like DROP
        slide 6
        note E5, 4
        note B5, 8
        stop

; A slow tune of eight bars, a bar being eight steps. It uses only five notes for each
; octave: D, F, G, A and C. Any of those sound well together, however they overlap.
STEP = 22

deep_track:
        like DEEP
@again: bar D2, 5, KEEP, 3
        bar A1, 5, KEEP, 3
        bar C2, 5, KEEP, 3
        bar G1, 5, KEEP, 3
        bar D2, 5, KEEP, 3
        bar F2, 5, KEEP, 3
        bar C2, 5, KEEP, 3
        bar A1, 5, REST, 3
        go_to @again

reed_track:
        like REED
@again: bar D4, 3, F4, 1, G4, 4
        bar A4, 3, G4, 1, F4, 2, D4, 2
        bar C4, 3, D4, 1, F4, 4
        bar D4, 5, REST, 3
        bar A4, 3, C5, 1, D5, 4
        bar C5, 2, A4, 2, G4, 3, F4, 1
        bar G4, 3, A4, 1, G4, 2, F4, 2
        bar D4, 5, REST, 3
        go_to @again

bell_track:
        like BELL
@again: bar REST, 4, D5, 4
        bar REST, 4, A4, 4
        bar REST, 2, C5, 2, G4, 4
        bar REST, 4, D5, 2, A5, 2
        bar REST, 4, F5, 4
        bar REST, 4, A5, 4
        bar REST, 2, G5, 2, D5, 4
        bar REST, 4, C5, 2, A4, 2
        go_to @again

tune_low:
        .byte <deep_track, <reed_track, <bell_track
tune_high:
        .byte >deep_track, >reed_track, >bell_track

VOLUME    = 11                  ; It is a quiet place
LOW_PASS  = %00010000           ; Let through what is low
STRENGTH  = 8 << 4              ; and make what is near the edge louder
DARKEST   = 24                  ; How far the filter's edge goes down and up
BRIGHTEST = 100

start_tune:
        jsr prepare_sound
        lda #VOLUME | LOW_PASS
        sta SOUND_VOLUME
        lda #STRENGTH | 1       ; Only the first voice goes through the filter
        sta SOUND_FILTER
        lda #DARKEST
        sta edge
        lda #1
        sta edge_way
        ldx #VOICES - 1
@track: lda tune_low,x
        sta track_low,x
        lda tune_high,x
        sta track_high,x
        lda #1
        sta track_left,x
        dex
        bpl @track
        rts

; Move the filter's edge a little further up, or down. An eighth of a step in each turn is
; too little to hear by itself, but the low voice gets slowly brighter and darker. It takes
; 12 seconds each way.
move_filter:
        ldx edge_part
        lda edge_way
        beq @down
        inx
        cpx #8
        bne @set
        ldx #0
        inc edge
        lda edge
        cmp #BRIGHTEST
        bcc @set
        dec edge_way
        beq @set                ; Always
@down:  dex
        bpl @set
        ldx #7
        dec edge
        lda edge
        cmp #DARKEST
        bcs @set
        inc edge_way
@set:   stx edge_part
        stx SOUND_EDGE_LOW
        lda edge
        sta SOUND_EDGE
        rts
