; Raiders: aliens that leave the fleet, swoop down on a turnip and carry it off.

; Send one, if it is time, there is room, and there is a turnip to take.
launch_raider:
        lda next_raid
        beq :+
        dec next_raid
        rts
:       lda aliens
        beq @done
        ldx #RAIDERS-1
:       lda raider_state,x
        beq @found
        dex
        bpl :-
@done:  rts
@found: lda thing_kind + FIRST_TURNIP,x
        bne @done               ; Not while the last one's turnip is falling
        stx index
        jsr pick_turnip
        bcc @done
        tya
        ldx index
        sta raider_spot,x

        jsr pick_alien
        pha
        stx code                ; Which alien
        ldx index
        tya
        asl
        asl
        asl
        sta raider_y,x
        pla
        sta raider_x,x
        sta raider_middle,x
        lda code
        lsr
        lsr
        lsr
        sta raider_kind,x
        lda #DIVING
        sta raider_state,x
        lda #0
        sta raider_time,x
        sta raider_part,x
        lda #RAID
        jsr play_effect
        ldx code
        jsr remove_alien

        jsr random              ; Not quite the same wait each time
        and #31
        clc
        adc raid_wait
        sta next_raid
        rts

; Choose a turnip nobody is after. Returns its spot in Y and carry set, or carry
; clear if there is none.
pick_turnip:
        jsr random
        and #SPOTS-1
        tay
        ldx #SPOTS              ; Look at each spot once
@spot:  lda patch,y
        beq @next
        tya
        cmp raider_spot         ; Taken? Idle raiders have NO_SPOT
        beq @next
        cmp raider_spot+1
        beq @next
        sec
        rts
@next:  dey
        bpl :+
        ldy #SPOTS-1
:       dex
        bne @spot
        clc
        rts

NO_SPOT = $FF

move_raiders:
        ldx #RAIDERS-1
@raider:
        stx index
        jsr move_raider
        ldx index
        dex
        bpl @raider
        rts

move_raider:
        ldy raider_state,x
        bne :+
        lda #NO_SPOT
        sta raider_spot,x
        rts
:       inc raider_time,x
        dey
        beq dive                ; DIVING
        dey
        beq pull                ; PULLING
        dey
        beq climb               ; CLIMBING
        lda raider_time,x       ; POPPED or LEAVING
        cmp #POP_TURNS
        bcc :+
        lda #NOT_RAIDING
        sta raider_state,x
:       rts

dive:
        lda raider_part,x
        clc
        adc raider_speed
        sta raider_part,x
        lda raider_y,x
        adc #2                  ; Two lines faster than it climbs
        cmp #MOLE_LINE
        bcc :+
        lda #MOLE_LINE          ; Down on the soil
:       sta raider_y,x

        ldy raider_spot,x       ; Drift towards the turnip
        lda raider_middle,x
        cmp spot_x,y
        beq @there
        bcc :+
        dec raider_middle,x
        dec raider_middle,x
:       inc raider_middle,x
        bne @swoop              ; Always
@there: lda raider_y,x
        cmp #MOLE_LINE
        bne @swoop
        lda #PULLING            ; Got there, in both directions
        sta raider_state,x
        lda #0
        sta raider_time,x

; Swoop from side to side. The swings start small, grow, and shrink again as it
; nears the soil.
@swoop: lda #MOLE_LINE
        sec
        sbc raider_y,x
        cmp raider_time,x
        bcc :+
        lda raider_time,x
:       lsr
        cmp #SWINGS
        bcc :+
        lda #SWINGS-1
:       tay
        lda swing,y
        clc
        adc raider_middle,x
        cmp #RIGHT_EDGE + 1
        bcc @ok
        cmp #RIGHT_EDGE + 50    ; Past one edge or the other?
        lda #0
        bcs @ok
        lda #RIGHT_EDGE
@ok:    sta raider_x,x
        rts

pull:
        lda raider_time,x
        cmp #PULL_TURNS
        bcc @done
        ldy raider_spot,x
        jsr take_turnip
        lda #CLIMBING
        sta raider_state,x
        lda #0
        sta raider_time,x
@done:  rts

climb:
        lda raider_part,x
        sec
        sbc raider_speed
        sta raider_part,x
        bcs @done
        dec raider_y,x
        lda raider_y,x
        cmp #TOP_LINE
        bcs @done
        lda #LEAVING            ; It got away
        sta raider_state,x
        lda #0
        sta raider_time,x
        lda #STOLEN
        jsr play_effect
        jmp say_stolen
@done:  rts

; A pea hit raider X.
pop_raider:
        lda #POP
        jsr play_effect
        ldy raider_state,x
        lda #POPPED
        sta raider_state,x
        lda #0
        sta raider_time,x
        cpy #CLIMBING
        bne :+
        jsr drop_turnip
:       ldy raider_kind,x
        lda raider_points,y
        ldx #0
        jmp add_score

raider_points:                  ; Double what they are worth in the fleet
        .byte $80, $60, $40, $20

PULL_TURNS = 40
POP_TURNS  = 10
TOP_LINE   = 9                  ; Just below the status line

SWINGS = 40
swing:
        .byte    0,    0,    0,    1,    2,    2,    3,    4,    4,    5
        .byte    5,    4,    4,    3,    1,    0,  <-2,  <-4,  <-6,  <-8
        .byte <-10, <-11, <-12, <-12, <-12, <-11, <-10,  <-8,  <-5,  <-2
        .byte    1,    4,    7,   10,   12,   14,   15,   15,   15,   14
