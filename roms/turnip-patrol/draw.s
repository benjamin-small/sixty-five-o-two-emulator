; Drawing.
;
; There are two screens. The video chip shows one while we draw on the other,
; and once a frame they swap, so nobody sees a half-drawn alien. It also means
; that anything that changes has to be drawn twice, once on each.
;
; The screen is a grid of characters, 8 pixels square, and things move more
; finely than that. The trick is to give each thing its own spare characters.
; Every turn we copy whatever is behind it into those, draw it over the top at
; exactly the right pixel, and put them on the screen.
;
; Color belongs to a place on the screen, not to a character. So each row keeps
; one color, and things take the color of the row they fly through. That is why
; raiders turn green when they leave the fleet.

; Draw one line of the picture, keeping what shows through it.
.macro draw_line_over
        .local nothing
        lda (picture),y
        beq nothing
        tax
        lda (to),y
        and SOLID,x
        ora (picture),y
        sta (to),y
nothing:
        dey
.endmacro

SPARES_EACH  = 9                ; For a raider: 3 columns of 3
RAIDER_SPARE = FIRST_SPARE
MOLE_SPARE   = RAIDER_SPARE + RAIDERS*2*SPARES_EACH
THING_SPARE  = MOLE_SPARE + 2*6 ; 2 each, and then 2 more each for turnips
.assert THING_SPARE + THINGS*2*2*2 <= 256, error, "not enough characters"

SPLIT_LINE   = 50 + SOIL_LINE   ; The last line of sky, for the video chip

prepare_graphics:
        lda #%00000011          ; The video chip sees the first 16K
        sta CIA2_DIRECTION_A
        sta CIA2_PORT_A
        lda #$FF                ; Keyboard columns out, rows in
        sta CIA1_DIRECTION_A
        lda #0
        sta CIA1_DIRECTION_B
        lda #%00011011          ; Screen on, 25 rows
        sta VIC_CONTROL_1
        lda #%00011000          ; 40 columns, multicolor
        sta VIC_CONTROL_2
        lda #BLACK
        sta VIC_BORDER
        lda #WHITE
        sta VIC_SHARED_1
        lda #>SCREEN_A
        sta hidden
        lda #TILES_EACH         ; Both tile lists start empty
        sta tiles_end+1

        ldx #0                  ; Copy our characters into place
:       lda characters,x
        sta CHARSET,x
        lda characters+$100,x
        sta CHARSET+$100,x
        lda characters+$200,x
        sta CHARSET+$200,x
        lda characters+$300,x
        sta CHARSET+$300,x
        inx
        bne :-

        lda #>CHARSET           ; Note where each shape is: 8 bytes each
        sta temp
        lda #0
:       sta SHAPE_LOW,x
        pha
        lda temp
        sta SHAPE_HIGH,x
        pla
        clc
        adc #8
        bcc :+
        inc temp
:       inx
        bne :--
        ; Carry on into the other tables.

.include "pictures.s"

; Have the video chip interrupt us when the beam reaches the soil.
prepare_interrupt:
        lda #<soil_colors
        sta IRQ_VECTOR
        lda #>soil_colors
        sta IRQ_VECTOR+1
        lda #SPLIT_LINE
        sta VIC_LINE            ; Writing it chooses the line to interrupt on
        lda #1
        sta VIC_INTERRUPTED     ; Forget any interrupt from before
        sta VIC_INTERRUPTS
        rts

; The video chip has one background color, and two that all characters share.
; The sky and the soil need different ones, so this changes them as the beam
; crosses from one to the other. `show_screen` changes them back.
;
; It is not a routine that anything calls. The processor drops what it is doing
; and comes here, and RTI takes it back. So every register has to be left as it
; was found.
soil_colors:
        pha
        txa
        pha
        ldx #7                  ; Wait for the beam to reach the right border,
