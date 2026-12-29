; Plays a tune and effects. `sound.inc` says how those are written.
;
; There are eight tracks: one for each voice in the tune, and one for each voice in an
; effect. When both want the same voice, the effect borrows it. The tune goes on
; counting, but isn't heard, so it is still in time when it gets the voice back.
;
; `play_sound` runs once for every picture, at the end of the interrupt for it. Nothing
; else writes to the sound chip. The rest of the game only says what to play next, so
; it can take as long as it likes over a turn and the music won't stumble.
;
; A game that uses this has a list of its effects: which voice each is for in
; `effect_voice`, and where its track is in `effect_low` and `effect_high`.

TRACKS   = VOICES * 2           ; The tune's, then the effects'
NO_SLIDE = %00001000            ; Not 0, which would silence the lowest notes

.segment "ZEROPAGE"
track_at:       .res 2          ; What is being read, inside the interrupt
sound_note:     .res 1
sound_track:    .res 1
borrowed:       .res 1          ; 0 if the track being played has its voice
tune_at:        .res 2          ; The same, outside it

track_low:      .res TRACKS     ; Where each track has got to
track_high:     .res TRACKS     ; 0 if it isn't playing
track_left:     .res TRACKS     ; Pictures until it does something else
track_tone:     .res TRACKS     ; What its notes start with
track_now:      .res TRACKS     ; The same, after some fading
track_fade:     .res TRACKS     ; Pictures from one step quieter to the next
track_fade_left: .res TRACKS
track_slide:    .res TRACKS
tune_ready:     .res 1          ; 0 while its tracks are being changed
voices_on:      .res 1          ; A bit for each voice, as the chip wants them

.segment "CODE"

; Play effect A. It takes the place of any other that has the same voice. Uses X and Y.
;
; The interrupt could come between any two of these instructions. A track isn't played
; while the high byte of its address is 0, so that is cleared first and set last.
play_effect:
        tay
        ldx effect_voice,y
        lda #0
        sta track_high + VOICES,x
        lda effect_low,y
        sta track_low + VOICES,x
        lda #1
        sta track_left + VOICES,x
        lda #NO_SLIDE
        sta track_slide + VOICES,x
        lda effect_high,y
        sta track_high + VOICES,x
        rts

; Stop the tune. By the end of this nothing will be read from it any more, even if the
; voices are only switched off in the next interrupt.
stop_tune:
        lda #<no_tune
        ldx #>no_tune
        ; Carry on into play_tune.

; Play the tune at A and X, the low byte and the high one. It begins with the addresses
; of four tracks, one for each voice. They have to start in the same picture, or they
; would never be together again.
play_tune:
        sta tune_at
        stx tune_at+1
        lda #0
        sta tune_ready
        ldx #VOICES - 1
        ldy #VOICES * 2 - 1
@next:  lda (tune_at),y
        sta track_high,x
        dey
        lda (tune_at),y
        sta track_low,x
        dey
        lda #1
        sta track_left,x
        lda #NO_SLIDE
        sta track_slide,x
        dex
        bpl @next
        lda #1
        sta tune_ready
        rts

no_tune:
        .addr silence, silence, silence, silence
silence:
        stop                    ; Also for a voice that a tune has no use for

; Once for every picture. Effects come first, so that one that ends gives its voice
; back in time for the tune's next note.
play_sound:
        lda #0                  ; An effect always has its voice
        sta borrowed
        ldx #TRACKS - 1
@effect:
        lda track_high,x
        beq :+
        jsr play_track
:       dex
        cpx #VOICES - 1
        bne @effect
        lda tune_ready
        beq @done
@tune:  lda track_high,x
        beq :+
        lda track_high + VOICES,x
        sta borrowed            ; The tune hasn't, if there is an effect on it
        jsr play_track
:       dex
        bpl @tune
@done:  rts

