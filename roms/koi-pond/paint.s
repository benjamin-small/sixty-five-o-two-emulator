; Painting the pond, once, at the start.
;
; The picture is a bitmap: every dot has bits of its own. In multicolor, two bits
; make a dot that is two pixels wide, so there are 160 across and 200 down, and
; that takes 8,000 bytes. Storing a picture like that would make this program
; almost three times the size. Drawing it takes less than a second.
;
; The bits don't hold a color. They say where to look one up:
;
;   %00  BACK    the background color, one for the whole picture
;   %01  FIRST   the high four bits of a byte in SCREEN
;   %10  SECOND  the low four bits of the same byte
;   %11  THIRD   a byte in color memory
;
; The last three are for each cell of 4 by 8 dots. So a cell can have any three
; colors, but no more.
;
; Sprites that are behind the picture are only hidden by SECOND and THIRD. So
; the leaves and reeds use those, and the glints on the water use FIRST.

ALL = %01010101                 ; Times a color's bits, makes four dots of it

prepare_picture:
        lda #%00000011          ; The video chip sees the second 16K
        sta CIA2_DIRECTION_A
        lda #%00000010
        sta CIA2_PORT_A
        lda #$FF                ; Keyboard columns out, rows in
        sta CIA1_DIRECTION_A
        lda #0
        sta CIA1_DIRECTION_B
        lda #BLACK
        sta VIC_BORDER
        lda #%00001011          ; Nothing to see while we clear it
        sta VIC_CONTROL_1
        lda #BLUE
        sta VIC_BACKGROUND
        lda #%01111000          ; SCREEN and BITMAP, within the 16K
        sta VIC_MEMORY
        lda #STRAIGHT
        sta VIC_CONTROL_2
        jsr clear_picture
        jsr color_cells
        lda #%00111011          ; Screen on, 25 rows, bitmap
        sta VIC_CONTROL_1
        rts

clear_picture:
        lda #<BITMAP
        sta to
        lda #>BITMAP
        sta to+1
        ldx #32                 ; Pages of 256 bytes
        lda #0
        tay
:       sta (to),y
        iny
        bne :-
        inc to+1
        dex
        bne :-
        rts

; Give each cell its three colors. Those in a row are nearly always the same.
color_cells:
        lda #<SCREEN
        sta to
        lda #>SCREEN
        sta to+1
        lda #<COLORS
        sta from
        lda #>COLORS
        sta from+1
        ldx #0
@row:   ldy #39
@cell:  lda first_second,x
        sta (to),y
        lda third,x
        cpx #REEDS_ROW          ; The reeds need brown
        bcc @store
        cpy #REEDS_WIDTH
        bcc @reeds
        cpy #40 - REEDS_WIDTH
        bcc @store
@reeds: lda #BROWN
@store: sta (from),y
        dey
        bpl @cell
        lda to                  ; Both are 40 cells further on
        clc
        adc #40
        sta to
        sta from
        bcc :+
        inc to+1
        inc from+1
:       inx
        cpx #25
        bne @row
        ldx #FLOWERS-1          ; and the flowers white
:       ldy flower_cell,x
        lda #WHITE << 4 | GREEN
        sta SCREEN + FLOWER_ROW*40,y
        sta SCREEN + FLOWER_ROW*40 + 1,y
        dex
        bpl :-
        rts
.assert <SCREEN = <COLORS, error, "color_cells moves through both as one"

first_second:                   ; The sky, from the top
        .byte BLUE<<4 | WHITE, BLUE<<4 | YELLOW, BLUE<<4 | YELLOW
        .byte BLUE<<4 | PURPLE, PURPLE<<4 | LIGHT_RED, LIGHT_RED<<4 | YELLOW
        ; Its reflection, a little darker
        .byte RED<<4 | ORANGE, PURPLE<<4 | RED, BLUE<<4 | PURPLE
        .byte BLUE<<4 | YELLOW, BLUE<<4 | YELLOW
        ; The pond
        .res 14, LIGHT_BLUE<<4 | GREEN