:       dex                     ; where a change of color can't be seen
        bne :-
        lda #BROWN
        ldx #ORANGE
        sta VIC_BACKGROUND
        stx VIC_SHARED_2
        lda #1
        sta VIC_INTERRUPTED     ; Dealt with
        pla
        tax
        pla
        rti

; Swap the screens. The beam is below the picture now, so nobody sees it happen.
show_screen:
        ldx buffer
        lda screen_setting,x
        sta VIC_MEMORY
        lda #BLACK
        sta VIC_BACKGROUND
        lda #GRAY
        sta VIC_SHARED_2
        txa
        eor #1
        sta buffer
        lda hidden
        eor #OTHER_SCREEN
        sta hidden
        jmp show_fleet

screen_setting:                 ; Which screen, and characters at $3000
        .byte %11101100, %11111100

; Bring the hidden screen up to date. It shows how things were two turns ago.
draw_screen:
        jsr erase_things
        jsr draw_fleet
        jsr draw_patch
        ldx buffer
        lda list_start,x
        sta tile_count
        jsr draw_mole
        jsr draw_raiders
        jsr draw_things
        ldx buffer
        lda tile_count
        sta tiles_end,x
        rts

list_start:
        .byte 0, TILES_EACH

; Put back what was under everything that moves, last one first, in case two
; were on the same tile.
erase_things:
        ldy buffer
        ldx tiles_end,y
        lda list_start,y
        sta last
        ldy #0
        cpx last
        beq @done
@tile:  dex
        lda tile_low,x
        sta to
        lda tile_high,x
        sta to+1
        lda tile_under,x
        sta (to),y
        cpx last
        bne @tile
@done:  rts

; The mole is always level with the characters and has only sky behind it, so it
; is quicker to draw than the raiders.
draw_mole:
        jsr choose_mole_image
        tay
        lda mole_x
        jsr find_picture
        ldx buffer
        lda mole_spare_low,x
        sta to
        lda mole_spare_high,x
        sta to+1
        ldy #47
.repeat 48
        lda (picture),y
        sta (to),y
        dey
.endrepeat
        lda mole_spare,x
        sta code
        lda mole_x
        lsr
        lsr
        clc
        adc #<(MOLE_ROW*40)
        sta under
        lda #>(MOLE_ROW*40)
        adc #0
        ora hidden
        sta under+1
@column:
        ldy #0
        jsr put_tile
        ldy #40
        jsr put_tile
        inc under
        bne :+
        inc under+1
:       dec columns_left
        bne @column
        rts

; Put the next spare character at `under` plus Y, and note it in the list.
put_tile:
        ldx tile_count
        tya
        clc
        adc under
        sta tile_low,x
        lda under+1
        adc #0
        sta tile_high,x
        lda (under),y
        sta tile_under,x
        lda code
        sta (under),y
        inc code
        inc tile_count
        rts

; Which of its pictures the mole should have, in A.
choose_mole_image:
        lda dizzy
        beq :+
        lsr
        lsr
        lsr
        and #1
        clc
        adc #DIZZY_IMAGE
        rts
:       lda ducking
        beq :+
        lda #DUCK_IMAGE
        rts
:       lda facing
        eor #RIGHT
        asl
        sta temp
        lda running
        beq :+
        lda turns
        lsr
        lsr
        lsr
        and #1
:       ora temp
        clc
        adc #MOLE_IMAGE
        rts

; Point `picture` at image Y, shifted to suit something at A across the screen.
; Also sets `columns_left` to how many tiles wide it is.
find_picture:
        and #3                  ; Pixels into the tile
        tax
        lda image_low,y
        clc
        adc shift_offset,x
        sta picture
        lda image_high,y
        adc #0
        sta picture+1
        lda #2                  ; Two tiles wide, or three between tiles
        cpx #1                  ; Sets carry if X is not 0
        adc #0
        sta columns_left
        rts

draw_raiders:
        ldx #RAIDERS-1