; Track X is playing. Go on to its next note if it is time, or else fade this one.
play_track:
        dec track_left,x
        beq read_track
        lda track_fade,x
        beq @done
        dec track_fade_left,x
        bne @done
        sta track_fade_left,x
        lda track_now,x
        and #%00001111
        beq @done               ; It can't get any quieter
        dec track_now,x
        lda borrowed
        bne @done
        ldy voice_at,x
        lda track_now,x
        sta VOICE_TONE,y
@done:  rts

; Read track X up to its next note, rest or end.
read_track:
        lda track_low,x
        sta track_at
        lda track_high,x
        sta track_at+1
        ldy #0
@read:  lda (track_at),y
        iny
        cmp #TONE
        bcc @note
        beq @tone
        cmp #GO_TO
        beq @go_to
        bcc @slide
        lda #0                  ; Only `stop` is left
        sta track_high,x
        jmp switch_off

@tone:  lda (track_at),y
        sta track_tone,x
        iny
        lda (track_at),y
        sta track_fade,x
        iny
        bne @read
@slide: lda (track_at),y
        sta track_slide,x
        iny
        bne @read
@go_to: lda (track_at),y
        pha
        iny
        lda (track_at),y
        sta track_at+1
        sta track_high,x
        pla
        sta track_at
        ldy #0
        beq @read

@note:  sta sound_note
        lda (track_at),y
        sta track_left,x
        iny
        tya                     ; Next time, go on after this
        clc
        adc track_at
        sta track_low,x
        bcc :+
        inc track_high,x
:       lda track_tone,x
        sta track_now,x
        lda track_fade,x
        sta track_fade_left,x
        lda sound_note
        cmp #REST
        beq switch_off
        ; Carry on into start_note.

; Start `sound_note` on the voice of track X.
start_note:
        lda borrowed
        bne @done
        ldy voice_at,x
        lda voices_on           ; A voice that is off ignores the rest
        ora voice_bit,x
        sta voices_on
        sta VOICES_ON
        lda track_now,x
        sta VOICE_TONE,y
        lda track_slide,x
        sta VOICE_SLIDE,y
        stx sound_track
        lda sound_note
        cpy #TRIANGLE * 4       ; The triangle plays an octave lower than a pulse
        bne :+                  ; does with the same number, so ask for one higher
        clc
        adc #12
:       asl a                   ; Two bytes for each note
        tax
        lda note_pitch,x
        sta VOICE_PITCH,y
        lda note_pitch+1,x
        ora #%00001000          ; Let it sound for up to two seconds
        sta VOICE_START,y       ; This is what starts it
        ldx sound_track
@done:  rts

; Silence the voice of track X.
switch_off:
        lda borrowed
        bne @done
        lda voice_bit,x
        eor #$FF
        and voices_on
        sta voices_on
        sta VOICES_ON
@done:  rts

; How far the registers for each track's voice are from the first voice's, and its bit
; in `voices_on`
voice_at:
        .byte 0, 4, 8, 12, 0, 4, 8, 12
voice_bit:
        .byte 1, 2, 4, 8, 1, 2, 4, 8

; What makes each note. A pulse counts this many cycles, and one more, sixteen times
; for every wave. So for a note of 440 waves a second, that is 1,789,773 / 16 / 440,
; less 1: 253. An octave up it takes half as long.
;               C    C#     D    Eb     E     F    F#     G    Ab     A    Bb     B
note_pitch:
        .word 1709, 1613, 1523, 1437, 1356, 1280, 1208, 1140, 1076, 1016,  959,  905
        .word  854,  806,  761,  718,  678,  640,  604,  570,  538,  507,  479,  452
        .word  427,  403,  380,  359,  338,  319,  301,  284,  268,  253,  239,  225
        .word  213,  201,  189,  179,  169,  159,  150,  142,  134,  126,  119,  112
        .word  106,  100,   94,   89,   84,   79,   75,   70,   66,   63,   59,   56
        .word 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15      ; HISS
        .word $80, $81, $82, $83, $84, $85, $86, $87                    ; BUZZ
        .word $88, $89, $8A, $8B, $8C, $8D, $8E, $8F
