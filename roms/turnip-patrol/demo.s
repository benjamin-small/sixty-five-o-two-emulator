; The demo: how the game plays itself. It pushes the same stick as a person
; would, and knows only what they could see.

think_if_demo:
        lda demo
        bne think
        rts

; What matters most right now? The first of these that applies.
think:
        lda #0
        sta stick

        ldx #FIRST_TURNIP-1     ; Slime about to land on us: step aside
@slime: lda thing_kind,x
        beq :+
        lda thing_y,x
        cmp #MOLE_LINE - 40
        bcc :+
        jsr touching_mole
        bcc dodge
:       dex
        cpx #FIRST_SLIME
        bcs @slime

        ldx #THINGS-1           ; A turnip falling: get under it
@turnip:
        lda thing_kind,x
        cmp #TURNIP
        bne :+
        lda thing_x,x
        sec
        sbc #2
        bcs head_for
        lda #0
        beq head_for            ; Always
:       dex
        cpx #FIRST_TURNIP
        bcs @turnip

        ldy #CLIMBING           ; A raider getting away, or one on its way: shoot
@state: ldx #RAIDERS-1
@raider:
        tya
        cmp raider_state,x
        bne :+
        lda raider_x,x
        jmp head_for
:       dex
        bpl @raider
        dey
        bne @state

        ldx #ALIENS-1           ; Otherwise, the lowest alien
@alien: lda alive,x
        bne @found
        dex
        bpl @alien
        rts
@found: jsr find_alien
        ldy fleet_way           ; Aim a little ahead of it
        clc
        adc ahead,y
        cmp #RIGHT_EDGE + 1
        bcc head_for
        lda mole_x              ; It is about to turn back, so wait
        ; Carry on.

; Head for A across the screen, and shoot when we are nearly there.
head_for:
        sec
        sbc mole_x
        bcc @left
        cmp #3
        bcc shoot
        lda #STICK_RIGHT
        bne push                ; Always
@left:  cmp #<-2
        bcs shoot
        lda #STICK_LEFT
push:   ora stick
        sta stick
        rts
shoot:  lda #STICK_FIRE
        bne push                ; Always

; Thing X is coming down on us. Go whichever way is shorter.
dodge:
        jsr shoot               ; Might as well
        lda thing_x,x
        sec
        sbc #ANIMAL_WIDTH/2 - 2
        cmp mole_x
        bcc @right
        lda mole_x
        beq @right              ; At the edge already
        lda #STICK_LEFT
        bne push                ; Always
@right: lda mole_x
        cmp #RIGHT_EDGE
        lda #STICK_RIGHT
        bcc push
        lda #STICK_LEFT
        bne push                ; Always

ahead:                          ; Going left, right and down
        .byte <-3, 3, 0
