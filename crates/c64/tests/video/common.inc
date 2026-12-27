; Shared by the video test programs. Each one draws a still picture, waits for
; it to settle, and reports that it is done by writing to $D7FF.
;
; The programs run without the system ROMs and with interrupts off, so what
; they show depends only on the chips.

.setcpu "6502X"

screen     = $0400
colors     = $D800
control_1  = $D011
line       = $D012
control_2  = $D016
memory     = $D018
border     = $D020
background = $D021
charset    = $3000              ; Copied from ROM so programs can change it
frames     = $02
pointer    = $04
target     = $06

.segment "CODE"
        .word $0801             ; Where the file loads
        .org $0801
        .word next_line, 10     ; 10 SYS 2064
        .byte $9E, " 2064", 0
next_line:
        .word 0
        .res $0810 - *, 0

start:
        sei
        cld
        lda #$7F                ; No timer interrupts
        sta $DC0D
        sta $DD0D
        lda $DC0D
        lda $DD0D
        lda #0
        sta $D01A
        sta $D015
        lda #3                  ; The video chip sees the first 16K
        sta $DD02
        sta $DD00
        lda #$1B                ; Screen on, 25 rows, scroll 3
        sta control_1
        lda #$08                ; 40 columns, no scroll
        sta control_2
        lda #$1C                ; Screen at $0400, characters at $3000
        sta memory
        lda #14
        sta border
        lda #6
        sta background
        lda #$2F
        sta $00

        ; Copy the character shapes from ROM.
        lda #$33
        sta $01
        lda #<$D000
        sta pointer
        sta target
        lda #>$D000
        sta pointer+1
        lda #>charset
        sta target+1
        ldx #8
        ldy #0
copy:   lda (pointer),y
        sta (target),y
        iny
        bne copy
        inc pointer+1
        inc target+1
        dex
        bne copy
        lda #$35                ; No BASIC or KERNAL
        sta $01

        ; Every character in turn, in every color in turn.
        ldx #0
fill:   txa
        sta screen,x
        sta screen+$100,x
        sta screen+$200,x
        sta screen+$300,x
        sta colors,x
        sta colors+$100,x
        sta colors+$200,x
        sta colors+$300,x
        inx
        bne fill
        stx $3FFF               ; Drawn where there are no characters
        stx $39FF
        lda #5
        sta frames
        jmp test

; Wait for the lines below the picture, then line up with the beam to the exact
; cycle. Each time round the loop takes one cycle less than a line, so the read
; of the line number creeps earlier until it just misses the change.
.align 256
sync:   bit control_1
        bmi sync
:       bit control_1
        bpl :-
        ldx #8
:       cpx line
        bne :-
creep:  inx                     ; 2
        ldy #10                 ; 2
:       dey                     ; 49
        bne :-
        nop                     ; 2
        cpx line                ; 4
        beq creep               ; 3, making 62
        ; Now wait for a known line, exactly 63 cycles at a time.
even:   inx                     ; 2
        ldy #11                 ; 2
:       dey                     ; 54
        bne :-
        cpx #30                 ; 2
        bne even                ; 3, making 63
        rts

; One more frame is done. After a few, report and stop.
finish: dec frames
        beq :+
        rts
:       lda #0
        sta $D7FF
:       jmp :-

; Do nothing for an exact number of cycles, from 2 up. Changes no registers
; but the flags.
.macro wait cycles
        .if (cycles) .mod 2
            bit $EA
            .repeat ((cycles) - 3) / 2
                nop
            .endrepeat
        .else
            .repeat (cycles) / 2
                nop
            .endrepeat
        .endif
.endmacro
