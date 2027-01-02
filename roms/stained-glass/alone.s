; What the console can do without the chip's help.
;
; It has its own place for colors, right behind the screen. But that has only 64 bytes, so
; each square of four tiles has to share one of the four sets.

SCREEN_COLORS = $23C0

; Take the first tile's glass for each square. A byte has the sets for four squares: two bits
; each, the first square's lowest. `from` is the first tile of those, in the chip's memory.
share_colors:
        lda #>SCREEN_COLORS
        sta PICTURE_ADDRESS
        lda #<SCREEN_COLORS
        sta PICTURE_ADDRESS
        lda #<CHIP_MEMORY
        sta from
        lda #>CHIP_MEMORY
        sta from+1
@byte:  ldx #3                  ; The last one first, as each pushes the others up
@square:
        ldy square_at,x
        lda (from),y
        asl a                   ; The highest two bits are its colors
        rol temp
        asl a
        rol temp
        dex
        bpl @square
        lda temp
        sta PICTURE_DATA
        lda from                ; Four tiles to the right
        clc
        adc #4
        sta from
        and #31
        bne @byte
        lda from                ; The end of a row. The next starts four rows down
        clc
        adc #3*32
        sta from
        bcc :+
        inc from+1
:       lda from
        bne @byte
        lda from+1              ; Every other time that is 0, a page is finished
        cmp #>CHIP_MEMORY + 4
        bne @byte
        rts

; Where the first tile of each square is. Rows are 32 tiles apart.
square_at:
        .byte 0, 2, 64, 66

; A tile's number goes to 255, and the window has 560. With help, each tile says which bank it
; is in. Without, the background has one bank at a time. So the chip's line counter has to
; interrupt at the end of each third of the window, and the program changes the bank there.
; Night Train has a smaller chip that can do as much.

;                third: 0   1    2    text
third_bank:
        .byte           0,  1,   2,   LETTERS
third_ends:
        .byte           79, 159, 223, 0

; Before a picture starts
start_thirds:
        lda #0
        sta third
        lda #0
        ldx help
        bne :+                  ; With help there is nothing to do, so never interrupt
        lda #%10000000
:       sta LINE_STATUS
        jmp show_third

; The cartridge interrupts here when the last line of a third begins. The video chip reads that
; line as it goes, so the bank has to wait until it is drawn. Then there are 21 cycles until
; it begins to read the next one.
next_third:
        pha
        txa
        pha
        bit LINE_STATUS         ; Say that somebody came
        ldx #11
:       dex
        bne :-
        jsr show_third
        pla
        tax
        pla
        rti

show_third:
        ldx third
        lda third_bank,x
        sta GLASS_BANK
        lda third_ends,x
        sta LAST_LINE
        inc third
        rts
