; Creatures. Each region has its own kind, and the code that decides what one does
; is in the region's bank. What they all need is here.

; The map has a creature in cell Y. Leaves Y alone.
add_creature:
        ldx creatures
        cpx #MOST_CREATURES
        bcs @full
        tya
        jsr times_16
        sta creature_x,x
        tya
        and #%11110000
        sta creature_y,x
        lda #0
        sta creature_left,x
        txa
        and #1
        sta creature_way,x      ; One to the right and the next to the left
        inc creatures
@full:  rts

move_creatures:
        ldx creatures
@next:  dex
        bmi @done
        stx moving
        jsr REGION_MOVE         ; A different routine in every bank
        ldx moving
        jmp @next
@done:  rts

; Set the carry flag if something is in the way of creature X.
look_ahead:
        lda creature_y,x
        sta temp
        lda creature_x,x
        lsr a
        lsr a
        lsr a
        lsr a
        ora temp                ; Its own cell
        ldy creature_way,x
        beq @right
        dey
        beq @left
        dey
        beq @down
        sec                     ; Up
        sbc #16
        bcs @look
        sec
        rts                     ; Creatures stay on their screen
@right: tay
        and #%00001111
        cmp #15
        beq @edge
        iny
        tya
        bne @look
@left:  tay
        and #%00001111
        beq @edge
        dey
        tya
        jmp @look
@down:  clc
        adc #16
        cmp #CELLS
        bcs @edge
@look:  tay
        lda room,y
        cmp #WALL               ; Sets the carry flag for a wall and all after it
        rts
@edge:  sec
        rts

; Move creature X a pixel the way it is going.
walk_creature:
        dec creature_left,x
        ldy creature_way,x
        beq @right
        dey
        beq @left
        dey
        beq @down
        dec creature_y,x
        rts
@right: inc creature_x,x
        rts
@left:  dec creature_x,x
        rts
@down:  inc creature_y,x
        rts
