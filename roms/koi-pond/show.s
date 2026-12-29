; Showing it all.
;
; The video chip has eight sprites, and here there are fourteen things to show. A
; sprite has only one place at a time. But the beam draws the picture from the
; top down, so once it is past a sprite, that sprite can be moved below and
; drawn again.
;
; So there are three times in each picture when we tell the chip something:
;
;   below the picture   `show_pond` places the duckling, its ring and six koi
;   line 98             `ripple_reflection` shifts the reflection as it is drawn
;   line 190            `change_koi` moves the six sprites to the other six koi
;
; The main loop does the first. The others can't wait for it, so the chip
; interrupts the processor when the beam gets there.

RIPPLE_LINE = REFLECTION_LINE - 1

prepare_sprites:
        lda #%11111111
        sta VIC_SPRITES_MULTI
        lda #0
        sta VIC_SPRITES_WIDE
        sta VIC_SPRITES_TALL
        lda #WHITE
        sta VIC_SPRITE_SHARED_1
        lda #LIGHT_RED
        sta VIC_SPRITE_SHARED_2
        lda #YELLOW
        sta VIC_SPRITE_COLORS + DUCK_SPRITE
        lda #LIGHT_BLUE
        sta VIC_SPRITE_COLORS + RING_SPRITE
        lda VIC_SPRITES_TOUCHED ; Reading forgets anything from before
        rts

prepare_interrupt:
        lda #<ripple_reflection
        sta IRQ_VECTOR
        lda #>ripple_reflection
        sta IRQ_VECTOR+1
        lda #RIPPLE_LINE
        sta VIC_LINE            ; Writing it chooses the line to interrupt on
        lda #1
        sta VIC_INTERRUPTED     ; Forget any interrupt from before
        sta VIC_INTERRUPTS
        rts

; Give six sprites the places, shapes and colors of six koi, from `first` on. This
; is written out six times instead of looping, as `change_koi` has to be quick.
.macro place_six first
        .repeat KOI_EACH_HALF, i
            lda koi_x + first + i
            sta VIC_SPRITE_X + (KOI_SPRITE + i) * 2
            lda koi_y + first + i
            sta VIC_SPRITE_Y + (KOI_SPRITE + i) * 2
            lda koi_shape + first + i
            sta SHAPE_NUMBERS + KOI_SPRITE + i
            lda koi_colors + first + i
            sta VIC_SPRITE_COLORS + KOI_SPRITE + i
        .endrepeat
.endmacro

koi_colors:
        .byte ORANGE, RED, BLACK, LIGHT_RED, PURPLE, ORANGE
        .byte RED, ORANGE, LIGHT_RED, BLACK, ORANGE, RED

; Everything for the top of the picture. The beam is below it now, so nobody
; sees it happen.
show_pond:
        lda VIC_SPRITES_TOUCHED ; What touched since we last asked
        sta lower_touches
        lda #BLACK
        sta VIC_BACKGROUND

        place_six 0
        lda duck_x
        sta VIC_SPRITE_X + DUCK_SPRITE * 2
        lda duck_y
        sta VIC_SPRITE_Y + DUCK_SPRITE * 2
        lda duck_shape
        sta SHAPE_NUMBERS + DUCK_SPRITE
        lda ring_x
        sta VIC_SPRITE_X + RING_SPRITE * 2
        lda ring_y
        sta VIC_SPRITE_Y + RING_SPRITE * 2
        lda front_high
        sta shown_high
        ora upper_high
        sta VIC_SPRITE_HIGH

        lda #%11111110          ; All behind the picture, but not the duckling
        ora behind              ; unless it is among the reeds
        sta VIC_SPRITES_BEHIND

        ldx #%11111111          ; Show the ring only if there is one
        lda ring_age
        beq :+
        sec
        sbc #1
        lsr
        lsr
        lsr
        clc
        adc #RING_SHAPE
        sta SHAPE_NUMBERS + RING_SPRITE
        bne @show               ; Always
