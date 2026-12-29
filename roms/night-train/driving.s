; Driving the train, and stopping it at stations.

FASTEST     = 4                 ; Pixels a turn
POWER       = 3                 ; How much faster it gets each turn, in 256ths
BRAKES      = 8                 ; and how much slower
CLOSE       = 24                ; This many pixels off is still at the platform
TOO_FAR     = 80                ; This many past it, there is no stopping there
DOORS_STAY  = 30                ; The doors stay open for at least this many turns

; Put the train at the first station, with nobody on it.
start_journey:
        jsr go_dark
        lda #<FIRST_STOP
        sta position
        sta beat_at
        lda #>FIRST_STOP
        sta position+1
        lda #0
        sta position_part
        sta speed
        sta speed_part
        sta next_stop
        sta minutes
        sta second
        sta riders
        sta on_time
        sta message_left
        jsr clear_sky
        jsr draw_scene
        jsr clear_smoke
        ldx #0
        jsr bring_people
        jsr arrive
        jsr look_from_train
        jmp show_again

drive:  lda doors
        beq @move
        lda door_clock
        cmp #255
        beq :+
        inc door_clock
:       lda door_clock
        cmp #DOORS_STAY
        bcc @wait
        lda next_stop
        cmp #STOPS - 1
        beq @end                ; Nobody goes any further
        lda buttons
        and #BUTTON_A | BUTTON_RIGHT
        beq @wait
        jsr leave
@wait:  rts
@end:   lda door_clock
        cmp #120
        bcc @wait
        jmp end_journey

@move:  jsr change_speed
        clc                     ; The train goes on by its speed
        lda position_part
        adc speed_part
        sta position_part
        lda position
        adc speed
        sta position
        bcc :+
        inc position+1
:       ldx next_stop
        jsr find_to_go
        lda speed
        ora speed_part
        bne @going
        jsr is_close
        bcs @going
        jmp arrive
@going: lda to_go+1             ; Has it gone too far?
        bpl @wait
        lda to_go
        cmp #<(-TOO_FAR)
        bcs @wait
        ; Fall into miss_stop.

; There was no stopping here. The people who were waiting go home.
miss_stop:
        ldy #too_far - messages
        jsr say
        inc next_stop
        lda next_stop
        cmp #STOPS
        bne :+
        jmp end_journey
:       jmp draw_status

; Is the train near enough to the platform? Carry is clear if it is.
is_close:
        lda to_go
        clc
        adc #CLOSE
        tay
        lda to_go+1
        adc #0
        bne @no
        cpy #CLOSE * 2 + 1
        rts
@no:    sec
        rts

change_speed:
        lda buttons
        and #BUTTON_B | BUTTON_LEFT
        bne @brake
        lda buttons
        and #BUTTON_A | BUTTON_RIGHT
        beq @roll
        lda speed
        cmp #FASTEST
        bcs @done
        lda speed_part
        adc #POWER              ; Carry is clear
        sta speed_part
        bcc @done
        inc speed
        lda speed
        cmp #FASTEST
        bne @done
        lda #0
        sta speed_part
@done:  rts
@roll:  lda #1                  ; It rolls a long way before it stops by itself
        bne @slow
@brake: lda #BRAKES
@slow:  sta temp
        sec
        lda speed_part
        sbc temp
        sta speed_part
        lda speed
        sbc #0
        sta speed
        bcs @done
        lda #0
        sta speed
        sta speed_part
        rts

; The train has stopped at a station.
arrive: lda #1
        sta doors
        lda #0
        sta door_clock
        jsr draw_doors
        lda #OPEN
        jsr play_effect
        lda #CHIME
        jsr play_effect
        ldx next_stop
        lda stop_time,x
        cmp minutes
        ldy #late - messages
        bcc @say
        inc on_time
        ldy #right_on_time - messages
        cpx #0
        bne @say
        ldy #all_aboard - messages
@say:   jsr say
        jmp draw_status

leave:  lda #0
        sta doors
        jsr draw_doors
        lda #SHUT
        jsr play_effect
        inc next_stop
        jmp draw_status

pass_time:
        inc second
        lda second
        cmp #60
        bne @done
        lda #0
        sta second
        inc minutes
        jmp draw_status
@done:  rts

end_journey:
        lda mode
        bne :+
        jmp show_title          ; It was driving itself. Start again
:       lda #ENDED
        sta mode
        lda #0
        sta speed
        sta speed_part
        jmp draw_tally