third:
        .res 11, BLACK          ; Hills
        .res 14, LIGHT_GREEN    ; Leaves

paint_pond:
        jsr paint_sky
        jsr paint_hills
        jsr paint_reflection
        jsr paint_glints
        jsr paint_leaves
        jmp paint_reeds

; Each row of the sky fades from one color to the next, by weaving in more and
; more dots of the second.
SKY_ROWS = 6

paint_sky:
        lda #<BITMAP
        sta to
        lda #>BITMAP
        sta to+1
        ldx #0
@row:   lda #40
        sta count
@cell:  ldy #7
@line:  lda sky_from,x
        eor sky_to,x
        and weave,y
        eor sky_from,x
        sta (to),y
        dey
        bpl @line
        lda to
        clc
        adc #8
        sta to
        bcc :+
        inc to+1
:       dec count
        bne @cell
        inx
        cpx #SKY_ROWS
        bne @row

        ldx #STARS-1
        lda #SECOND
        sta ink
:       lda star_x,x
        sta pen_x
        lda star_y,x
        sta pen_y
        jsr plot
        dex
        bpl :-

        lda #102
        sta left_edge
        lda #9
        sta pen_y
        lda #3
        sta width
        lda #14
        sta height
        lda #<moon
        ldy #>moon
        jmp draw_picture

sky_from:
        .byte BACK*ALL, FIRST*ALL, FIRST*ALL, FIRST*ALL, FIRST*ALL, FIRST*ALL
sky_to:
        .byte FIRST*ALL, FIRST*ALL, FIRST*ALL, SECOND*ALL, SECOND*ALL, SECOND*ALL
weave:                          ; Two bits for each dot that changes
        .byte %00000000
        .byte %00000011
        .byte %00110000
        .byte %11001100
        .byte %00110011
        .byte %11001111
        .byte %11111100
        .byte %11111111

STARS = 13
star_x: .byte  9, 22, 37, 48, 61, 70, 84, 97, 133, 141, 152, 29, 121
star_y: .byte  3, 12,  5, 19,  2, 14,  6, 20,   4,  17,   9, 21,   2

; Hills with trees along the top. `hills` has a height for every fourth dot, and
; we climb or drop to it a dot at a time.
SKY_BOTTOM = REFLECTION_LINE - PICTURE_LINE - 1

paint_hills:
        lda #THIRD
        sta ink
        lda hills
        sta height
        lda #0
        sta pen_x
@column:
        lda pen_x
        lsr
        lsr
        tax
        lda hills,x
        cmp height
        beq @level
        bcc @lower
        inc height
        bne @level              ; Always
@lower: dec height
@level: ldx height
        lda pen_x               ; A treetop on every fourth
        and #3
        cmp #1
        bne :+
        inx
:       lda #SKY_BOTTOM
        sta pen_y
:       jsr plot
        dec pen_y
        dex
        bne :-
        inc pen_x
        lda pen_x
        cmp #160
        bne @column
        rts

hills:  .byte  7,  8,  9, 11, 12, 13, 13, 12, 10,  8,  6,  5,  4,  4,  3,  3,  4,  5,  5,  4
        .byte  3,  3,  2,  3,  3,  4,  5,  6,  8,  9, 11, 12, 14, 15, 15, 14, 12, 11, 10,  9

; Water shows the sky upside down. Take the sky's rows from the bottom up, and
; turn over each cell by putting its bytes on the stack, where the last one in
; is the first one out.
paint_reflection:
        ldx #SKY_ROWS           ; The row to paint
@row:   lda bitmap_low,x
        sta to
        lda bitmap_high,x
        sta to+1
        stx row
        lda #SKY_ROWS*2 - 1     ; The row to copy
        sec
        sbc row
        tay
        lda bitmap_low,y
        sta from
        lda bitmap_high,y
        sta from+1
        lda #40
        sta count
