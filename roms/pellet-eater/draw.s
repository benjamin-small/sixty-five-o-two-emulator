; Drawing the animals.
;
; The screen is a grid of characters, 8 pixels square, and the game moves its
; animals more finely than that. The trick is to give each animal its own spare
; characters. Every turn we copy whatever is behind it into those, draw the
; animal over the top at exactly the right pixel, and put them on the screen.
;
; An animal is 16 pixels square, so it covers 4 tiles, or 6 between places.
; There are two sets of spare characters: while one set is showing, we draw in
; the other, so nobody sees a half-drawn owl.

FIRST_SPARE = $80               ; The first of the spare characters
SPARES_EACH = 9                 ; 3 columns of 3, though at most 6 are used

prepare_graphics:
        lda #%00000011          ; The video chip sees the first 16K
        sta CIA2_DIRECTION_A
        sta CIA2_PORT_A
        lda #$FF                ; Keyboard columns out, rows in
        sta CIA1_DIRECTION_A
        lda #0
        sta CIA1_DIRECTION_B
        lda #%00011100          ; Screen at $0400, characters at $3000
        sta VIC_MEMORY
        lda #%00011011          ; Screen on, 25 rows
        sta VIC_CONTROL_1
        lda #%00011000          ; 40 columns, multicolor
        sta VIC_CONTROL_2
        lda #BROWN
        sta VIC_BACKGROUND
        lda #BLACK
        sta VIC_BORDER
        lda #ORANGE
        sta VIC_SHARED_1
        lda #YELLOW
        sta VIC_SHARED_2

        lda #TILES_EACH         ; Both tile lists start empty
        sta tiles_end+1

        ldx #0                  ; Copy our characters into place
:       lda characters,x
        sta CHARSET,x
        lda characters+$100,x
        sta CHARSET+$100,x
        lda characters+$200,x
        sta CHARSET+$200,x
        inx
        bne :-
        ; Carry on into the tables.

; For every possible byte of picture, work out which pixels behind it still
; show. Two bits make a pixel, and 00 is see-through.
make_solid_table:
        ldx #0
@byte:  stx temp
        lda #%11111111
        ldy #%11000000
@pixel: sty code
        pha
        tya
        and temp
        beq @clear
        pla
        eor code                ; Something here, so hide what is behind
        jmp :+
@clear: pla
:       lsr code
        lsr code
        ldy code
        bne @pixel
        sta SOLID,x
        inx
        bne @byte
        ; Carry on into the pictures.

; Animals can be 0, 1, 2 or 3 pixels into a tile, and shifting a picture takes
; a while. So make all four versions of each once, now. Each is 3 bytes wide
; and 16 lines high, stored a column at a time.
shift_pictures:
        lda #<pictures
        sta from
        lda #>pictures
        sta from+1
        lda #<IMAGES
        sta to
        lda #>IMAGES
        sta to+1
        lda #IMAGE_COUNT
        sta last
@picture:
        lda #0
        sta fine                ; Pixels to shift by
@shift: ldx #0                  ; Line
@line:  txa
        asl
        tay
        lda (from),y
        sta temp
        iny
        lda (from),y
        sta code
        lda #0
        sta grow
        ldy fine
        beq @store
:       lsr temp                ; Two bits make a pixel
        ror code
        ror grow
        lsr temp
        ror code
        ror grow
        dey
        bne :-
@store: txa
        tay
        lda temp
        sta (to),y
        tya
        clc
        adc #16
        tay
        lda code
        sta (to),y
        tya
        clc
        adc #16
        tay
        lda grow
        sta (to),y
        inx
        cpx #16
        bne @line
        lda to
        clc
        adc #48
        sta to
        bcc :+
        inc to+1
:       inc fine
        lda fine
        cmp #4
        bne @shift
        lda from
        clc
        adc #32
        sta from
        bcc :+
        inc from+1
:       dec last
        bne @picture
        rts

; Work out where on the screen each actor is, and which picture it shows.
place_actors:
        ldx #ACTORS-1
@actor: lda place,x
        and #$0F
        tay
        lda column_x,y
        sta x_at,x
        lda place,x
        lsr
        lsr
        lsr
        lsr
        tay
        lda row_y,y
        sta y_at,x
        lda heading,x           ; Now add the steps, whichever way they go
        beq @up
        cmp #DOWN
        beq @down
        bcs @left
        lda step,x
        lsr
        clc
        adc x_at,x
        sta x_at,x
        bne @picture            ; Always
