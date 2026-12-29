; Drawing a screen. The mole walks from one to the next, and the picture goes dark
; for a moment while the new one is drawn.

FIRST_SHAPE     = 64            ; After the letters
CREATURE_TILES  = 32
BRICK_TILE      = FIRST_SHAPE + 5*4 + 4
SHAPES_ADDRESS  = FIRST_SHAPE * 16
SHAPES_LENGTH   = 5*4 * 16      ; Five pictures of four tiles
COMMON_ADDRESS  = SHAPES_ADDRESS + SHAPES_LENGTH
CREATURES_ADDRESS = $1000 + CREATURE_TILES * 16
CREATURES_LENGTH  = 2*4 * 16

; Draw the screen that the mole has come into.
enter_screen:
        lda cell_x
        sta entry_x
        lda cell_y
        sta entry_y
        lda #0
        sta walked
        sta digging
        jsr save_game
        jsr go_dark

        ; The world is four screens wide and four high, and a region is two by two.
        ; So one bit of each number says which region.
        lda screen
        and #%1000
        lsr a
        lsr a
        sta region
        lda screen
        and #%0010
        lsr a
        ora region
        sta region
        cmp region_drawn
        beq @same_region
        jsr change_region
@same_region:
        jsr fill_room
        jsr draw_room
        jsr draw_status
        jsr place_mole
        jsr draw_sprites
        ; Carry on into show_again.

show_again:
        jsr wait_for_picture
        lda #1
        sta showing
        rts

; Stop showing a picture. Its memory can only be filled while nothing is shown.
go_dark:
        jsr wait_for_picture
        lda #0
        sta showing
        sta outbox
        sta PICTURE_SHOW
        rts

; A new region: switch to its bank, play its tune, then copy its shapes and colors.
; The cartridge has memory for shapes in place of a ROM, so that the same tile
; can be a hedge here and a crystal there.
change_region:
        jsr stop_tune           ; It is in the bank that is about to go
        lda region
        sta region_drawn
        jsr choose_bank
        lda REGION_TUNE
        ldx REGION_TUNE+1
        jsr play_tune

        lda REGION_SHAPES
        ldx REGION_SHAPES+1
        jsr copy_from
        lda #>SHAPES_ADDRESS
        ldx #<SHAPES_ADDRESS
        jsr copy_to
        lda #>SHAPES_LENGTH
        ldx #<SHAPES_LENGTH
        jsr copy_shapes

        lda REGION_CREATURE_SHAPES
        ldx REGION_CREATURE_SHAPES+1
        jsr copy_from
        lda #>CREATURES_ADDRESS
        ldx #<CREATURES_ADDRESS
        jsr copy_to
        lda #>CREATURES_LENGTH
        ldx #<CREATURES_LENGTH
        jsr copy_shapes

copy_colors:
        lda REGION_PALETTES
        ldx REGION_PALETTES+1
        jsr copy_from
        lda #$3F                ; Colors are at $3F00
        ldx #0
        jsr copy_to
        ldy #0
:       lda (from),y            ; Four sets for the background
        sta PICTURE_DATA
        iny
        cpy #16
        bne :-
        lda PICTURE_DATA        ; The next address is the backdrop again. Skip it
        ldx #0
:       lda mole_colors,x
        sta PICTURE_DATA
        inx
        cpx #3
        bne :-
:       lda (from),y            ; And one for the creatures
        sta PICTURE_DATA
        iny
        cpy #20
        bne :-
        rts

; Where to copy from: X is the high byte and A the low one.
copy_from:
        sta from
        stx from+1
        rts

; Where in the video chip's memory to copy to: A is the high byte.
copy_to:
        sta PICTURE_ADDRESS
        stx PICTURE_ADDRESS
        rts

; Copy to the video chip: A is the high byte of how many, and X the low one.
copy_shapes:
        sta count
        ldy #0
        cpx #0
        beq @pages
@byte:  lda (from),y            ; The part that isn't a whole 256
        sta PICTURE_DATA
        iny
        dex
        bne @byte
        tya
        clc
        adc from
        sta from
        bcc @pages
        inc from+1
@pages: ldy #0
@page:  lda count
        beq @done
        dec count
:       lda (from),y
        sta PICTURE_DATA
        iny
        bne :-
        inc from+1
        bne @page
@done:  rts

; What is the same in every region. This is done once, at the start.
copy_common_shapes:
        lda #0
        tax
        jsr copy_to
        lda #<letters
        ldx #>letters
        jsr copy_from
        ldx #64                 ; Letters have one color, so they are stored once