@cell:  ldy #0
:       lda (from),y
        pha
        iny
        cpy #8
        bne :-
        ldy #0
:       pla
        sta (to),y
        iny
        cpy #8
        bne :-
        lda from
        clc
        adc #8
        sta from
        bcc :+
        inc from+1
:       lda to
        clc
        adc #8
        sta to
        bcc :+
        inc to+1
:       dec count
        bne @cell
        inx
        cpx #SKY_ROWS*2 - 1     ; Leave out the darkest
        bne @row
        rts

; Short lines of light, here and there.
GLINTS = 74

paint_glints:
        lda #FIRST
        sta ink
        lda #GLINTS
        sta count
@glint: jsr random
        cmp #152                ; Too far across, so try again
        bcs @glint
        adc #2
        sta pen_x
@height:
        jsr random
        and #127
        cmp #108
        bcs @height
        adc #90
        cmp #FLOWER_ROW*8       ; The flowers' cells have white instead of light
        bcc :+                  ; blue, so leave out their row
        cmp #FLOWER_ROW*8 + 8
        bcc @height
:       sta pen_y
        jsr random
        and #3
        tax
        inx
:       jsr plot
        inc pen_x
        dex
        bpl :-
        dec count
        bne @glint
        rts

paint_leaves:
        ldx #LEAVES-1
@leaf:  stx index
        lda leaf_x,x
        sta left_edge
        lda leaf_y,x
        sta pen_y
        cpx #SMALL_LEAVES
        bcs @big
        lda #3
        sta width
        lda #7
        sta height
        lda #<small_leaf
        ldy #>small_leaf
        bne @draw               ; Always
@big:   lda #4
        sta width
        lda #11
        sta height
        lda #<big_leaf
        ldy #>big_leaf
@draw:  jsr draw_picture
        ldx index
        dex
        bpl @leaf

        ldx #FLOWERS-1
@flower:
        stx index
        lda flower_cell,x
        asl
        asl
        sta left_edge
        lda #FLOWER_ROW*8
        sta pen_y
        lda #2
        sta width
        lda #7
        sta height
        lda #<flower
        ldy #>flower
        jsr draw_picture
        ldx index
        dex
        bpl @flower
        rts

SMALL_LEAVES = 8                ; These come first
LEAVES = 13
leaf_x: .byte  52, 116, 124,  20, 142,  30,  56,  88
        .byte  32,  96,  68, 108,  64
leaf_y: .byte 147, 143, 101, 107, 114, 122, 190, 152
        .byte 137, 135,  95, 180, 134

FLOWERS = 2
FLOWER_ROW = 17
flower_cell:                    ; Across the screen, for each
        .byte 9, 25

; Reeds are drawn from the bottom up. `bend` changes how much a reed leans on
; every line, so it curves.
REEDS_ROW   = 18                ; The first row of cells with reeds
REEDS_WIDTH = 6                 ; How many cells of them there are at each side

paint_reeds:
        ldx #REEDS-1
@reed:  lda reed_x,x
        sta pen_x
        lda reed_bend,x
        sta bend
        lda reed_height,x
        sta height
        lda #199
        sta pen_y
        lda #0
        sta lean
        sta lean_part
@line:  lda #SECOND
        ldy height              ; What is left of it to draw
        cpy #12
        bcs @stalk
        cpy #4
        bcc @stalk
        lda #THIRD              ; The brown part, two dots wide
        sta ink
        inc pen_x
        jsr plot
        dec pen_x
@stalk: sta ink
        jsr plot
        lda lean
        clc
        adc bend
        sta lean
        ldy #0
        cmp #$80                ; Below zero means to the left
        bcc :+
        dey
:       clc
        adc lean_part
        sta lean_part
        tya
        adc pen_x
        sta pen_x
        dec pen_y
        dec height
        bne @line
        dex
        bpl @reed
        rts

