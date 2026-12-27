; The two lines of text below the maze: the score and so on, and messages.

STATUS_ROW  = SCREEN + 23*40
MESSAGE_ROW = SCREEN + 24*40
SCORE_AT  = 6                   ; Columns on the status line
CHEEKS_AT = 21
LIVES_AT  = 37

; From here on, text in quotes becomes the C64's screen codes, where A is 1.
.repeat 26, i
.charmap $41 + i, i + 1
.endrepeat

draw_status_line:
        ldx #39
:       lda status_text,x
        sta STATUS_ROW,x
        lda #WHITE
        sta STATUS_ROW + (COLORS - SCREEN),x
        lda #YELLOW
        sta MESSAGE_ROW + (COLORS - SCREEN),x
        dex
        bpl :-
        ldx #CHEEKS_HOLD-1      ; The parts with pictures are in multicolor
        lda #WHITE + MULTI
:       sta STATUS_ROW + (COLORS - SCREEN) + CHEEKS_AT,x
        dex
        bpl :-
        ldx #LIVES-1
:       sta STATUS_ROW + (COLORS - SCREEN) + LIVES_AT,x
        dex
        bpl :-
        rts

status_text:
        .byte "SCORE 000000  CHEEKS           LIVES    "

show_score:
        lda #<(STATUS_ROW + SCORE_AT)
        sta to
        lda #>(STATUS_ROW + SCORE_AT)
        sta to+1
; Write the score's six digits at `to`.
write_score:
        ldy #0
        ldx #0
@byte:  lda score,x
        lsr                     ; The left digit is the top four bits
        lsr
        lsr
        lsr
        ora #'0'
        sta (to),y
        iny
        lda score,x
        and #$0F
        ora #'0'
        sta (to),y
        iny
        inx
        cpx #3
        bne @byte
        rts

; One pellet for each in the cheeks, and a dot for each space left.
show_cheeks:
        ldx #0
@next:  lda #EMPTY_TILE
        cpx cheeks
        bcs :+
        lda #FULL_TILE
:       sta STATUS_ROW + CHEEKS_AT,x
        inx
        cpx #CHEEKS_HOLD
        bne @next
        rts

show_lives:
        ldx #0
@next:  lda #FLOOR_TILE
        cpx lives
        bcs :+
        lda #LIFE_TILE
:       sta STATUS_ROW + LIVES_AT,x
        inx
        cpx #LIVES
        bne @next
        rts

; Messages. The demo always shows how to start; a real game shows what is going
; on.
say_get_ready:
        lda demo
        bne say_demo
        lda #<ready_text
        ldy #>ready_text
        jsr say
        ; Fill in the level's number, by counting tens.
        ldx #'0'
        lda level
@tens:  cmp #10
        bcc :+
        sbc #10                 ; Carry is set
        inx
        bne @tens               ; Always
:       stx MESSAGE_ROW + (40 - READY_LENGTH)/2 + 6
        ora #'0'
        sta MESSAGE_ROW + (40 - READY_LENGTH)/2 + 7
        rts

say_demo:
        lda #<demo_text
        ldy #>demo_text
        bne say                 ; Always

say_nothing:
        lda #<no_text
        ldy #>no_text
        bne say_in_game         ; Always
say_full:
        lda #<full_text
        ldy #>full_text
        bne say_in_game
say_caught:
        lda #<caught_text
        ldy #>caught_text
        bne say_in_game
say_cleared:
        lda #<cleared_text
        ldy #>cleared_text
        ; Carry on.

; Say something, unless this is the demo.
say_in_game:
        ldx demo
        beq say
        rts

say_game_over:
        lda #<over_text
        ldy #>over_text
        jsr say
        lda #<(MESSAGE_ROW + (40 + OVER_LENGTH)/2 - 6)
        sta to
        lda #>(MESSAGE_ROW + (40 + OVER_LENGTH)/2 - 6)
        sta to+1
        jmp write_score

; Show the text at the address in A and Y, in the middle of the message line.
; Its first byte is its length.
say:
        sta from
        sty from+1
        ldx #39
        lda #' '
:       sta MESSAGE_ROW,x
        dex
        bpl :-
        ldy #0
        lda (from),y
        beq @done
        sta last
        lda #40                 ; Half of what is left over goes in front
        sec
        sbc last
        lsr
        tax
@next:  iny
        lda (from),y
        sta MESSAGE_ROW,x
        inx
        cpy last
        bne @next
@done:  rts

.macro text string
        .byte .strlen(string), string
.endmacro
no_text:
        text ""
demo_text:
        text "PELLET EATER - PRESS FIRE OR SPACE"
ready_text:
        text "LEVEL 01 - GET READY"
READY_LENGTH = * - ready_text - 1
full_text:
        text "CHEEKS FULL! TAKE THEM TO THE NEST"
caught_text:
        text "CAUGHT!"
cleared_text:
        text "BURROW CLEARED!"
over_text:
        text "GAME OVER! YOU SCORED 000000"
OVER_LENGTH = * - over_text - 1
