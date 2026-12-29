; Drawing everything the first time, in the dark: the hills, the trees and the train.
; The sky and the ground have files of their own.

; Pictures from `hill-tiles.s`. The two screens are side by side, so a line is 64 tiles.
.macro scene art
        .repeat .strlen(art), i
            .if .strat(art, i) = ' '
                .byte SCENE_BACK
            .elseif .strat(art, i) = '#'
                .byte SCENE_FULL
            .elseif .strat(art, i) = '/'
                .byte $42
            .elseif .strat(art, i) = '\'
                .byte $43
            .elseif .strat(art, i) = '('
                .byte $44
            .elseif .strat(art, i) = '['
                .byte $45
            .elseif .strat(art, i) = ']'
                .byte $46
            .elseif .strat(art, i) = ')'
                .byte $47
            .elseif .strat(art, i) = 'A'
                .byte $48
            .elseif .strat(art, i) = 'B'
                .byte $49
            .elseif .strat(art, i) = 's'
                .byte $4A
            .elseif .strat(art, i) = 'r'
                .byte $4B
            .elseif .strat(art, i) = 'R'
                .byte $4C
            .elseif .strat(art, i) = 'C'
                .byte $50
            .elseif .strat(art, i) = 'D'
                .byte $51
            .elseif .strat(art, i) = 'S'
                .byte $52
            .elseif .strat(art, i) = 'q'
                .byte $53
            .elseif .strat(art, i) = 'Q'
                .byte $54
            .elseif .strat(art, i) = 'E'
                .byte $58
            .elseif .strat(art, i) = 'F'
                .byte $59
            .else
                .error "the scene has nothing for this letter"
            .endif
        .endrepeat
.endmacro

SCENERY_ROWS = 8

