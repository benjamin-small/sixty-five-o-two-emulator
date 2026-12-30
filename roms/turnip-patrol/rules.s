; The rules: starting, scoring, clearing fleets and losing.

; Begin playing itself.
start_demo:
        lda #1
        bne new_game            ; Always

start_game:
        lda #START
        jsr play_effect
        lda #0
new_game:
        sta demo
        lda #0
        sta score
        sta score+1
        sta score+2
        sta level
        sta dizzy
        sta ducking
        sta reload
        ldx #THINGS-1
:       sta thing_kind,x
        dex
        bpl :-
        lda #RIGHT
        sta facing
        lda #RIGHT_EDGE/2
        sta mole_x
        jsr fill_patch
        jsr show_score
        ; Carry on into the first level.

next_level:
        inc level
        jsr empty_fleet
        lda #NOT_RAIDING
        ldx #RAIDERS-1
:       sta raider_state,x
        dex
        bpl :-
        lda #WIPING
        ldx #LAST_SKY_ROW + 3
        ; Carry on into the pause.

; Move on from mode A in X turns.
pause_in_mode:
        sta mode
        stx pause
        rts

LAST_SKY_ROW = MOLE_ROW - 1

; Fire or space starts a real game during the demo. It has to be a new press,
; so holding it at the end of a game doesn't skip straight into the next.
start_if_asked:
        lda stick
        and #STICK_FIRE
        tax
        beq @done
        ldy fire_before
        bne @done
        ldy demo
        beq @done
        jsr start_game
        ldx #STICK_FIRE
@done:  stx fire_before
        rts

; Do whatever this mode does in a turn.
run_mode:
        lda mode
        cmp #GAME_OVER
        beq @over
        jsr move_mole
        jsr move_things
        jsr clear_puffs
        lda mode
        beq play
        cmp #WIPING
        beq wipe
        cmp #CLEARED
        beq @cleared
        jmp arrive
@cleared:
        dec pause
        bne @done
        jmp next_level
@over:  dec pause
        bne @done
        jmp start_demo
@done:  rts

play:
        jsr move_fleet
        jsr launch_raider
        jsr drop_slime
        jsr move_raiders
        jsr keep_beat
        ; Carry on, to see whether that was the end.

check_end:
        ldx #RAIDERS-1          ; Not while a raider is still about
:       lda raider_state,x
        bne @done
        dex
        bpl :-
        ldx #THINGS-1           ; or a turnip still falling
:       lda thing_kind,x
        cmp #TURNIP
        beq @done
        dex
        cpx #FIRST_TURNIP
        bcs :-
        ldx #SPOTS-1
:       lda patch,x
        bne @left
        dex
        bpl :-
        lda #OVER
        jsr play_effect
        jsr say_game_over       ; There are no turnips anywhere
        lda demo
        beq :+
        jmp start_demo
:       lda #GAME_OVER
        ldx #250
        jmp pause_in_mode
@left:  lda aliens
        bne @done
        jsr grow_turnip
        jsr say_cleared
        lda #CLEAR
        jsr play_effect
        lda #CLEARED
        ldx #100
        jmp pause_in_mode
@done:  rts

; Make the sky one color again, a row each turn, and then send the next fleet.
wipe:
        dec pause
        beq start_level
        ldy pause
        cpy #LAST_SKY_ROW + 1
        bcs :+
        lda #GREEN + MULTI
        jmp color_row
:       rts

start_level:
        ldx level               ; Look up how hard it is
        dex
        cpx #LEVELS
        bcc :+
        ldx #LEVELS-1
:       lda level_fleet_speed,x
        sta fleet_speed
        lda level_raid_wait,x
        sta raid_wait
        sta next_raid
        lda level_slime_wait,x
        sta slime_wait
        sta next_slime
        lda level_raider_speed,x
        sta raider_speed

        lda level               ; and which shape comes next
        sec
        sbc #1
:       cmp #FLEETS
        bcc :+
        sbc #FLEETS             ; Carry is set
        bcs :-                  ; Always
:       tax
        lda fleet_shape_place_low,x
        sta fleet_text
        lda fleet_shape_place_high,x
        sta fleet_text+1

        jsr place_fleet
        jsr show_level
        jsr say_ready
        lda #ARRIVING
        ldx #64
        jmp pause_in_mode

; Put the fleet where every fleet starts.
place_fleet:
        ldx #FLEET_ROWS-1
:       lda first_top,x
        sta row_top,x
        lda first_x,x
        sta row_x,x
        dex
        bpl :-
        lda #FLEET_ROWS-1
        sta next_row
        lda #RIGHT
        sta fleet_way
        sta next_beat           ; 1, so the first comes at once
        rts

first_top:
        .byte FLEET_TOP, FLEET_TOP+2, FLEET_TOP+4, FLEET_TOP+6
first_x:                        ; Each a pixel further than the last, so that
        .byte FLEET_OFFSET+32, FLEET_OFFSET+33 ; only one row at a time crosses
        .byte FLEET_OFFSET+34, FLEET_OFFSET+35 ; into the next tile

; The fleet appears a row at a time.
arrive:
        dec pause
        beq @go
        lda pause
        ldx #FLEET_ROWS-1
:       cmp arrival,x
        beq @row
        dex
        bpl :-
        rts
@row:   jmp fill_row
@go:    lda #PLAYING
        sta mode
        jmp say_nothing

arrival:
        .byte 56, 48, 40, 32

; Add to the score: A is tens, X is hundreds, both in decimal digits.
add_score:
        sed
        clc
        adc score+2
        sta score+2
        txa
        adc score+1
        sta score+1
        lda score
        adc #0
        sta score
        cld
        jmp show_score
