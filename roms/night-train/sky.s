; What is written in the sky: the title, the time, a map and messages.
;
; It is all kept in memory first, five rows of 32. One row is sent to the video chip
; for every picture, whether or not it changed, so nothing has to remember what did.

send_sky:
        ldx sky_row
        inx
        cpx #5
        bcc :+
        ldx #0
:       stx sky_row
        lda #$20
        sta PICTURE_ADDRESS
        lda sky_places,x
        sta PICTURE_ADDRESS
        ldy sky_starts,x
        ldx #32
:       lda sky,y
        sta PICTURE_DATA
        iny
        dex
        bne :-
        rts
sky_places:     .byte $20, $40, $60, $80, $A0
sky_starts:     .byte 0, 32, 64, 96, 128

clear_sky:
        ldx #5 * 32
        lda #' '
:       sta sky-1,x
        dex
        bne :-
        rts

; Print the text at A and Y, which ends with 255, from place X in the sky.
print:  sta from
        sty from+1
        ldy #0
:       lda (from),y
        bmi @done
        sta sky,x
        inx
        iny
        bne :-
@done:  rts

; Print A as two digits at place X.
print_2:
        ldy #'0'
        sec
:       sbc #10
        bcc :+
        iny
        bne :-
:       adc #10 + '0'           ; Carry is clear
        sta sky+1,x
        tya
        sta sky,x
        rts

; Print a time, which is A minutes after ten o'clock.
print_time:
        ldy #'0'
        cmp #60
        bcc :+
        sbc #60
        iny
:       pha
        tya
        sta sky+1,x
        lda #'1'
        sta sky,x
        lda #':'
        sta sky+2,x
        inx
        inx
        inx
        pla
        jmp print_2

; "10:14  MILL   10:18 RIDERS 07". The title has no room for it.
draw_status:
        lda mode
        cmp #DRIVING
        beq :+
        rts
:       lda minutes
        ldx #32 + 2
        jsr print_time
        lda next_stop
        cmp #STOPS
        bcs @riders
        asl a
        asl a
        asl a
        tay
        ldx #0
:       lda stop_names,y
        sta sky + 32 + 9,x
        iny
        inx
        cpx #8
        bne :-
        ldx next_stop
        lda stop_time,x
        ldx #32 + 16
        jsr print_time
@riders:
        lda #<riders_text
        ldy #>riders_text
        ldx #32 + 22
        jsr print
        lda riders
        ldx #32 + 29
        jsr print_2
        ; Fall into fade_message.

; Take the message away when it has been there for a while.
fade_message:
        lda message_left
        beq @done
        dec message_left
        bne @done
        ldx #31
        lda #' '
:       sta sky + 4*32,x
        dex
        bpl :-
@done:  rts

; Show message Y for a few minutes.
say:    lda mode
        cmp #DRIVING
        bne @done
        ldx #0
:       lda messages,y
        sta sky + 4*32,x
        iny
        inx
        cpx #24
        bne :-
        lda #5
        sta message_left
@done:  rts

; The line with its stations. The train on it is a sprite.
draw_map:
        ldx #25
        lda #MAP_LINE
:       sta sky + 3*32 + 3,x
        dex
        bpl :-
        ldx #STOPS - 1
:       ldy stop_at,x
        lda #MAP_STOP
        sta sky + 3*32 + 3,y
        dex
        bpl :-
        rts

draw_tally:
        jsr clear_sky
        lda #<tally
        ldy #>tally
        ldx #1*32
        jsr print
        lda riders
        ldx #2*32 + 16
        jsr print_2
        lda on_time
        ldx #3*32 + 16
        jsr print_2
        lda #<press_start
        ldy #>press_start
        ldx #4*32
        jmp print

press_start:
        .byte "          PRESS START", 255
riders_text:
        .byte "RIDERS ", 255
tally:  .byte "      THE END OF THE LINE       "
        .byte "        RIDERS     OF 23        "
        .byte "        ON TIME    OF 06        ", 255

; Each is 24 long.
messages:
right_on_time:
        .byte "         RIGHT ON TIME  "
late:   .byte "             LATE       "
too_far:
        .byte "      TOO FAR TO STOP   "
all_aboard:
        .byte "  ALL ABOARD   A TO GO  "

; The title. Each line of text is a row of small blocks, and four of those make a tile.
.macro blocks upper, lower
        .repeat .strlen(upper) / 2, i
            .byte FIRST_BLOCK + (.strat(upper, i*2) = '#') + (.strat(upper, i*2+1) = '#') * 2 + (.strat(lower, i*2) = '#') * 4 + (.strat(lower, i*2+1) = '#') * 8
        .endrepeat
.endmacro
title:
        blocks "     #  # ### #### #  # ####    #### ###   ##  ### #  #     ", "     ## #  #  #    #  #  ##      ##  #  # #  #  #  ## #     "
        .byte 0, 0
        blocks "     # ##  #  # ## ####  ##      ##  ###  ####  #  # ##     ", "     #  #  #  #  # #  #  ##      ##  #  # #  #  #  #  #     "
        .byte 0, 0
        blocks "     #  # ### #### #  #  ##      ##  #  # #  # ### #  #     ", "                                                            "
        .byte 0, 0