@letter:
        ldy #0                  ; and sent twice, as both bits of each pixel
:       lda (from),y
        sta PICTURE_DATA
        iny
        cpy #8
        bne :-
        ldy #0
:       lda (from),y
        sta PICTURE_DATA
        iny
        cpy #8
        bne :-
        lda from
        clc
        adc #8
        sta from
        bcc :+
        inc from+1
:       dex
        bne @letter

        lda #<common_shapes
        ldx #>common_shapes
        jsr copy_from
        lda #>COMMON_ADDRESS
        ldx #<COMMON_ADDRESS
        jsr copy_to
        lda #0
        ldx #<COMMON_LENGTH
        jsr copy_shapes
        lda #<mole_shapes
        ldx #>mole_shapes
        jsr copy_from
        lda #$10
        ldx #0
        jsr copy_to
        lda #>MOLE_LENGTH
        ldx #<MOLE_LENGTH
        jmp copy_shapes

; Read this screen's map from its bank into `room`. What has been dug or found
; since is left out, and creatures are taken off to be moved about.
fill_room:
        lda screen              ; Which of the region's four screens
        and #1
        sta temp
        lda screen
        lsr a
        and #2
        ora temp
        tax
        lda REGION_MAPS
        clc
        adc map_low,x
        sta from
        lda REGION_MAPS+1
        adc map_high,x
        sta from+1

        lda screen              ; Tunnels take 32 bytes a screen
        lsr a
        lsr a
        lsr a                   ; Which of two pages
        clc
        adc dug_pages
        sta dug+1
        lda screen
        asl a
        asl a
        asl a
        asl a
        asl a
        sta dug

        lda #0
        sta creatures
        ldy #0
@cell:  lda (from),y
        cmp #SOIL
        beq @soil
        cmp #BURIED
        beq @buried
        cmp #SEED
        beq @seed
        cmp #CREATURE
        bne @keep
        jsr add_creature
@floor: lda #FLOOR
@keep:  sta room,y
        iny
        cpy #CELLS
        bne @cell
        rts

@soil:  jsr is_dug
        bne @floor
        lda #SOIL
        bne @keep
@buried:
        jsr is_dug
        bne @seed
        lda #BURIED
        bne @keep
@seed:  ldx screen
        lda seed_here,x
        and found
        bne @floor
        lda #SEED
        bne @keep

map_low:        .byte <(0*CELLS), <(1*CELLS), <(2*CELLS), <(3*CELLS)
map_high:       .byte >(0*CELLS), >(1*CELLS), >(2*CELLS), >(3*CELLS)

; Which of the eight seeds each screen has, as a bit
seed_here:
        .byte 0, %00000001, 0, %00000010
        .byte 0, %00000100, 0, %00001000
        .byte 0, 0, 0, %00010000
        .byte %00100000, %01000000, 0, %10000000

; Whether cell Y has been dug. Each byte is for eight cells. Leaves Y alone.
is_dug: jsr find_dug_bit
        and (dug),y
        php
        ldy temp
        plp                     ; What the AND found, not what LDY did
        rts

; Leaves the bit for cell Y in A, its byte in Y, and the cell in `temp`.
find_dug_bit:
        sty temp
        tya
        and #7
        tax
        tya
        lsr a
        lsr a
        lsr a
        tay
        lda bit_for,x
        rts
bit_for:
        .byte 1, 2, 4, 8, 16, 32, 64, 128

; Remember that cell Y has been dug.
set_dug:
        jsr find_dug_bit
        ora (dug),y
        sta (dug),y
        ldy temp
        rts

; The whole picture. A cell is two tiles wide and two high.
draw_room:
        lda #$20                ; Below four rows of tiles for the status
        ldx #$80
        jsr copy_to
        lda #0
        sta row
@row:   ldy #0                  ; The upper halves
        jsr draw_halves
        ldy #2                  ; The lower ones
        jsr draw_halves
        lda row
        clc
        adc #16
        sta row
        cmp #CELLS
        bne @row

        ; Then which of four sets of colors to use, for every four cells.
        lda #$23
        ldx #$C8
        jsr copy_to
        ldx #0
@block: jsr colors_of_block
        sta PICTURE_DATA
        inx
        inx
        txa
        and #%00001111
        bne @block
        txa
        clc
        adc #16                 ; Skip a row, as that one is done
        tax
        cpx #CELLS + 16
        bcc @block
        rts

