; Forces a new row of characters partway along a line, two cycles later each time. That
; slides it and all the rows after it to the side. The first rows are shown whole, with
; empty lines after them. The later ones are cut short.
.include "common.inc"
LATEST = 42                     ; How far apart the earliest and the last are, in cycles
delays = $08

; Say how many lines from now the next row is due.
.macro due_in count
        lda line
        clc
        adc #count
        and #7
        ora #$18
        sta control_1
.endmacro

test:   lda #$CC                ; Shows where there are no characters
        sta $3FFF
        lda #$1A                ; Nothing is due until line 50, and we get there first
        sta control_1
frame:  jsr sync
        lda #$1A
        sta control_1
        lda #LATEST / 2
        sta delays
        ldx #78                 ; Get to line 49
        jsr lines
        due_in 7
        ldx #6
        jsr lines
        jmp rows
.align 256
rows:   lda delays              ; Land further into the NOPs for a shorter wait
        sta slide+1
        clv
slide:  bvc *+2
        .res LATEST / 2, $EA
        due_in 0                ; The chip fetches it now
        due_in 6
        ldx #3
        jsr lines
        lda delays
        cmp #LATEST / 4
        bcc :+
        due_in 7
        ldx #6
        jsr lines
:       dec delays
        bpl rows
        jsr finish
        jmp frame

; Take about as long as a number of lines.
lines:  ldy #11
:       dey
        bne :-
        dex
        bne lines
        rts
