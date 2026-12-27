; The maze: reading the map, and putting pellets in it.

; Turn the map into three things: `links`, which says where paths go; the
; picture of the maze in BACKDROP; and the same picture on the screen.
build_maze:
        jsr fill_with_soil
        jsr dig_paths
        jsr shape_soil
        jsr add_stones
        ldy #NEST
        lda #NEST_TILE
        jsr draw_object
        jsr close_nest_to_owls
        jmp show_backdrop

; Start with solid earth, including a row above the screen and one below the
; maze, so that every edge has soil beyond it.
fill_with_soil:
        ldx #0
        lda #SOIL_TILE
:       sta BACKDROP-$100,x
        sta BACKDROP,x
        sta BACKDROP+$100,x
        sta BACKDROP+$200,x
        sta BACKDROP+$300,x
        inx
        bne :-
        rts

; Go through the map place by place, digging it out and noting its paths.
dig_paths:
        lda #<(map + MAP_WIDTH + 1)     ; The first place on the map
        sta from
        lda #>(map + MAP_WIDTH + 1)
        sta from+1
        lda #0
        sta row
@row:   lda #0
        sta column
@place: jsr dig_place
        inc column
        lda column
        cmp #COLUMNS
        bne @place
        lda from                ; Two lines down the map
        clc
        adc #MAP_WIDTH * 2
        sta from
        bcc :+
        inc from+1
:       inc row
        lda row
        cmp #ROWS
        bne @row
        rts

dig_place:
        jsr find_place
        lda column
        asl
        tay
        lda (from),y            ; What the map says is here
        cmp #MAP_STONES
        beq @done
        lda #FLOOR_TILE         ; Dig out four tiles
        ldy #0
        sta (to),y
        iny
        sta (to),y
        ldy #40
        sta (to),y
        iny
        sta (to),y

        lda column              ; Is there a path to the right?
        asl
        tay
        iny
        lda (from),y
        cmp #MAP_PATH
        bne @down
        lda #FLOOR_TILE
        ldy #2
        sta (to),y
        ldy #42
        sta (to),y
        ldy here
        lda links,y
        ora #1 << RIGHT
        sta links,y
        lda links+1,y
        ora #1 << LEFT
        sta links+1,y

@down:  lda column              ; And one down?
        asl
        adc #MAP_WIDTH          ; Carry is clear
        tay
        lda (from),y
        cmp #MAP_PATH
        bne @done
        lda #FLOOR_TILE
        ldy #80
        sta (to),y
        iny
        sta (to),y
        ldy here
        lda links,y
        ora #1 << DOWN
        sta links,y
        lda links+16,y
        ora #1 << UP
        sta links+16,y
@done:  rts

; Set `here` to the place at `row` and `column`, and `to` to its top left tile
; in BACKDROP.
find_place:
        lda row
        asl
        asl
        asl
        asl
        ora column
        sta here
        tay
; The same for the place in Y.
find_tiles:
        tya
        lsr
        lsr
        lsr
        lsr
        tax
        lda place_row,x
        tax
        tya
        and #$0F
        tay
        lda place_column,y
        clc
        adc row_low,x
        sta to
        lda row_high,x
        adc #0
        ora #TO_BACKDROP
        sta to+1
        rts

; Give each piece of soil the shape that fits its neighbors: which of the four
; sides has more soil decides which of 16 characters it gets.
shape_soil:
        lda #<(BACKDROP - 40)   ; The tile above the first one
        sta to
        lda #>(BACKDROP - 40)
        sta to+1
        lda #22
        sta rows_left
@row:   lda #40
        sta columns_left
@tile:  ldy #40
        jsr is_soil
        bne @next
        lda #SOIL_TILE
        sta code
        ldx #3
@side:  ldy side_offset,x
        jsr is_soil
        bne :+
        lda code
        ora way_bit,x
        sta code
:       dex
        bpl @side
        ldy #40
        lda code
        sta (to),y
@next:  inc to
        bne :+
        inc to+1
:       dec columns_left
        bne @tile
        dec rows_left
        bne @row

        ; The three rows below the maze are for the status line.
        ldx #119
        lda #FLOOR_TILE
:       sta BACKDROP + 22*40,x
        dex
        bpl :-
        rts

; Is the tile at offset Y soil? If so, the Z flag is set.
is_soil:
        lda (to),y
        and #$F0
        cmp #SOIL_TILE
        rts

side_offset:                    ; Up, right, down, left of offset 40
        .byte 0, 41, 80, 39
way_bit:
        .byte 1 << UP, 1 << RIGHT, 1 << DOWN, 1 << LEFT
way_change:                     ; What each way adds to a place's number
        .byte <-16, 1, 16, <-1

; Places with no way in are lumps of soil. Decorate them.
add_stones:
        lda #0
        sta row
@row:   lda #0
        sta column
@place: jsr find_place
        ldy here
        lda links,y
        bne @next
        lda #STONES_TILE
        jsr draw_object
