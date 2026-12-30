; Plays effects, and a tune for a program that has one. `sid.inc` says how they are
; written.
;
; Call `prepare_sound` once, and `play_sound` once a turn. Nothing else needs to write to
; the voices. It never takes more than 400 cycles, as at most one note starts in each
; turn. The chip does the rest: it fades every note by itself.
;
; Effects are numbered, and a higher number is more important. If one wants a voice that
; is busy with a more important one, it isn't heard. A game has a list of them: which
; voice each is for in `effect_voice`, and where its track is in `effect_low` and
; `effect_high`.
;
; A program with a tune sets TRACKS to VOICES * 2 before this. The tune has the first
; three, and effects borrow its voices. The tune goes on counting meanwhile, so it is
; still in time when it gets the voice back, with its next note.

.ifndef TRACKS
TRACKS = VOICES
.endif
EFFECTS = TRACKS - VOICES       ; The first track that is for effects

.segment "ZEROPAGE"
track_at:       .res 2          ; What is being read
sound_note:     .res 1
sound_wave:     .res 1
sound_track:    .res 1          ; Somewhere to keep X
effect_x:       .res 1          ; and for `play_effect` to keep both
effect_y:       .res 1
sound_started:  .res 1          ; 1 once a track has been read in this turn

track_low:      .res TRACKS     ; Where each track has got to
track_high:     .res TRACKS     ; 0 if it isn't playing
track_left:     .res TRACKS     ; Turns until it does something else. 0 and below: it is due
track_like:     .res TRACKS     ; How far down `instruments` its notes are
track_slide:    .res TRACKS
track_pitch:    .res TRACKS     ; The high byte of its pitch now
track_effect:   .res TRACKS     ; Which effect it is playing

.segment "CODE"

; Go to `place` if track X is the tune's and an effect has its voice.
.macro borrowed place
    .if EFFECTS > 0
        cpx #EFFECTS
        bcs :+                  ; An effect always has its voice
        lda track_high + EFFECTS,x
        bne place
:
    .endif
.endmacro

; Silence everything, then turn the volume up.
prepare_sound:
        lda #0
        ldx #SOUND_VOLUME - SOUND_PITCH
:       sta SOUND_PITCH,x
        dex
        bpl :-
        lda #15
        sta SOUND_VOLUME
        rts

; Play effect A, unless its voice is busy with a more important one. Keeps X and Y, so it
; can be called from anywhere.
play_effect:
        stx effect_x
        sty effect_y
        tay
        ldx effect_voice,y
        cmp track_effect + EFFECTS,x
        bcc @done
        sta track_effect + EFFECTS,x
        lda effect_low,y
        sta track_low + EFFECTS,x
        lda effect_high,y
        sta track_high + EFFECTS,x
        lda #1
        sta track_left + EFFECTS,x
        lda #0
        sta track_slide + EFFECTS,x
@done:  ldx effect_x
        ldy effect_y
        rts

; Let go of each note of an effect this many turns before the next. Its `fade` is 0, so it
; is gone at once.
;
; The chip fades a note with a timer that counts up to a number, and starts a new one with
; the same timer. If that is past the new number already, it goes all the way round before
; anything is heard. That takes 33 ms, which is nearly two turns.
READY = 2

; Once a turn. Effects come first, so that they are heard at once.
play_sound:
        lda #0
        sta sound_started
        ldx #TRACKS - 1
@track: lda track_high,x
        beq @next
        dec track_left,x
        beq @due
        bmi @due
    .if EFFECTS > 0
        cpx #EFFECTS
        bcc @next               ; The tune does no more than that
    .endif
        lda track_left,x
        cmp #READY
        beq @ready
        lda track_slide,x
        beq @next
        clc
        adc track_pitch,x
        sta track_pitch,x
        ldy voice_at,x
        sta SOUND_PITCH_HIGH,y
@next:  dex
        bpl @track
        rts
@ready: ldy track_like,x        ; The same as `let_go`, but sooner
        lda instruments,y
        ldy voice_at,x
        sta SOUND_WAVE,y
        dex
        bpl @track
        rts
@due:   lda sound_started       ; If another was read, this one waits for a turn. It
        bne @next               ; counts on below 0, so that it loses no time by it
        inc sound_started
        jsr read_track
        dex
        bpl @track
        rts

; Read track X up to its next note or its end. Keeps X.
read_track:
        lda track_low,x
        sta track_at
        lda track_high,x
        sta track_at+1
        ldy #0
@read:  lda (track_at),y
        iny
        cmp #LIKE
        bcc @note
        beq @like
        cmp #GO_TO
        beq @go_to
        bcc @slide
        lda #0                  ; Only `stop` is left
        sta track_high,x
        sta track_effect,x
        jmp let_go

@like:  lda (track_at),y
        sta track_like,x
        iny
        bne @read               ; Always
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
        clc                     ; From when it was due, not from now
        adc track_left,x
        sta track_left,x
        iny
        tya                     ; Next time, go on after this
        clc
        adc track_at
        sta track_low,x
        bcc :+
        inc track_high,x
:       lda sound_note
        cmp #KEEP
        beq done
        bcs let_go
        ; Carry on into start_note.

; Start `sound_note` on the voice of track X. Keeps X.
start_note:
        borrowed done
        stx sound_track
        ldy track_like,x
        lda voice_at,x
        tax
        lda instruments,y       ; Let go of the note before, or this one wouldn't
        sta SOUND_WAVE,x        ; be a new one
        ora #HELD
        sta sound_wave
        lda instruments+1,y
        sta SOUND_WIDTH_HIGH,x
        lda instruments+2,y
        sta SOUND_RISE,x
        lda instruments+3,y
        sta SOUND_HOLD,x
        lda sound_note
        asl a                   ; Two bytes for each note
        tay
        lda note_pitch,y
        sta SOUND_PITCH,x
        lda note_pitch+1,y
        sta SOUND_PITCH_HIGH,x
        ldy sound_track
        sta track_pitch,y
        lda sound_wave
        sta SOUND_WAVE,x        ; This is what starts it
        ldx sound_track
done:   rts

; Let go of whatever the voice of track X plays. Keeps X.
let_go:
        borrowed done
        ldy track_like,x
        lda instruments,y
        ldy voice_at,x
        sta SOUND_WAVE,y
        rts

; How far each track's voice is from the first one's
voice_at:
        .repeat TRACKS, i
            .byte (i .mod VOICES) * VOICE_SIZE
        .endrepeat

; What makes each note. The chip adds this number to a counter 985,248 times a second, and
; a wave is over whenever that gets to 16,777,216. So for a note of 440 waves a second it
; is 440 * 16,777,216 / 985,248, or 7,493. An octave up it is twice as much.
;                C     C#      D     Eb      E      F     F#      G     Ab      A     Bb      B
note_pitch:
        .word   557,   590,   625,   662,   702,   743,   788,   834,   884,   937,   992,  1051
        .word  1114,  1180,  1250,  1325,  1403,  1487,  1575,  1669,  1768,  1873,  1985,  2103
        .word  2228,  2360,  2500,  2649,  2807,  2973,  3150,  3338,  3536,  3746,  3969,  4205
        .word  4455,  4720,  5001,  5298,  5613,  5947,  6300,  6675,  7072,  7493,  7938,  8410
        .word  8910,  9440, 10001, 10596, 11226, 11894, 12601, 13350, 14144, 14985, 15876, 16820
        .word 17820, 18880, 20003, 21192, 22452, 23787, 25202, 26700, 28288, 29970, 31752, 33640
.assert * - note_pitch = NOTES * 2, error, "a pitch for every note"