; `/` and `\` are steep, `([` goes up gently and `])` comes down.
scenery:
        SCENE_BACK .set $40
        SCENE_FULL .set $41
        scene "                                                                "
        scene "    ([#])   /##])([#\([##])    ([])    ([##])                   "
        scene " ([######\([###############])([#####])/######])([])([##])/])    "
        scene "################################################################"

; Tall trees are three tiles high, and round and small ones two.
        SCENE_BACK .set $41
        SCENE_FULL .set $4F
        scene "        AB   ABAB  ABAB AB    AB AB ABABAB     AB           ABAB"
        scene "s ss  rRCD s CDCDssCDCD CD ss CD CD CDCDCDrRrR CDsss rR rRssCDCD"
        scene "S SS  qQEF S EFEFSSEFEF EF SS EF EF EFEFEFqQqQ EFSSS qQ qQSSEFEF"
        scene "################################################################"

; Pictures from the others
BLACK    = $4F
WHEEL    = $C4
RAIL     = $C5                  ; Nothing, but with the top of the rail
MAP_LINE = 42
MAP_STOP = 43

; Turn the picture off, so that there is time to change all of it.
go_dark:
        jsr wait_for_picture
        lda #0
        sta showing
        sta PICTURE_SHOW
        sta BOARD_QUIET
        sta outbox
        sta outbox_end
        rts

show_again:
        jsr draw_sprites
        lda #1
        sta showing
        jmp wait_for_picture

draw_scene:
        jsr send_colors
        lda #$20
        jsr start_screen
        ldx #0                  ; Stars, and the moon among them
:       lda stars,x
        sta PICTURE_DATA
        inx
        cpx #64
        bne :-
        ldy #0
        jsr draw_scenery
        jsr draw_train
        jsr finish_screen
        lda #$24
        jsr start_screen
        ldx #64
        jsr skip_tiles
        ldy #32
        jsr draw_scenery
        ldx #5 * 32             ; The train is never on the second screen
        lda #BLACK
        jsr repeat_tile
        ldx #32                 ; But when the ground starts to move, this can be
        lda #RAIL               ; seen for a moment at the right edge
        jsr repeat_tile
        jsr finish_screen

        lda #0                  ; All the ground that can be seen, and a little more
        sta column
        sta column+1
        sta column_stop
:       jsr draw_ground
        jsr send_outbox
        jsr find_needed
        bcs :-
        rts

; Start writing at the top of the screen whose address starts with A. Its first six
; rows are empty.
start_screen:
        bit PICTURE_STATUS
        sta PICTURE_ADDRESS
        lda #0
        sta PICTURE_ADDRESS
        ldx #6 * 32
skip_tiles:
        lda #' '
repeat_tile:
        sta PICTURE_DATA
        dex
        bne repeat_tile
        rts

; Eight rows of hills and trees, from column Y of 64.
draw_scenery:
        lda #<scenery
        sta from
        lda #>scenery
        sta from+1
        sty temp
        lda #SCENERY_ROWS
        sta count
@row:   ldy temp
        ldx #32
:       lda (from),y
        sta PICTURE_DATA
        iny
        dex
        bne :-
        lda from
        clc
        adc #64
        sta from
        bcc :+
        inc from+1
:       dec count
        bne @row
        rts

; The rows for the ground come later. After them are the colors: one byte for every
; four by four tiles, two bits for each quarter of those.
finish_screen:
        ldx #8 * 32 / 2
        jsr skip_tiles
        ldx #8 * 32 / 2
        jsr skip_tiles
        ldy #0
@next:  lda screen_colors,y
        ldx #8
:       sta PICTURE_DATA
        dex
        bne :-
        iny
        cpy #8
        bne @next
        rts
screen_colors:
        .byte %00000000, %00000000      ; The sky
        .byte %01010101, %01010101      ; Hills and trees
        .byte %10101010, %11111010      ; The train, and the ground from halfway
        .byte %11111111, %11111111

send_colors:
        bit PICTURE_STATUS
        lda #$3F
        sta PICTURE_ADDRESS
        lda #$00
        sta PICTURE_ADDRESS
        ldx #0
:       lda colors,x
        sta PICTURE_DATA
        inx
        cpx #32
        bne :-
        rts
colors:
        .byte $0F, $01, $28, $30        ; Night, moonlight and white
        .byte $0F, $01, $03, $13        ; The same night, hills, and moonlight on them
        .byte $0F, $16, $28, $10        ; Red, lamplight and steel
        .byte $0F, $0A, $00, $38        ; Grass, stone and lamplight
        .byte $0F, $36, $11, $30        ; Skin, a blue coat and white
        .byte $0F, $36, $15, $10        ; Skin, a red coat and gray
        .byte $0F, $36, $00, $10        ; Smoke
        .byte $0F, $16, $28, $30        ; The train on the map

stars:
        .byte 0, 0, 0, 38, 0, 0, 0, 0, 0, 39, 0, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 39, 0, 0, 0, 0, 40, 41, 0, 0, 0, 0
        .byte 0, 0, 0, 0, 0, 0, 39, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 0, 0, 39, 0, 0, 38, 0, 0, 0, 44, 45, 0, 0, 38, 0

; Six rows: a carriage twice, then the engine, then nothing.
TRAIN_COLUMNS = 23
draw_train:
        ldx #0
@row:   ldy #TRAIN_COLUMNS
:       lda train,x
        sta PICTURE_DATA
        inx
        dey
        bne :-
        cpx #TRAIN_COLUMNS * 6
        lda #BLACK
        bcc :+
        lda #RAIL
:       ldy #32 - TRAIN_COLUMNS
:       sta PICTURE_DATA
        dey
        bne :-
        cpx #TRAIN_COLUMNS * 6
        bcc @row
        rts




.macro carriage row             ; Back, window, window, door, window, window, front
        .byte $80+row*5, $81+row*5, $81+row*5, $82+row*5, $81+row*5, $81+row*5, $84+row*5
.endmacro
.macro engine row
        .repeat 9, i
            .byte $94+row*9+i
        .endrepeat
.endmacro
train:
        .res 14, BLACK
        engine 0
        carriage 0
        carriage 0
        engine 1
        carriage 1
        carriage 1
        engine 2
        carriage 2
        carriage 2
        engine 3
        carriage 3
        carriage 3
        .byte BLACK, BLACK, $C0, $C1, $C0, $C1, $C0, $C1, BLACK
        .repeat 2
            .byte RAIL, WHEEL, RAIL, RAIL, RAIL, WHEEL, RAIL
        .endrepeat
        .byte WHEEL, WHEEL, $C2, $C3, $C2, $C3, $C2, $C3, WHEEL

; Both doors, open or closed. Each is three tiles, one below another.
draw_doors:
        ldx outbox_end
        lda #3
        jsr @door
        lda #10
        jsr @door
        lda #0
        sta outbox,x
        stx outbox_end
        rts
@door:  ora #$40                ; Row 18
        sta outbox+1,x
        lda #$22
        sta outbox,x
        lda #3
        sta outbox+2,x
        lda #$82 + 5
        clc
        adc doors
        ldy #3
:       sta outbox+3,x
        adc #5                  ; Carry stays clear
        inx
        dey
        bne :-
        inx
        inx
        inx
        rts
