; The fleet.
;
; Drawing 20 aliens one by one would take several frames. So they aren't: every
; alien in a row is made of the same 6 characters. Draw those 6 a pixel further
; along, and the whole row moves. Only every fourth step do the characters
; themselves have to move along the screen.
;
; The rows take turns to move, bottom row first. That spreads the work out, and
; makes the fleet ripple as it goes.

; Move on by however many rows are due: none, one or two.
move_fleet:
        lda aliens
        beq @done
        lda fleet_part
        clc
        adc fleet_speed
        sta fleet_part
        bcc @done
        jsr move_row
        lda aliens
        cmp #HURRY              ; The last few go twice as fast
        bcs @done
        lda fleet_way
        cmp #DOWN               ; Going down is the most work, so never twice
        bne move_row
@done:  rts

move_row:
        ldx next_row
        lda #1
        sta row_moved,x
        lda fleet_way
        beq @left
        cmp #RIGHT
        beq @right
        inc row_top,x
        lda #1
        sta row_color,x
        lda #2                  ; Both screens need the row, and need whatever
        sta row_sank,x          ; it leaves behind cleaned up
        bne @stale              ; Always
@left:  dec row_x,x
        lda row_x,x
        and #3
        cmp #3
        bne @next
        beq @moved              ; Always
@right: inc row_x,x
        lda row_x,x
        and #3
        bne @next
@moved: lda #2                  ; It is a whole tile further on
@stale: sta row_stale,x
@next:  dec next_row
        bpl @done
        lda #FLEET_ROWS-1
        sta next_row
        inc flap
        jmp choose_way
@done:  rts

; Every row has moved. Which way now? The edges are where the outermost aliens
; that are left reach the side of the screen.
choose_way:
        lda fleet_way
        cmp #DOWN
        beq @turn
        cmp #RIGHT
        beq @right
        ldx #$FF                ; Find the first column with anyone in it
:       inx
        lda column_count,x
        beq :-
        lda row_x
        clc
        adc column_x,x
        cmp #FLEET_OFFSET + 1
        bcs @done
        lda #RIGHT
        bne @edge               ; Always
@right: ldx #FLEET_COLUMNS
:       dex
        lda column_count,x
        beq :-
        lda row_x + FLEET_ROWS-1
        clc
        adc column_x,x
        cmp #FLEET_OFFSET + RIGHT_EDGE
        bcc @done
        lda #LEFT
@edge:  sta fleet_turn
        lda row_top
        cmp #FLEET_LOWEST
        bcs @turn               ; Low enough already
        lda #DOWN
        sta fleet_way
@done:  rts
@turn:  lda fleet_turn
        sta fleet_way
        rts

; While the beam is away, change the shapes of the rows that moved, and the
; colors of any that went down.
show_fleet:
        ldx #FLEET_ROWS-1
@row:   lda row_moved,x
        beq @colors
        lda #0
        sta row_moved,x
        jsr show_shapes
@colors:
        lda row_color,x
        beq @next
        lda #0
        sta row_color,x
        jsr show_colors
@next:  dex
        bpl @row
        rts

; Give row X's 6 characters the right picture at the right offset.
show_shapes:
        lda flap
        lsr
        and #1
        ora shape_image,x
        tay
        stx index
        lda row_x,x
        jsr find_picture
        ldx index
        lda fleet_shape_low,x
        sta to
        lda #>(CHARSET + FLEET_TILE*8)
        sta to+1
        ldy #47
:       lda (picture),y
        sta (to),y
        dey
        bpl :-
        rts

; Row X has moved down. Give the lower row of the screen it is on now its color,
; and make what is above the fleet sky again.
show_colors:
        ldy row_top,x
        iny
        lda fleet_color,x
        jsr color_row
        cpx #0
        bne @done
        dey
        dey
        lda #GREEN + MULTI
        jmp color_row
@done:  rts

; Give all of row Y of the screen the color in A. Changes nothing else.
color_row:
        sty temp
        pha
        lda row_low,y
        sta to
        lda row_high,y
        ora #>COLORS
        sta to+1
        pla
        ldy #39
:       sta (to),y
        dey
        bpl :-
        ldy temp
        rts

; Put the rows that have changed on the hidden screen.
draw_fleet:
        ldx #FLEET_ROWS-1
