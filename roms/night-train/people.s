; The people on the platforms. They wait until the doors open, then walk to the
; nearest one and get on.

PLATFORM_Y = 180                ; Where the tops of their hats are when they wait
DOORWAY_Y  = 148                ; and when they are inside

waiting_x:      .byte 10, 46, 62, 104, 122, 140
door_x:         .byte 24, 24, 80, 80, 80, 80

; Fill the platform of stop X.
bring_people:
        stx people_stop
        lda stop_people,x
        sta people
        sta people_left
        ldx #MOST_PEOPLE - 1
:       lda waiting_x,x
        sta person_x,x
        lda #PLATFORM_Y
        sta person_y,x
        dex
        bpl :-
        rts

move_people:
        lda doors
        bne @board
        ldx people_stop         ; Out of sight behind the train? Then these are done
        jsr find_to_go
        lda to_go+1
        bpl @there
        cmp #$FF
        beq @there
        ldx next_stop
        cpx #STOPS
        bcs @there
        jsr bring_people
@there: ldx next_stop           ; Leave `to_go` as everyone else expects it
        cpx #STOPS
        bcs :+
        jmp find_to_go
:       rts

@board: ldx #0
        lda #0
        sta count               ; The door has been open this long when X may start
@next:  cpx people
        beq @done
        lda person_y,x
        beq @gone
        lda door_clock
        cmp count
        bcc @done
        jsr walk
@gone:  lda count
        clc
        adc #20
        sta count
        inx
        bne @next
@done:  rts

; Person X takes a step.
walk:   lda person_x,x
        cmp door_x,x
        beq @climb
        bcc :+
        dec person_x,x
        rts
:       inc person_x,x
        rts
@climb: dec person_y,x
        lda person_y,x
        cmp #DOORWAY_Y
        bne @done
        lda #0
        sta person_y,x
        dec people_left
        inc riders
        txa
        pha
        jsr draw_status
        pla
        tax
@done:  rts
