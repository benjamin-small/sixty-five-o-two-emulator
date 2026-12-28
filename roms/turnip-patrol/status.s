; The line of text at the top, and messages at the bottom. They have to be the
; same on both screens.

STATUS_ROW  = SCREEN_A
MESSAGE_ROW = SCREEN_A + 24*40
TO_B        = SCREEN_B - SCREEN_A
SCORE_AT    = 7                 ; Columns on the status line
LEVEL_AT    = 37

draw_status_line:
        ldx #39
:       lda status_text,x
        sta STATUS_ROW,x
        sta STATUS_ROW + TO_B,x
        dex
        bpl :-
        rts

status_text:
        .byte " SCORE 000000                  FLEET 01 "

show_score:
        lda #<(STATUS_ROW + SCORE_AT)
        sta to
        lda #>(STATUS_ROW + SCORE_AT)
        sta to+1
        jsr write_score
        lda #>(STATUS_ROW + SCORE_AT + TO_B)
        sta to+1
        ; Carry on.
.include "score.s"

; The level's number, in the status line.
show_level:
        jsr level_digits
        stx STATUS_ROW + LEVEL_AT
        stx STATUS_ROW + LEVEL_AT + TO_B
        sta STATUS_ROW + LEVEL_AT + 1
        sta STATUS_ROW + LEVEL_AT + 1 + TO_B
        rts

; The level's two digits, in X and A, by counting tens.
level_digits:
        ldx #'0'
        lda level
@tens:  cmp #10
        bcc :+
        sbc #10                 ; Carry is set
        inx
        bne @tens               ; Always
:       ora #'0'
        rts

; Messages. The demo always shows how to start; a real game shows what is going
; on.
say_ready:
        lda demo
        bne @demo
        lda #<ready_text
        ldy #>ready_text
        jsr say
        jsr level_digits
        stx MESSAGE_ROW + (40 - READY_LENGTH)/2 + 6
        sta MESSAGE_ROW + (40 - READY_LENGTH)/2 + 7
        jmp copy_message
@demo:  lda #<demo_text
        ldy #>demo_text
        bne say_on_both         ; Always

say_nothing:
        lda #<no_text
        ldy #>no_text
        bne say_in_game         ; Always
say_stolen:
        lda #<stolen_text
        ldy #>stolen_text
        bne say_in_game
say_caught:
        lda #<caught_text
        ldy #>caught_text
        bne say_in_game
say_squashed:
        lda #<squashed_text
        ldy #>squashed_text
        bne say_in_game
say_cleared:
        lda #<cleared_text
        ldy #>cleared_text
        ; Carry on.

; Say something, unless this is the demo.
say_in_game:
        ldx demo
        beq say_on_both
        rts

say_game_over:
        lda demo
        bne @done
        lda #<over_text
        ldy #>over_text
        jsr say
        lda #<(MESSAGE_ROW + (40 + OVER_LENGTH)/2 - 6)
        sta to
        lda #>(MESSAGE_ROW + (40 + OVER_LENGTH)/2 - 6)
        sta to+1
        jsr write_score
        jmp copy_message
@done:  rts

say_on_both:
        jsr say
copy_message:
        ldx #39
:       lda MESSAGE_ROW,x
        sta MESSAGE_ROW + TO_B,x
        dex
        bpl :-
        rts

.include "say.s"

no_text:
        text ""
demo_text:
        text "TURNIP PATROL - PRESS FIRE OR SPACE"
ready_text:
        text "FLEET 01 - GUARD YOUR TURNIPS!"
READY_LENGTH = * - ready_text - 1
stolen_text:
        text "A TURNIP GOT AWAY!"
caught_text:
        text "CAUGHT IT!"
squashed_text:
        text "SQUASHED!"
cleared_text:
        text "FLEET CLEARED!"
over_text:
        text "NO TURNIPS LEFT! YOU SCORED 000000"
OVER_LENGTH = * - over_text - 1