@raider:
        lda raider_state,x
        beq @next
        stx index
        jsr draw_raider
        ldx index
@next:  dex
        bpl @raider
        rts

draw_raider:
        jsr choose_raider_image
        tay
        lda raider_x,x
        jsr find_picture

        ldx index
        ldy #SHORT              ; The same down the screen. Without a turnip,
        lda #2                  ; it is short enough to never need a third
        sta rows_high
        lda raider_y,x
        and #7
        sta fine
        beq :+
        lda raider_state,x
        cmp #CLIMBING
        bne :+
        inc rows_high
:       lda raider_state,x
        cmp #CLIMBING
        bne :+
        ldy #TALL
:       sty height

        ; Find its top left tile, on the screen and among the spares.
        lda raider_y,x
        lsr
        lsr
        lsr
        tay
        lda raider_x,x
        jsr find_cell
        txa
        asl
        ora buffer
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

; Which of its pictures raider X should have, in A.
choose_raider_image:
        lda raider_state,x
        cmp #POPPED
        bcc @flying
        beq :+
        lda #LEAVE_IMAGE
        rts
:       lda #POP_IMAGE
        rts
@flying:
        lda turns
        lsr
        lsr
        lsr
        and #1                  ; Two pictures of each, to flap
        ldy raider_state,x
        cpy #CLIMBING
        bne :+
        ora #2                  ; and two more with a turnip
:       sta temp
        lda raider_kind,x
        asl
        asl
        ora temp
        rts                     ; ALIEN_IMAGE is 0, so there is nothing to add

; Point `cell` at the tile in row Y of the hidden screen, A across it.
find_cell:
        lsr
        lsr
        clc
        adc row_low,y
        sta cell
        lda row_high,y
        adc #0
        ora hidden
        sta cell+1
        rts

; Draw one column of the picture, `height` lines, over what copy_behind put in
; the spare characters. This is where the game spends the most time, so instead
; of a loop, each step is written out 16 times. A short picture starts part way
; through.
draw_column:
        lda strip
        clc
        adc fine
        sta to
        lda strip+1
        adc #0
        sta to+1
        ldy height
        dey
        lda busy
        bne @over
        cpy #TALL-1
        bne @short
.repeat TALL-SHORT              ; Over empty sky, just store the picture
        lda (picture),y
        sta (to),y
        dey
.endrepeat
@short:
.repeat SHORT
        lda (picture),y
        sta (to),y
        dey
.endrepeat
        rts
@over:  cpy #TALL-1
        bne draw_over
.repeat TALL-SHORT
        draw_line_over
.endrepeat
draw_over:                      ; From here, it draws lines Y to 0
.repeat SHORT
        draw_line_over
.endrepeat
        rts

; For each tile in one column under something: note it in the list, copy what is
; there now into the spare character that will replace it, and replace it. Sets
; `busy` if any of them has something on it.
copy_behind:
        lda cell
        sta under
        lda cell+1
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
        ldy #0
        lda (under),y           ; The character there now
        sta tile_under,x
        inc tile_count
        tax
        lda code
        sta (under),y
        inc code
        cpx #BLANK
        bne @copy
        ldy offset              ; Usually it is empty sky, which is quick
        lda #0
.repeat 8
        sta (strip),y
        iny
.endrepeat
        sty offset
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

@copy:  lda SHAPE_LOW,x         ; Copy the shape of what is there, from
        sec                     ; `offset` earlier, so that one index does for
        sbc offset              ; both
        sta from
        lda SHAPE_HIGH,x
        sbc #0
        sta from+1
        ldy offset
.repeat 8
        lda (from),y
        sta (strip),y
        iny
.endrepeat
        sty offset
        sty busy                ; Any number but 0 will do
        jmp @below

; Small things are up to 8 lines high. Most stay within one column of tiles, but
; turnips can be between two.
draw_things:
        ldx #THINGS-1
