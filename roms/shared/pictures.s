; Getting pictures ready, once, before a game starts. A game says how many it has
; with IMAGE_COUNT, and puts them at `pictures`.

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