REEDS = 10
reed_x:         .byte 6, 9, 11, 14, 18, 142, 145, 148, 150, 154
reed_height:    .byte 40, 51, 33, 44, 28, 30, 47, 36, 53, 42
reed_bend:      .byte 1, <-1, 2, 1, 2, <-1, <-1, <-2, 1, <-1

; Draw the picture at A and Y, which is `width` bytes across and `height` lines
; down, with its top left at `left_edge` and `pen_y`.
draw_picture:
        sta from
        sty from+1
        ldy #0
@line:  lda left_edge
        sta pen_x
        lda width
        sta count
@byte:  lda (from),y
        sta bits
        ldx #4
@dot:   lda #0
        asl bits
        rol
        asl bits
        rol
        beq @next               ; See-through
        sta ink
        jsr plot
@next:  inc pen_x
        dex
        bne @dot
        iny
        dec count
        bne @byte
        inc pen_y
        dec height
        bne @line
        rts

; Put a dot of `ink` at `pen_x` and `pen_y`. Leaves every register as it was.
;
; The bitmap goes cell by cell: the first 8 bytes are the lines of the first
; cell, the next 8 are those of the one to its right, and so on.
plot:
        pha
        txa
        pha
        tya
        pha
        lda pen_y
        lsr                     ; The row of cells
        lsr
        lsr
        tay
        lda #0
        sta to+1
        lda pen_x               ; Every four dots across is 8 bytes on
        and #%11111100
        asl
        rol to+1
        clc
        adc bitmap_low,y
        sta to
        lda to+1
        adc bitmap_high,y
        sta to+1
        lda pen_x               ; Which of the byte's four dots
        and #3
        tax
        lda pen_y               ; Which of the cell's 8 lines
        and #7
        tay
        lda (to),y
        sty temp
        ldy ink                 ; Change only that dot's two bits
        eor four_of,y
        and dot,x
        ldy temp
        eor (to),y
        sta (to),y
        pla
        tay
        pla
        tax
        pla
        rts

four_of:
        .byte BACK*ALL, FIRST*ALL, SECOND*ALL, THIRD*ALL
dot:    .byte %11000000, %00110000, %00001100, %00000011

bitmap_low:
.repeat 25, i
        .byte <(BITMAP + i*320)
.endrepeat
bitmap_high:
.repeat 25, i
        .byte >(BITMAP + i*320)
.endrepeat

; Pictures for the bitmap. `o` is FIRST, `y` is SECOND and `#` is THIRD.
moon:
        pixels "....yyyy...."
        pixels "...yyyyyy..."
        pixels "..yyyyyyyy.."
        pixels "..yyyyyyyy.."
        pixels ".yyyyyyyyyy."
        pixels ".yyyyyyyyyy."
        pixels ".yyyyyyyyyy."
        pixels ".yyyyyyyyyy."
        pixels ".yyyyyyyyyy."
        pixels ".yyyyyyyyyy."
        pixels "..yyyyyyyy.."
        pixels "..yyyyyyyy.."
        pixels "...yyyyyy..."
        pixels "....yyyy...."
big_leaf:
        pixels "....yyyyyyyy...."
        pixels "..yyy######yyy.."
        pixels ".yy##########yy."
        pixels "yy############yy"
        pixels "y##############y"
        pixels "y#############yy"
        pixels "y########yyyyyy."
        pixels "yy#######yy....."
        pixels ".yy###########y."
        pixels "..yyy#######yy.."
        pixels "....yyyyyyyyy..."
small_leaf:
        pixels "...yyyyyy..."
        pixels ".yy######yy."
        pixels "yy########yy"
        pixels "y####yyyyy.."
        pixels "yy#####yy..."
        pixels ".yy#######y."
        pixels "...yyyyyyy.."
flower:
        pixels "...oo..."
        pixels ".o.oo.o."
        pixels ".oooooo."
        pixels "oooyyooo"
        pixels ".ooyyoo."
        pixels "..oooo.."
        pixels "...oo..."
