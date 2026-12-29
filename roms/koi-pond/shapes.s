; Making all the sprites' shapes, once, at the start.
;
; The video chip can't turn a sprite around, so each way of facing needs a shape
; of its own. The pictures face right, down, and in between. Turning those over,
; left to right, top to bottom or both, makes the rest.

FLIP_ACROSS = %10000000
FLIP_DOWN   = %01000000

make_shapes:
        lda #<SHAPES
        sta to
        lda #>SHAPES
        sta to+1

        lda #<koi_pictures
        ldy #>koi_pictures
        ldx #KOI_FRAMES
        jsr make_eight_ways
        lda #<duckling_pictures
        ldy #>duckling_pictures
        ldx #DUCK_FRAMES
        jsr make_eight_ways

        lda #<ring_pictures     ; A ring looks the same from everywhere
        ldy #>ring_pictures
        ldx #RING_SIZES
        stx count
        ldx #0
        stx bits
        jmp make_frames

; Make shapes for all eight ways of facing from the pictures at the address in A
; and Y. X says how many there are for each way.
make_eight_ways:
        sta pictures_at
        sty pictures_at+1
        stx frames
        lda #RIGHT
        sta heading
@heading:
        ldx heading
        lda flips,x
        sta bits
        lda frames
        sta count
        ldy facing,x            ; Which third of the pictures to use
        lda pictures_at
        sta from
        lda pictures_at+1
        sta from+1
@skip:  dey
        bmi @found
        ldx frames
:       jsr next_picture
        dex
        bne :-
        beq @skip               ; Always
@found: lda from
        ldy from+1
        jsr make_frames
        inc heading
        lda heading
        cmp #8
        bne @heading
        rts

                                ; Right, then round as a clock goes
facing: .byte 0, 1, 2, 1, 0, 1, 2, 1
flips:  .byte 0, 0, 0, FLIP_ACROSS, FLIP_ACROSS
        .byte FLIP_ACROSS|FLIP_DOWN, FLIP_DOWN, FLIP_DOWN

; Make `count` shapes, one after another, from the pictures at A and Y, turned
; over as `bits` says.
make_frames:
        sta from
        sty from+1
:       jsr make_shape
        jsr next_picture
        lda to                  ; Shapes are 64 bytes apart, and one is spare
        clc
        adc #64
        sta to
        bcc :+
        inc to+1
:       dec count
        bne :--
        rts

next_picture:
        lda from
        clc
        adc #PICTURE_SIZE
        sta from
        bcc :+
        inc from+1
:       rts

make_shape:
        ldx #0                  ; Where in the picture we are
        lda #0
        bit bits
        bvc :+
        lda #PICTURE_SIZE - 3   ; Upside down, so start at the bottom row
:       sta row                 ; Where in the shape
@row:   ldy row
        bit bits
        bpl :+
        iny                     ; Back to front, so start at the right
        iny
:       jsr @byte
        jsr @byte
        jsr @byte
        lda row
        bit bits
        bvs @up
        clc
        adc #3
        bne @next               ; Always
@up:    sec
        sbc #3
@next:  sta row
        cpx #PICTURE_SIZE
        bne @row
        rts

; Copy a byte, from X in the picture to Y in the shape.
@byte:  sty temp
        txa
        tay
        lda (from),y
        ldy temp
        inx
        bit bits
        bmi @swap
        sta (to),y
        iny
        rts
@swap:  stx index               ; Swap its four pixels around, two bits each
        ldx #4
:       lsr
        ror low_bit
        lsr
        ror high_bit
        asl high_bit            ; Put the pair back in its own order
        rol pair
        asl low_bit
        rol pair
        dex
        bne :-
        ldx index
        lda pair
        sta (to),y
        dey
        rts
