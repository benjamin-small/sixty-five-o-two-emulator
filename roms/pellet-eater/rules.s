; The rules: starting, scoring, losing lives and moving on.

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
        lda #LIVES
        sta lives
        lda #0
        sta score
        sta score+1
        sta score+2
        sta level
        jsr show_score
        ; Carry on into the first level.

start_level:
        inc level
        jsr fill_maze
        lda #PELLETS
        sta unbanked
        lda #0
        sta cheeks
        jsr set_owl_speeds
        ; Carry on into the first try.

; Everyone goes back to where they start.
start_try:
        ldx #ACTORS-1
:       lda starting_places,x
        sta place,x
        lda starting_ways,x
        sta heading,x
        lda #0
        sta step,x
        sta step_part,x
        dex
        bpl :-
        sta walking
        sta searching
        lda #NO_WAY
        sta wanted
        sta plan
        jsr show_cheeks
        jsr show_lives
        jsr say_get_ready
        lda #GET_READY
        ldx #60
        ; Carry on into the pause.

; Do nothing for X turns, then move on from mode A.
pause_in_mode:
        sta mode
        stx pause
        rts

starting_places:
        .byte NEST, $00, $0C, $6C
starting_ways:
        .byte RIGHT, RIGHT, LEFT, UP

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
        txa
        pha
        jsr start_game
        pla
        tax
@done:  stx fire_before
        rts

; Play, or count down a pause and then do what comes after it.
run_mode:
        lda mode
        beq play
        dec pause
        bne @done
        cmp #GET_READY
        beq @go
        cmp #CLEARED
        bne :+
        jmp start_level
:       cmp #GAME_OVER
        beq @again
        ; Caught. Try again if there is a life left.
        lda lives
        beq :+
        jmp start_try
:       lda demo
        bne @again
        lda #OVER
        jsr play_effect
        jsr say_game_over
        lda #GAME_OVER
        ldx #200
        bne pause_in_mode       ; Always

@again: jmp start_demo
@go:    lda #PLAYING
        sta mode
        jmp say_nothing
@done:  rts

play:
        lda demo
        bne @demo
        jsr steer
        jmp @move
@demo:  jsr search_more         ; The demo decides for itself
        jsr dodge_owls
@move:  jsr move_hamster
        lda mode                ; That may have cleared the level
        bne :+
        jsr move_owls
:       rts

; Has an owl reached the hamster?
check_caught:
        lda mode
        bne @done
        ldx #ACTORS-1
@owl:   lda x_at,x
        sec
        sbc x_at+HAMSTER
        jsr absolute
        cmp #4                  ; 4 double pixels is half its width
        bcs @next
        lda y_at,x
        sec
        sbc y_at+HAMSTER
        jsr absolute
        cmp #8
        bcc caught
@next:  dex
        bne @owl
@done:  rts

caught:
        lda #HOOT
        jsr play_effect
        dec lives
        jsr spill_cheeks
        jsr show_lives
        jsr say_caught
        lda #CAUGHT
        ldx #75
        jmp pause_in_mode

; The size of the difference that SBC just left in A.
absolute:
        bcs :+
        eor #$FF
        adc #1                  ; Carry is clear
:       rts

; Bring the pellets home. A load of 8 is worth far more than 8 loads of 1:
; each load scores 10 times its size, times its size again.
bank_pellets:
        ldx cheeks
        beq @done
        lda unbanked
        sec
        sbc cheeks
        sta unbanked
        sed                     ; The score is in decimal digits
        clc
        lda score+2
        adc points_low,x
        sta score+2
        lda score+1
        adc points_high,x
        sta score+1
        lda score
        adc #0
        sta score
        cld
        lda #0
        sta cheeks
        lda #BANK
        jsr play_effect
        jsr show_score
        jsr show_cheeks
        jsr say_nothing
        lda unbanked
        bne @done
        lda #CLEAR
        jsr play_effect
        jsr say_cleared
        lda #CLEARED
        ldx #100
        jmp pause_in_mode
@done:  rts

points_low:
        .byte $00, $10, $40, $90, $60, $50, $60, $90, $40
points_high:
        .byte $00, $00, $00, $00, $01, $02, $03, $04, $06

; An owl made the hamster drop everything. Each pellet goes back to where it
; was picked up.
spill_cheeks:
        ldx cheeks
        beq @done
@next:  dex
        stx temp
        ldy carried,x
        jsr put_pellet
        ldx temp
        bne @next
        stx cheeks
        jsr show_cheeks
@done:  rts
