; The title, and what you see after the last seed.

show_title:
        lda #TITLE
        sta mode
        jsr go_dark
        jsr clear_picture
        lda #$20                ; The name, in bricks
        ldx #$C0
        jsr copy_to
        ldx #0
:       lda big_letters,x
        jsr draw_brick
        inx
        bne :-
:       lda big_letters+256,x
        jsr draw_brick
        inx
        cpx #<BIG_LENGTH
        bne :-
        lda #$23                ; In the colors of soil
        ldx #$C8
        jsr copy_to
        ldx #32
        lda #%01010101
:       sta PICTURE_DATA
        dex
        bne :-

        lda #$22
        ldx #$CB
        jsr copy_to
        jsr is_saved
        beq @saved
        lda #<press_start
        ldx #>press_start
        bne @print
@saved: lda #$22
        ldx #$C9
        jsr copy_to
        lda #<go_on
        ldx #>go_on
        jsr copy_from
        jsr print
        lda #$23
        ldx #$09
        jsr copy_to
        lda #<start_over
        ldx #>start_over
@print: jsr copy_from
        jsr print

        lda #0
        sta creatures
        sta bumped
        sta digging
        sta walked
        lda #120                ; The mole looks out from under its name
        sta mole_x
        lda #120
        sta mole_y
        lda #DOWN
        sta facing
        jsr draw_sprites
        lda #0
        sta clock
        jmp show_again

press_start:
        .byte "PRESS START", 0
go_on:  .byte "START  GO ON", 0
start_over:
        .byte "SELECT NEW GAME", 0

; Clear the picture, and get the garden's shapes and colors ready.
clear_picture:
        lda #0
        sta region
        cmp region_drawn
        beq :+
        jsr change_region
:       lda #$20
        ldx #0
        jsr copy_to
        ldy #4
        lda #' '
:       sta PICTURE_DATA        ; 1,024 tiles, the last 64 of which are colors
        inx
        bne :-
        dey
        bne :-
        lda #$23
        ldx #$C0
        jsr copy_to
        ldx #64
        lda #0
:       sta PICTURE_DATA
        dex
        bne :-
        rts

; A brick for `#`, and nothing for anything else.
draw_brick:
        cmp #'#'
        bne @space
        lda #BRICK_TILE
        bne :+
@space: lda #' '
:       sta PICTURE_DATA
        rts

title_turn:
        lda clock               ; It looks about, and blinks its feet
        and #%00011111
        bne @still
        lda digging
        eor #%00001000
        sta walked
        sta digging
        jsr draw_title_mole
@still: lda pressed
        and #BUTTON_START
        bne @start
        lda pressed
        and #BUTTON_SELECT
        bne @select
        inc clock
        bne @done
        jmp show_demo           ; Nobody is here, so play by itself
@start: jsr stir
        jsr is_saved
        bne @new
        jmp load_game
@new:   jmp new_game
@select:
        jsr stir
        jmp new_game
@done:  rts

draw_title_mole:
        jsr hide_sprites
        lda mole_x
        sta at_x
        lda mole_y
        sta at_y
        lda mole_tiles+DOWN
        ldx walked
        beq :+
        ora #4
:       sta at_tile
        lda #0
        sta at_look
        jmp draw_picture

; When someone presses a button is the one thing here that can't be known, so that
; is where chance comes from.
stir:   lda frame
        ora #1
        sta chance
        rts

show_ending:
        lda #ENDING
        sta mode
        jsr go_dark
        jsr clear_picture
        ldx #0                  ; Three lines
@line:  lda ending_places,x
        sta PICTURE_ADDRESS
        lda ending_places+1,x
        sta PICTURE_ADDRESS
        lda ending_lines,x
        sta from
        lda ending_lines+1,x
        sta from+1
        jsr print
        inx
        inx
        cpx #6
        bne @line
        lda #$22                ; And eight flowers
        ldx #$08
        jsr copy_to
        lda #68
        jsr draw_flowers
        lda #$22
        ldx #$28
        jsr copy_to
        lda #70
        jsr draw_flowers
        lda #$23
        ldx #$E2
        jsr copy_to
        ldx #4
        lda #%01010101
:       sta PICTURE_DATA
        dex
        bne :-
        jsr hide_sprites
        jsr show_again
        lda #0
        sta saved_mark          ; The next game is a new one
        ldx #$FF                ; Forget the turn it was in the middle of. There is
        txs                     ; no screen to play on any more
        jmp turn

; Half of eight flowers, from tile A.
draw_flowers:
        ldx #8
:       sta PICTURE_DATA
        clc
        adc #1
        sta PICTURE_DATA
        sec
        sbc #1
        dex
        bne :-
        rts

ending_places:
        .dbyt $2106, $2146, $22C6
ending_lines:
        .addr @first, @second, @third
@first: .byte "YOU FOUND EVERY SEED", 0
@second:
        .byte "WHAT A SPRING IT WAS", 0
@third: .byte "PRESS START", 0

ending_turn:
        lda pressed
        and #BUTTON_START
        beq :+
        jmp show_title
:       rts

big_letters:
        .byte "      ###  #### #### ###        "
        .byte "      #  # #    #    #  #       "
        .byte "      #  # ###  ###  ###        "
        .byte "      #  # #    #    #          "
        .byte "      ###  #### #### #          "
        .byte "                                "
        .byte "    ###   ##   ##  #### ####    "
        .byte "    #  # #  # #  #  ##  #       "
        .byte "    ###  #  # #  #  ##  ####    "
        .byte "    # #  #  # #  #  ##     #    "
        .byte "    #  #  ##   ##   ##  ####    "
BIG_LENGTH = * - big_letters
