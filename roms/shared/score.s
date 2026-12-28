; Write the score's six digits at `to`.
write_score:
        ldy #0
        ldx #0
@byte:  lda score,x
        lsr                     ; The left digit is the top four bits
        lsr
        lsr
        lsr
        ora #'0'
        sta (to),y
        iny
        lda score,x
        and #$0F
        ora #'0'
        sta (to),y
        iny
        inx
        cpx #3
        bne @byte
        rts
