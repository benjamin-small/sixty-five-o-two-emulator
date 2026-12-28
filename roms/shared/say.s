; Show the text at the address in A and Y, in the middle of the message line.
; Its first byte is its length.
say:
        sta from
        sty from+1
        ldx #39
        lda #' '
:       sta MESSAGE_ROW,x
        dex
        bpl :-
        ldy #0
        lda (from),y
        beq @done
        sta last
        lda #40                 ; Half of what is left over goes in front
        sec
        sbc last
        lsr
        tax
@next:  iny
        lda (from),y
        sta MESSAGE_ROW,x
        inx
        cpy last
        bne @next
@done:  rts

.macro text string
        .byte .strlen(string), string
.endmacro