@row:   lda row_stale,x
        beq @next
        dec row_stale,x
        jsr draw_row
@next:  dex
        bpl @row
        rts

draw_row:
        lda row_x,x
        lsr
        lsr
        ldy row_top,x
        clc
        adc map_low,y
        sta to
        lda map_high,y
        adc #0
        ora hidden
        sta to+1
        lda map_row,x
        sta from
        lda #>fleet_map
        sta from+1
        jsr @line
        lda from
        clc
        adc #MAP_WIDTH
        sta from
        lda to
        clc
        adc #40
        sta to
        bcc :+
        inc to+1
:       jsr @line
        lda row_sank,x
        beq @done
        dec row_sank,x
        lda to                  ; Clean up the row it left, two above this one
        sec
        sbc #80
        sta to
        bcs :+
        dec to+1
:       lda #BLANK
        ldy #MAP_WIDTH-1
.repeat MAP_WIDTH
        sta (to),y
        dey
.endrepeat
@done:  rts

@line:  ldy #MAP_WIDTH-1
.repeat MAP_WIDTH
        lda (from),y
        sta (to),y
        dey
.endrepeat
        rts

; Changing who is in the fleet.

; Row X of the fleet arrives. Its shape is text, in levels.s.
fill_row:
        lda #1
        sta row_moved,x
        sta row_color,x
        lda #2
        sta row_stale,x
        ldy row_top,x           ; There is nobody there yet, so nobody will see
        lda fleet_color,x       ; the color change
        jsr color_row
        txa
        asl
        asl
        asl
        tay
        lda #FLEET_COLUMNS
        sta last
@alien: lda (fleet_text),y
        cmp #'.'
        beq @next
        lda #1
        sta alive,y
        inc aliens
        tya
        and #FLEET_COLUMNS-1
        tax
        inc column_count,x
        sty index
        jsr map_alien
        ldy index
@next:  iny
        dec last
        bne @alien
        rts

; Put alien Y's 6 characters in the map: two down, then the next two.
map_alien:
        tya
        lsr
        lsr
        lsr
        tax
        lda map_place,y
        tay
        lda fleet_tile,x
        clc
.repeat 3, i
        sta fleet_map+i,y
        adc #1
        sta fleet_map+MAP_WIDTH+i,y
        adc #1
.endrepeat
        rts

; Take alien X out of the fleet, with a puff if there is one to spare.
pop_alien:
        jsr remove_alien
        ldy #PUFFS-1
:       lda puff_time,y
        beq @found
        dey
        bpl :-
        rts
@found: lda #PUFF_TURNS
        sta puff_time,y
        stx puff_alien,y
        ldy map_place,x
        lda #PUFF_TILE
        sta fleet_map,y
        lda #PUFF_TILE+1
        sta fleet_map+MAP_WIDTH,y
        lda #PUFF_TILE+2
        sta fleet_map+1,y
        lda #PUFF_TILE+3
        sta fleet_map+MAP_WIDTH+1,y
        rts

; Take alien X out of the fleet. Keeps X.
remove_alien:
        lda #0
        sta alive,x
        dec aliens
        txa
        and #FLEET_COLUMNS-1
        tay
        lda column_count,y
        sec
        sbc #1
        sta column_count,y
        ; Carry on into its characters.

unmap_alien:
        ldy map_place,x
        lda #BLANK
.repeat 3, i
        sta fleet_map+i,y
        sta fleet_map+MAP_WIDTH+i,y
.endrepeat
        txa
        lsr
        lsr
        lsr
        tay
        lda #2
        sta row_stale,y
        rts

; Clear away puffs that have been there long enough.
clear_puffs:
        ldy #PUFFS-1
@puff:  lda puff_time,y
        beq @next
        sec
        sbc #1
        sta puff_time,y
        bne @next
        ldx puff_alien,y
        sty index
        jsr unmap_alien
        ldy index
@next:  dey
        bpl @puff
        rts

; Send everyone away at once.
empty_fleet:
        lda #BLANK
        ldx #FLEET_ROWS * 2 * MAP_WIDTH
:       sta fleet_map-1,x
        dex
        bne :-
        txa
        ldx #ALIENS-1
