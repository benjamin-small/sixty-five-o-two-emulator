; The picture is in five parts, one above another, and each moves at its own speed.
;
; The video chip can only look at its two screens from one place at a time. But it
; draws from top to bottom, so if that place changes partway down, the rest of the
; picture moves and what is above stays. The hard part is knowing when.
;
; Nintendo's MMC3, the chip in this cartridge, does that. It listens to the wires
; between the video chip and the shapes, which show a pattern once in every line. It
; counts those, and after as many as it was told, it interrupts the processor.

; To give the chip a bank, say which of its eight windows, then the bank.
BOARD_WINDOW    = $8000
BOARD_BANK      = $8001
BOARD_SCREENS   = $A000         ; 0 puts the two screens side by side
BOARD_LINES     = $C000         ; How many lines to count
BOARD_COUNT     = $C001         ; Any write starts the count again
BOARD_QUIET     = $E000         ; Any write: don't interrupt, and stop doing so
BOARD_INTERRUPT = $E001         ; Any write: interrupt when the count is over

WINDOWS = %10000000             ; Background shapes in four windows of 1 KB each
FIRST_WHEELS = 3                ; The first of eight banks with the wheels

;            sprites   sky hills train wheels   program
first_banks:
        .byte 12, 14,  0,  1,  2,  FIRST_WHEELS, 0, 1

set_up_board:
        ldx #7
:       txa
        ora #WINDOWS
        sta BOARD_WINDOW
        lda first_banks,x
        sta BOARD_BANK
        dex
        bpl :-
        lda #0
        sta BOARD_SCREENS
        sta BOARD_QUIET
        lda #FIRST_WHEELS
        sta wheels
        rts

; A part ends when the count is over, two lines before the next begins. That leaves
; time to get here and change the place to look from. The last line of each part is
; the same all the way across, so nobody sees it move.
;            sky hills trees train
part_lines:
        .byte 63, 31, 31, 47

; Before a picture starts: turn the wheels, look at the sky, and count its lines.
start_parts:
        lda #WINDOWS | 5
        sta BOARD_WINDOW
        lda wheels
        sta BOARD_BANK
        ldx #PARTS - 1
:       lda next_x,x
        sta part_x,x
        lda next_control,x
        sta part_control,x
        dex
        bpl :-
        lda #0
        sta PICTURE_SCROLL
        sta PICTURE_SCROLL
        lda #%10001000
        sta PICTURE_CONTROL
        lda part_lines
        sta BOARD_LINES
        sta BOARD_COUNT
        sta BOARD_QUIET
        sta BOARD_INTERRUPT
        lda #1
        sta part
        rts

; The cartridge interrupts here, in the middle of the picture.
new_part:
        pha
        txa
        pha
        ldx part
        lda part_x,x
        sta PICTURE_SCROLL      ; Across
        sta PICTURE_SCROLL      ; Down is ignored until the next picture
        lda part_control,x
        sta PICTURE_CONTROL
        sta BOARD_QUIET
        cpx #PARTS - 1
        beq @last
        lda part_lines,x
        sta BOARD_LINES
        sta BOARD_COUNT
        sta BOARD_INTERRUPT
        inc part
@last:  pla
        tax
        pla
        rti

; Where to look from in each part of the next picture. The further away something is,
; the slower it goes by: hills at an eighth of the train's speed, and trees at half.
look_from_train:
        lda position+1
        lsr a
        sta temp
        lda position
        ror a                   ; Half
        sta next_x+2
        ldy temp
        sty count
        lsr temp
        ror a
        lsr temp
        ror a                   ; An eighth
        sta next_x+1
        lda temp
        jsr control_for
        sta next_control+1
        lda count
        jsr control_for
        sta next_control+2
        lda position
        sta next_x+4
        lda position+1
        jsr control_for
        sta next_control+4
        lda #%10001000
        sta next_control        ; The sky and the train stay where they are
        sta next_control+3
        lda #0
        sta next_x
        sta next_x+3

        lda position            ; An eighth of a turn for every eight pixels
        lsr a
        lsr a
        lsr a
        and #%00000111
        clc
        adc #FIRST_WHEELS
        sta wheels
        rts

; The two screens are 512 pixels across together. Bit 0 of the high byte says which
; of them to start from.
control_for:
        and #1
        ora #%10001000
        rts