; Half of each cell in a row: Y is 0 for the upper half, and 2 for the lower.
draw_halves:
        sty temp
        ldx row
        ldy #16
@cell:  tya
        pha
        ldy room,x
        lda tile_of,y
        clc
        adc temp
        sta PICTURE_DATA
        adc #1
        sta PICTURE_DATA
        pla
        tay
        inx
        dey
        bne @cell
        rts

;             floor plant wall soil thing seed buried
tile_of:
        .byte 64,   68,   72,  76,  80,   84,  76
colors_of:
        .byte 0,    1,    0,   1,   2,    2,   1

; The colors of the four cells with X at their top left, two bits for each.
colors_of_block:
        ldy room+17,x
        lda colors_of,y
        asl a
        asl a
        ldy room+16,x
        ora colors_of,y
        asl a
        asl a
        ldy room+1,x
        ora colors_of,y
        asl a
        asl a
        ldy room,x
        ora colors_of,y
        rts

; The name of the region, and how many seeds there are so far.
draw_status:
        lda #$20
        ldx #$00
        jsr copy_to
        ldx #4*32
        lda #' '
:       sta PICTURE_DATA
        dex
        bne :-
        lda #$23
        ldx #$C0
        jsr copy_to
        ldx #4                  ; The left half in white, and the right in yellow
        lda #%00000000
:       sta PICTURE_DATA
        dex
        bne :-
        ldx #4
        lda #%11111111
:       sta PICTURE_DATA
        dex
        bne :-

        lda REGION_TITLE
        ldx REGION_TITLE+1
        jsr copy_from
        lda #$20
        ldx #$42
        jsr copy_to
        jsr print
        lda #<seeds_text
        ldx #>seeds_text
        jsr copy_from
        lda #$20
        ldx #$52
        jsr copy_to
        jsr print
        lda #$20
        ldx #<SEEDS_ADDRESS
        jsr copy_to
        jsr count_seeds
        sta PICTURE_DATA
        rts

SEEDS_ADDRESS = $2058
seeds_text:
        .byte "SEEDS 0 OF 8", 0

; The digit for how many seeds have been found. Leaves X alone.
count_seeds:
        lda found
        ldy #'0'
@bit:   lsr a
        bcc :+
        iny
:       bne @bit                ; Until no bits are left
        bcs @bit
        tya
        rts

; Write the text at `from`, up to a 0.
print:  ldy #0
:       lda (from),y
        beq @done
        sta PICTURE_DATA
        iny
        bne :-
@done:  rts

; Cell Y has changed. Its four tiles and their colors go in the outbox, to be sent
; when the picture is finished.
redraw_cell:
        sty temp
        ldx room,y
        lda tile_of,x
        sta outbox+3
        clc
        adc #1
        sta outbox+4
        adc #1
        sta outbox+8
        adc #1
        sta outbox+9
        lda temp                ; Two rows of tiles to a cell, 32 tiles to a row
        lsr a
        lsr a
        lsr a
        lsr a                   ; The row of cells
        clc
        adc #2                  ; The status is two rows of them
        pha
        lsr a
        lsr a
        ora #$20
        sta outbox
        sta outbox+5
        pla
        ror a
        ror a
        ror a
        and #%11000000
        sta outbox+1
        lda temp
        and #%00001111
        asl a
        ora outbox+1
        sta outbox+1
        ora #%00100000          ; The row of tiles below
        sta outbox+6
        lda #2
        sta outbox+2
        sta outbox+7

        lda temp                ; The top left cell of its block of four
        and #%11101110
        tax
        jsr colors_of_block
        sta outbox+13
        lda #$23
        sta outbox+10
        txa
        lsr a
        lsr a
        and #%00111000
        sta outbox+11
        txa
        and #%00001110
        lsr a
        ora outbox+11
        clc
        adc #$C8
        sta outbox+11
        lda #1
        sta outbox+12
        lda #0
        sta outbox+14
        ldy temp
        rts

; Send what is in the outbox: an address, how many bytes and the bytes, over and
; over until an address that starts with 0.
send_outbox:
        ldx #0
@next:  lda outbox,x
        beq @done
        sta PICTURE_ADDRESS
        lda outbox+1,x
        sta PICTURE_ADDRESS
        ldy outbox+2,x
@byte:  lda outbox+3,x
        sta PICTURE_DATA
        inx
        dey
        bne @byte
        inx
        inx
        inx
        bne @next
@done:  lda #0
        sta outbox
        rts