:       sta alive,x
        dex
        bpl :-
        ldx #FLEET_COLUMNS-1
:       sta column_count,x
        dex
        bpl :-
        sta aliens
        sta puff_time
        sta puff_time+1
        lda #2
        ldx #FLEET_ROWS-1
:       sta row_stale,x
        dex
        bpl :-
        rts

; Finding aliens.

; Pick any alien in the fleet. Returns its number in X, and where it is in A (x)
; and Y (the row of the screen). There has to be one.
pick_alien:
        jsr random
        and #ALIENS-1
        tax
:       lda alive,x
        bne find_alien
        dex
        bpl :-
        ldx #ALIENS-1
        bne :-                  ; Always

; Where alien X is: A is how far across, and Y the row of the screen.
find_alien:
        txa
        lsr
        lsr
        lsr
        tay
        lda row_top,y
        pha
        txa
        and #FLEET_COLUMNS-1
        sty temp
        tay
        lda column_x,y
        ldy temp
        clc
        adc row_x,y
        sec
        sbc #FLEET_OFFSET
        sta temp
        pla
        tay
        lda temp
        rts

; Which alien is at thing X? Returns with carry set and its number in Y, or
; carry clear if there is none.
;
; The aliens are evenly spaced, so there is no need to look at each. How far the
; thing is into the fleet gives the row and column it is in, and then all that
; is left to ask is whether anyone is still there.
alien_at:
        ldy #FLEET_ROWS-1
@row:   lda row_top,y
        asl
        asl
        asl
        sta temp
        lda thing_y,x
        sec
        sbc temp
        cmp #ALIEN_HEIGHT       ; Above the row is a huge number, so no as well
        bcc @here
        dey
        bpl @row
        clc
        rts
@here:  lda thing_x,x
        clc
        adc #FLEET_OFFSET
        sec
        sbc row_x,y
        bcc @none
        cmp #FLEET_COLUMNS * ALIEN_SPACING
        bcs @none
        sty temp
        tay
        lda column_at,y
        bmi @none               ; Between two columns
        asl temp
        asl temp
        asl temp
        ora temp
        tay
        lda alive,y
        lsr                     ; Into carry
        rts
@none:  clc
        rts

ALIEN_HEIGHT = 12               ; A little over 10, to be kind
HURRY        = 6
PUFF_TURNS   = 10

fleet_color:
        .byte PURPLE + MULTI, CYAN + MULTI, YELLOW + MULTI, RED + MULTI
fleet_tile:
.repeat FLEET_ROWS, i
        .byte FLEET_TILE + i*6
.endrepeat
shape_image:                    ; The first picture for each row
.repeat FLEET_ROWS, i
        .byte ALIEN_IMAGE + i*4
.endrepeat
fleet_shape_low:
.repeat FLEET_ROWS, i
        .byte <(CHARSET + (FLEET_TILE + i*6)*8)
.endrepeat
map_row:
.repeat FLEET_ROWS, i
        .byte <(fleet_map + i*2*MAP_WIDTH)
.endrepeat
.assert >fleet_map = >(fleet_map + FLEET_ROWS*2*MAP_WIDTH - 1), error, "fleet_map crosses a page"

map_place:                      ; Where each alien goes in the map
.repeat FLEET_ROWS, r
.repeat FLEET_COLUMNS, c
        .byte r*2*MAP_WIDTH + 1 + c*3
.endrepeat
.endrepeat

; Where the map goes on the screen, for each row, if FLEET_OFFSET is added.
map_low:
        .byte 0
.repeat FLEET_LOWEST + FLEET_ROWS*2 - 1, i
        .byte <((i+1)*40 - FLEET_OFFSET/4 - 1)
.endrepeat
map_high:
        .byte 0
.repeat FLEET_LOWEST + FLEET_ROWS*2 - 1, i
        .byte >((i+1)*40 - FLEET_OFFSET/4 - 1)
.endrepeat

column_x:
.repeat FLEET_COLUMNS, i
        .byte i * ALIEN_SPACING
.endrepeat
column_at:                      ; The other way round, or $FF for a gap
.repeat FLEET_COLUMNS, i
        .res ANIMAL_WIDTH, i
        .res ALIEN_SPACING - ANIMAL_WIDTH, $FF
.endrepeat