@left:  lda step,x
        lsr
        sta temp
        lda x_at,x
        sec
        sbc temp
        sta x_at,x
        bne @picture            ; Always
@up:    lda y_at,x
        sec
        sbc step,x
        sta y_at,x
        bne @picture            ; Always
@down:  lda step,x
        clc
        adc y_at,x
        sta y_at,x

@picture:
        lda turns               ; Owls beat their wings, not all together
        lsr
        lsr
        lsr
        clc
        adc actor_phase,x
        and #1
        clc
        adc #OWL_IMAGE
        sta image,x
        dex
        bpl @actor

        lda mode
        cmp #CAUGHT
        beq @curled
        cmp #GAME_OVER
        bne :+
@curled:
        lda #CURLED_IMAGE
        sta image+HAMSTER
        rts
:       lda step+HAMSTER        ; Two pictures for each way, for its legs
        lsr
        lsr
        lsr
        and #1
        sta temp
        lda heading+HAMSTER
        asl
        ora temp
        ldx cheeks
        cpx #LOADED
        bcc :+
        ora #STUFFED_IMAGE
:       sta image+HAMSTER
        rts

actor_phase:
        .byte 0, 0, 1, 0

column_x:                       ; In double pixels
.repeat COLUMNS, i
        .byte i * SPACING/2 + 4
.endrepeat
row_y:
.repeat ROWS, i
        .byte i * SPACING + 8
.endrepeat

; Draw every actor into spare characters, and list the tiles they cover. The
; hamster goes last, on top.
draw_actors:
        ldx buffer
        lda list_start,x
        sta tile_count
        ldx #ACTORS-1
:       stx actor
        jsr draw_actor
        ldx actor
        dex
        bpl :-
        ldx buffer
        lda tile_count
        sta tiles_end,x
        rts

list_start:
        .byte 0, TILES_EACH

draw_actor:
        ; Find the picture at the right offset.
        ldy image,x
        lda image_low,y
        sta picture
        lda image_high,y
        sta picture+1
        lda x_at,x
        and #3                  ; Pixels into the tile
        tay
        lda shift_offset,y
        clc
        adc picture
        sta picture
        bcc :+
        inc picture+1
:       lda #2                  ; Two tiles wide, or three between tiles
        cpy #1                  ; Sets carry if Y is not 0
        adc #0
        sta columns_left

        ; The same down the screen.
        lda actor_color,x
        sta color
        lda y_at,x
        and #7
        sta fine
        cmp #1
        lda #2
        adc #0
        sta rows_high

        ; Find its top left tile, on the screen and among the spares.
        lda y_at,x
        lsr
        lsr
        lsr
        tay
        lda x_at,x
        lsr
        lsr
        clc
        adc row_low,y
        sta cell
        lda row_high,y
        adc #0
        sta cell+1
        lda buffer
        asl
        asl
        ora actor
        tay
        lda spare_code,y
        sta tile
        lda spare_low,y
        sta strip
        lda spare_high,y
        sta strip+1

@column:
        jsr copy_behind
        jsr draw_column
        ; On to the next column.
        dec columns_left
        beq @done
        lda picture
        clc
        adc #16
        sta picture
        bcc :+
        inc picture+1
:       lda strip
        clc
        adc #24
        sta strip
        bcc :+
        inc strip+1
:       lda tile
        clc
        adc #3
        sta tile
        inc cell
        bne @column
        inc cell+1
        bne @column             ; Always
@done:  rts

; Draw one column of the picture, 16 lines, over what copy_behind put in the
; spare characters.
draw_column:
        lda strip
        clc
        adc fine
        sta to
        lda strip+1
        adc #0
        sta to+1
        ldy #15
        lda busy
        bne @line
.repeat 16                      ; Over bare floor, just store the picture.
        lda (picture),y         ; Written out 16 times, as this is where the
        sta (to),y              ; game spends the most time
        dey
.endrepeat
        rts

@line:  lda (picture),y         ; Otherwise, keep what shows through it
        beq :+                  ; Nothing on this line
        tax
        lda (to),y
        and SOLID,x
        ora (picture),y
        sta (to),y
:       dey
        bpl @line
        rts