@thing: lda thing_kind,x
        beq @next
        stx index
        jsr draw_thing
        ldx index
@next:  dex
        bpl @thing
        rts

draw_thing:
        tay
        lda thing_y,x
        and #7
        sta fine
        clc
        adc thing_height,y
        cmp #9                  ; Sets carry if it reaches the next tile
        lda #1
        adc #0
        sta rows_high
        lda thing_shape,y
        sta code
        lda #1
        sta columns_left
        lda thing_x,x           ; Peas and turnips can be 0 to 3 pixels into a
        and #3                  ; tile, and have a picture for each
        beq :+
        cpy #TURNIP
        bne :+
        inc columns_left
:       clc
        adc code
        sta shape
        lda thing_y,x
        lsr
        lsr
        lsr
        tay
        lda thing_x,x
        jsr find_cell
        txa
        asl
        ora buffer
        tay
        lda thing_spare_code,y
        sta tile
        lda thing_spare_low,y
        sta strip
        lda thing_spare_high,y
        sta strip+1
        jsr @column
        dec columns_left
        bne :+
        rts
:       lda shape               ; The right side of a turnip
        clc
        adc #4
        sta shape
        inc cell
        bne :+
        inc cell+1
:       lda tile
        clc
        adc #THINGS*2*2         ; More spare characters, after everyone's first
        sta tile
        lda strip
        clc
        adc #THINGS*2*2*8
        sta strip
        bcc @column
        inc strip+1

@column:
        ldy shape
        lda small_low,y
        sta picture
        lda small_high,y
        sta picture+1
        jsr copy_behind
        lda strip
        clc
        adc fine
        sta to
        lda strip+1
        adc #0
        sta to+1
        ldy #7
        lda busy
        bne @over
.repeat 8
        lda (picture),y
        sta (to),y
        dey
.endrepeat
        rts
@over:
.repeat 8
        draw_line_over
.endrepeat
        rts

                                ; nothing, pea, slime, turnip, splat
thing_height:
        .byte 0, 4, 6, 8, 8
thing_shape:                    ; In art.s
        .byte 0, 0, 4, 5, 13

; Where each row starts, from the start of a screen.
row_low:
.repeat 25, i
        .byte <(i*40)
.endrepeat
row_high:
.repeat 25, i
        .byte >(i*40)
.endrepeat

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
small_low:
.repeat SMALL_SHAPES, i
        .byte <(small_shapes + i*8)
.endrepeat
small_high:
.repeat SMALL_SHAPES, i
        .byte >(small_shapes + i*8)
.endrepeat

; Everything that moves has two sets of spare characters, one for each screen.
spare_code:
.repeat RAIDERS*2, i
        .byte RAIDER_SPARE + i*SPARES_EACH
.endrepeat
spare_low:
.repeat RAIDERS*2, i
        .byte <(CHARSET + (RAIDER_SPARE + i*SPARES_EACH) * 8)
.endrepeat
spare_high:
.repeat RAIDERS*2, i
        .byte >(CHARSET + (RAIDER_SPARE + i*SPARES_EACH) * 8)
.endrepeat
mole_spare:
        .byte MOLE_SPARE, MOLE_SPARE + 6
mole_spare_low:
        .byte <(CHARSET + MOLE_SPARE*8), <(CHARSET + (MOLE_SPARE+6)*8)
mole_spare_high:
        .byte >(CHARSET + MOLE_SPARE*8), >(CHARSET + (MOLE_SPARE+6)*8)
thing_spare_code:
.repeat THINGS*2, i
        .byte THING_SPARE + i*2
.endrepeat
thing_spare_low:
.repeat THINGS*2, i
        .byte <(CHARSET + (THING_SPARE + i*2) * 8)
.endrepeat
thing_spare_high:
.repeat THINGS*2, i
        .byte >(CHARSET + (THING_SPARE + i*2) * 8)
.endrepeat
