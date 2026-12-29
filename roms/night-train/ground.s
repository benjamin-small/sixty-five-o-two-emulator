; The ground goes by much further than the video chip has room for. Its two screens
; are 64 columns across, and the line is more than 1,600. So the game draws each
; column just before it comes into view, over one that has gone out of view.

; Pictures from `ground-tiles.s`
TRACK     = $C6
GRASS_TOP = $C8
GRASS     = $C9
GRASS_2   = $CA
FLOWERS   = $CB
BUSH      = $CC
POST      = $CE
EDGE      = $CF
STONE     = $D0
WALL      = $D1
LAMP      = $D2

GROUND_ROWS = 8
PLATFORM    = 27                ; How long it is, in columns
NAME_FROM   = 10                ; Where its name begins

; Draw the next column if it is about to be needed.
draw_ground:
        jsr find_needed
        bcs :+
        rts
:       jsr choose_column
        ldx outbox_end          ; Its address, how many, and the tiles
        lda column
        and #32
        lsr a
        lsr a
        lsr a                   ; $22 or $26: the first screen or the second
        ora #$22
        sta outbox,x
        lda column
        and #31
        ora #$C0
        sta outbox+1,x
        lda #GROUND_ROWS
        sta outbox+2,x
        ldy #0
:       lda tiles,y
        sta outbox+3,x
        inx
        iny
        cpy #GROUND_ROWS
        bne :-
        inx
        inx
        inx
        lda #0
        sta outbox,x
        stx outbox_end
        ; Fall into next_column.

next_column:
        inc column
        bne :+
        inc column+1
:       rts

; Is the next column less than 36 from the left edge? Carry is set if so.
find_needed:
        lda position+1
        sta temp
        lda position
        lsr temp
        ror a
        lsr temp
        ror a
        lsr temp
        ror a
        clc
        adc #36
        sta from
        lda temp
        adc #0
        cmp column+1
        bne @done
        lda from
        cmp column
@done:  rts

; Decide what is in this column, from top to bottom.
choose_column:
        ldx column_stop
        cpx #STOPS
        bcs @wild
        lda stop_at,x           ; Count from the station's first column
        ldy #0
        sty along+1
        .repeat 6               ; 512 pixels are 64 columns
            asl a
            rol along+1
        .endrepeat
        sta along
        lda column
        sec
        sbc along
        tay
        lda column+1
        sbc along+1
        sta along+1
        sty along
        tya
        sec                     ; The first station is 32 columns along
        sbc #FIRST_STOP / 8
        sta along
        lda along+1
        sbc #0
        sta along+1
        bmi @before
        lda along
        cmp #PLATFORM
        bcc @platform
        inc column_stop         ; Past this one
        bne @wild
@platform:
        jmp choose_platform
@before:
        cmp #$FF
        bne @wild
        lda along               ; Signs that count down to it: 3, 2, 1
        ldx #3
:       cmp sign_at-1,x
        beq @sign
        dex
        bne :-
@wild:  jmp choose_wild
@sign:  txa
        pha
        jsr choose_wild
        pla
        clc
        adc #'0'
        sta tiles+3
        lda #POST
        sta tiles+4
        lda #GRASS
        sta tiles+5
        rts
sign_at:
        .byte <-5, <-37, <-69

; Out in the country. What grows in a column depends only on its number.
choose_wild:
        lda column
        and #1
        ora #TRACK
        sta tiles
        lda #GRASS_TOP
        sta tiles+1
        ldx #5
        lda #GRASS
:       sta tiles+2,x
        dex
        bpl :-
        lda column
        lsr a
        lsr a
        lsr a
        eor column
        and #%00011111
        tax
        lda column              ; Bushes take two columns
        and #%00001111
        cmp #6
        beq @bush
        cmp #7
        beq @bush
        ldy grows_row,x
        beq @done
        lda grows,x
        sta tiles,y
@done:  rts
@bush:  and #1
        ora #BUSH
        sta temp
        lda column
        and #%00010000
        beq :+
        lda #2
:       lsr a
        clc
        adc #3
        tay
        lda temp
        sta tiles,y
        rts
grows:
        .byte GRASS_2, 0, FLOWERS, 0, 0, GRASS_2, 0, 0, FLOWERS, 0, GRASS_2, 0, 0, 0, GRASS_2, 0
        .byte 0, FLOWERS, 0, GRASS_2, 0, 0, GRASS_2, 0, 0, 0, FLOWERS, 0, GRASS_2, 0, 0, GRASS_2
grows_row:
        .byte 3, 0, 5, 0, 0, 6, 0, 0, 4, 0, 5, 0, 0, 0, 2, 0
        .byte 0, 6, 0, 4, 0, 0, 6, 0, 0, 0, 3, 0, 2, 0, 0, 5

; A platform hides the track behind it.
choose_platform:
        lda #EDGE
        sta tiles
        lda #STONE
        sta tiles+1
        sta tiles+2
        sta tiles+3
        sta tiles+4
        lda #WALL
        sta tiles+5
        lda #GRASS_TOP
        sta tiles+6
        lda #GRASS
        sta tiles+7
        lda along
        cmp #2
        beq @lamp
        cmp #PLATFORM - 3
        beq @lamp
        sec                     ; The station's name, on a sign on the wall
        sbc #NAME_FROM
        bcc @done
        cmp #8
        bcs @done
        sta temp
        lda column_stop
        asl a
        asl a
        asl a
        ora temp
        tax
        lda stop_names,x
        beq @done               ; A space
        sta tiles+5
@done:  rts
@lamp:  ldx #2
:       txa
        clc
        adc #LAMP
        sta tiles+2,x
        dex
        bpl :-
        rts

.segment "BSS"
tiles:          .res GROUND_ROWS        ; The column being made
outbox_end:     .res 1                  ; Where the next thing in the outbox goes
.segment "CODE"

; Send what is in the outbox: an address, how many tiles and the tiles, each below the
; last, over and over until there is a 0.
send_outbox:
        lda #%10001100          ; Go down after each, and not across
        sta PICTURE_CONTROL
        ldx #0
@next:  lda outbox,x
        beq @done
        sta PICTURE_ADDRESS
        lda outbox+1,x
        sta PICTURE_ADDRESS
        ldy outbox+2,x
@tile:  lda outbox+3,x
        sta PICTURE_DATA
        inx
        dey
        bne @tile
        inx
        inx
        inx
        bne @next
@done:  lda #0
        sta outbox
        sta outbox_end
        lda #%10001000
        sta PICTURE_CONTROL
        rts