; For each tile in one column under the actor: note it in the list, and copy
; what is there now into the spare character that will replace it. Sets `busy`
; if any of them has something on it.
copy_behind:
        lda cell
        sta under
        lda cell+1
        ora #TO_STAGE           ; Not the screen: other actors may be there
        sta under+1
        lda tile
        sta code
        lda rows_high
        sta rows_left
        lda #0
        sta busy
        sta offset              ; How far down the strip we are
@tile:  ldx tile_count
        lda under
        sta tile_low,x
        lda under+1
        sta tile_high,x
        lda code
        sta tile_code,x
        lda color
        sta tile_color,x
        inc tile_count

        ldy #0
        lda (under),y           ; The character there now
        tax
        lda code
        sta (under),y
        inc code
        cpx #FLOOR_TILE
        bne @copy
        ldy offset              ; Usually it is bare floor, which is quick
        lda #0
.repeat 8
        sta (strip),y
        iny
.endrepeat
        sty offset
        bne @below              ; Always

@copy:  jsr copy_character
        sta busy
@below: dec rows_left
        beq @done
        lda under               ; One row down
        clc
        adc #40
        sta under
        bcc @tile
        inc under+1
        bne @tile               ; Always
@done:  rts

; Copy character X to `strip` plus `offset`, and move `offset` past it. Returns
; something other than 0 in A.
copy_character:
        txa                     ; Its shape is at CHARSET + 8 times its number
        asl
        asl
        asl
        sec
        sbc offset              ; so that one index does for both
        sta from
        php                     ; Shifting would lose what that borrowed
        txa
        lsr
        lsr
        lsr
        lsr
        lsr
        ora #>CHARSET
        plp
        sbc #0
        sta from+1
        ldy offset
.repeat 8
        lda (from),y
        sta (strip),y
        iny
.endrepeat
        sty offset
        tya
        rts

actor_color:
        .byte WHITE + MULTI, PURPLE + MULTI, GREEN + MULTI, CYAN + MULTI

shift_offset:
        .byte 0, 48, 96, 144
image_low:
.repeat IMAGE_COUNT, i
        .byte <(IMAGES + i*192)
.endrepeat
image_high:
.repeat IMAGE_COUNT, i
        .byte >(IMAGES + i*192)
.endrepeat

spare_code:                     ; For each actor in each of the two sets
.repeat ACTORS*2, i
        .byte FIRST_SPARE + i*SPARES_EACH
.endrepeat
spare_low:
.repeat ACTORS*2, i
        .byte <(CHARSET + (FIRST_SPARE + i*SPARES_EACH) * 8)
.endrepeat
spare_high:
.repeat ACTORS*2, i
        .byte >(CHARSET + (FIRST_SPARE + i*SPARES_EACH) * 8)
.endrepeat

; Swap the picture: put back what was under the animals, then show the tiles we
; drew last turn. The beam is below the maze now, so nobody sees it happen.
show_actors:
        ldy #0
        lda buffer              ; The other list is the one showing
        eor #1
        tax
        lda tiles_end,x
        sta last
        lda list_start,x
        tax
@back:  cpx last
        beq @show
        lda tile_low,x
        sta to
        sta from
        sta cell
        lda tile_high,x
        and #>SCREEN | 3        ; The list has addresses on the stage
        sta to+1
        ora #TO_BACKDROP
        sta from+1
        lda to+1
        clc
        adc #TO_COLORS
        sta cell+1
        lda (from),y
        sta (to),y
        stx code
        and #$1F
        tax
        lda object_colors,x
        sta (cell),y
        ldx code
        inx
        bne @back               ; Always

@show:  ldx buffer
        lda tiles_end,x
        sta last
        lda list_start,x
        tax
@tile:  cpx last
        beq @swap
        lda tile_low,x
        sta to
        sta from
        sta under
        sta cell
        lda tile_high,x
        sta under+1
        and #>SCREEN | 3
        sta to+1
        ora #TO_BACKDROP
        sta from+1
        lda to+1
        clc
        adc #TO_COLORS
        sta cell+1
        lda tile_code,x
        sta (to),y
        lda tile_color,x
        sta (cell),y
        lda (from),y            ; Clear the stage for the next turn
        sta (under),y
        inx
        bne @tile               ; Always
@swap:  lda buffer
        eor #1
        sta buffer
        rts