@next:  inc column
        lda column
        cmp #COLUMNS
        bne @place
        inc row
        lda row
        cmp #ROWS
        bne @row
        rts

; Owls stay out of the nest, so they have their own copy of the links.
close_nest_to_owls:
        ldx #PLACES-1
:       lda links,x
        sta owl_links,x
        dex
        bpl :-
        ldx #3
@side:  lda #NEST
        clc
        adc way_change,x
        tay                     ; The place on that side of the nest
        txa
        eor #2                  ; It leads back the opposite way
        stx temp
        tax
        lda way_bit,x
        eor #$FF
        and owl_links,y
        sta owl_links,y
        ldx temp
        dex
        bpl @side
        rts

; Copy the whole maze to the stage and the screen.
show_backdrop:
        ldx #0
@next:
.repeat 4, page
        lda BACKDROP + page*$100,x
        sta STAGE + page*$100,x
        sta SCREEN + page*$100,x
        and #$1F
        tay
        lda object_colors,y
        sta COLORS + page*$100,x
.endrepeat
        inx
        bne @next
        rts

; Put a pellet everywhere the map has one.
fill_maze:
        lda #<(map + MAP_WIDTH + 1)
        sta from
        lda #>(map + MAP_WIDTH + 1)
        sta from+1
        ldy #0
@row:   sty row
        ldx #0
@place: stx column
        txa
        asl
        tay
        lda (from),y
        cmp #MAP_PELLET
        bne @next
        lda row
        asl
        asl
        asl
        asl
        ora column
        tay
        jsr put_pellet
@next:  ldx column
        inx
        cpx #COLUMNS
        bne @place
        lda from
        clc
        adc #MAP_WIDTH * 2
        sta from
        bcc :+
        inc from+1
:       ldy row
        iny
        cpy #ROWS
        bne @row
        rts

; Put a pellet at the place in Y, and show it at once.
put_pellet:
        lda #1
        sta pellets,y
        lda #PELLET_TILE
        jsr draw_object
        jmp show_object

; Draw a 2 by 2 tile object at the place in Y. A is its first character. This
; changes the backdrop; the screen catches up when an animal next moves off it,
; or straight away with `show_object`.
draw_object:
        ldx #1
        cmp #FLOOR_TILE         ; Bare floor is one character four times
        bne :+
        dex
:       stx grow
        sta code
        jsr find_tiles
        lda to
        sta under
        lda to+1
        ora #TO_STAGE
        sta under+1
        ldx #0
@tile:  ldy object_offset,x
        lda code
        sta (to),y
        sta (under),y
        clc
        adc grow
        sta code
        inx
        cpx #4
        bne @tile
        rts

object_offset:
        .byte 0, 1, 40, 41

; Copy the object just drawn from the backdrop to the screen.
show_object:
        lda to
        sta spot
        sta cell
        lda to+1
        and #>SCREEN | 3
        sta spot+1
        clc
        adc #TO_COLORS
        sta cell+1
        ldx #3
@tile:  ldy object_offset,x
        lda (to),y
        sta (spot),y
        stx grow
        and #$1F
        tax
        lda object_colors,x
        sta (cell),y
        ldx grow
        dex
        bpl @tile
        rts

place_row:                      ; The row of tiles each row of places starts at
.repeat ROWS, i
        .byte i*3 + 1
.endrepeat
place_column:
.repeat COLUMNS, i
        .byte i*3 + 1
.endrepeat

row_low:                        ; Where each row of the screen starts
.repeat 25, i
        .byte <(SCREEN + i*40)
.endrepeat
row_high:
.repeat 25, i
        .byte >(SCREEN + i*40)
.endrepeat

; The map. Change it and rebuild to make your own maze. Every other character
; is a place; the ones between are walls or paths.
;
;   .  a place with a pellet      #  soil
;   O  the nest                      (a space) a path
;   V  an owl's starting place    %  stones, with no way in
;
; The game counts on 80 pellets, the nest and owls being where they are, and no
; dead ends, because owls never turn round.
MAP_WIDTH  = COLUMNS*2 + 1
MAP_PATH   = ' '
MAP_PELLET = '.'
MAP_STONES = '%'
map:
        .byte "###########################"
        .byte "#V . . . . . . . . . . . V#"
        .byte "# ### ##### ##### ##### # #"
        .byte "#.#%#. .#%#.#%#. . . . .#.#"
        .byte "# ### # ### ### # # # ### #"
        .byte "#.#. .#. . . . .#.#.#.#%#.#"
        .byte "# # ##### ### ### # # ### #"
        .byte "#. . . . . . O . . . . . .#"
        .byte "##### ##### # ### # ### # #"
        .byte "#. . .#%#%#.#.#%#.#. . .#.#"
        .byte "# # # ##### # ### ### # # #"
        .byte "#.#.#.#. . .#. .#. . .#.#.#"
        .byte "# # # # # ### # # ##### # #"
        .byte "#. . . .#. . .#. . . . . V#"
        .byte "###########################"