:       ldx #%11111101
@show:  stx VIC_SPRITES
        rts

; Shift the reflection from side to side, two lines at a time.
;
; VIC_CONTROL_2 moves the picture 0 to 7 pixels to the right. To make waves, it
; has to change as each line starts, before the beam reaches the picture. That
; leaves 15 cycles. On every eighth line there are fewer, as the video chip stops
; the processor to read the screen. Those lines all have odd numbers, so change
; it on the even ones.
;
; Nothing calls this. The processor drops what it is doing and comes here, and
; RTI takes it back. So every register has to be left as it was found.
ripple_reflection:
        pha
        txa
        pha
        tya
        pha
        ldx #0
        ldy #REFLECTION_LINE + 1
@step:  lda ripple,x
:       cpy VIC_LINE
        bne :-
        sta VIC_CONTROL_2
        inx
        iny
        iny
        cpx #STEPS
        bne @step
        lda #BLUE               ; The background is black in the sky and blue in the
        sta VIC_BACKGROUND      ; pond. The reflection doesn't show it, so it can
                                ; change anywhere in there

        lda #<change_koi        ; Next time, the other job
        sta IRQ_VECTOR
        lda #>change_koi
        sta IRQ_VECTOR+1
        lda #CHANGE_LINE
        sta VIC_LINE
        lda #1
        sta VIC_INTERRUPTED     ; Dealt with
        pla
        tay
        pla
        tax
        pla
        rti

; The beam has passed the upper koi, so use their sprites for the lower ones. It
; takes about 300 cycles, and there are nine lines to do it in.
;
; The main loop has moved the lower koi since `show_pond` placed the upper ones, so
; they are a turn ahead. That is a pixel or two, which nobody can tell.
change_koi:
        pha
        lda VIC_SPRITES_TOUCHED ; What touched in the upper half
        sta upper_touches
        place_six KOI_EACH_HALF
        lda lower_high
        ora shown_high          ; The duckling may be half drawn, so its bit has to
        sta VIC_SPRITE_HIGH     ; stay as it was

        lda #<ripple_reflection
        sta IRQ_VECTOR
        lda #>ripple_reflection
        sta IRQ_VECTOR+1
        lda #RIPPLE_LINE
        sta VIC_LINE
        lda #1
        sta VIC_INTERRUPTED
        pla
        rti

; Work out the reflection's next waves. They move down the screen, and are wider
; nearer to us.
STRAIGHT    = %00010000 | 3     ; Multicolor, 38 columns, and shifted by 3
CALM_STEPS  = 6

prepare_ripple:
        lda turns
        lsr
        lsr
        eor #$FF                ; Counting down makes them move down
        tay
        ldx #0
@step:  tya
        and #15
        tay
        lda small_wave,y
        cpx #CALM_STEPS
        bcc :+
        lda big_wave,y
:       sta ripple,x
        iny
        iny
        inx
        cpx #STEPS - 1
        bne @step
        lda #STRAIGHT           ; The pond itself keeps still
        sta ripple,x
        rts

small_wave:
        .byte STRAIGHT+0, STRAIGHT+0, STRAIGHT+1, STRAIGHT+1, STRAIGHT+1, STRAIGHT+1, STRAIGHT+1, STRAIGHT+0
        .byte STRAIGHT-0, STRAIGHT-0, STRAIGHT-1, STRAIGHT-1, STRAIGHT-1, STRAIGHT-1, STRAIGHT-1, STRAIGHT-0
big_wave:
        .byte STRAIGHT+0, STRAIGHT+1, STRAIGHT+1, STRAIGHT+2, STRAIGHT+2, STRAIGHT+2, STRAIGHT+1, STRAIGHT+1
        .byte STRAIGHT-0, STRAIGHT-1, STRAIGHT-1, STRAIGHT-2, STRAIGHT-2, STRAIGHT-2, STRAIGHT-1, STRAIGHT-1
