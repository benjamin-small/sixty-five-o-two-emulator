; ----------------------------------------------------------------------
; PRINT CODE.
; ----------------------------------------------------------------------

printn: jsr cmd                 ; DOCMD
        jmp iodone              ; RELEASE CHANNEL.
cmd:    jsr getbyt
        beq saveit
        synchk 44               ; COMMA?
saveit: php
; C64: was cqoout itself, which only says whether it worked.
        jsr open_output         ; CHECK AND OPEN OUTPUT CHANNL.
        stx channl              ; CHANNL TO OUTPUT ON.
        plp                     ; GET STATUS BACK.
        jmp print
strdon: jsr strprt
newchr: jsr chrgot              ; REGET LAST CHARACTER.
print:  beq crdo                ; TERMINATOR SO TYPE CRLF.
printc: beq prtrts              ; HERE AFTER SEEING TAB(X) OR , OR ;
                                ; IN WHICH CASE A TERMINATOR DOES NOT
                                ; MEAN TYPE A CRLF BUT JUST RTS.
        cmp #TABTK              ; TAB FUNCTION?
        beq taber               ; YES.
        cmp #SPCTK              ; SPACE FUNCTION?
        clc
        beq taber
        cmp #44                 ; A COMMA?
        beq comprt              ; YES.
        cmp #59                 ; A SEMICOLON?
        beq notabr              ; YES.
        jsr frmevl              ; EVALUATE THE FORMULA.
        bit valtyp              ; A STRING?
        bmi strdon              ; YES.
        jsr fout
        jsr strlit              ; BUILD DESCRIPTOR.
linchk: jsr strprt              ; PRINT THE NUMBER.
        jsr outspc              ; PRINT A SPACE
        bnea newchr             ; ALWAYS GOES.
fininl: lda #0
        sta buf,x
        ldxyi buf-1
        lda channl              ; NO CRDO IF NOT TERMINAL.
        bne prtrts
crdo:
gocr:   lda #13                 ; X AND Y MUST BE PRESERVED.
        jsr outdo
        lda #10
        jsr outdo
crfin:  eor #255
prtrts: rts

comprt: lda trmpos
NCMPOS = (((LINLEN/CLMWID)-1)*CLMWID) ; CLMWID BEYOND WHICH THERE ARE
morcom: sec
morco1: sbc #CLMWID             ; GET [A] MODULUS CLMWID.
        bcs morco1
        eor #255                ; FILL PRINT POS OUT TO EVEN CLMWID SO
        adc #1
        bne aspac               ; PRINT [A] SPACES.

taber:  php                     ; REMEMBER IF SPC OR TAB FUNCTION.
        jsr gtbytc              ; GET VALUE INTO ACCX.
        cmp #41
        bne snerr4
        plp
        bcc xspac               ; PRINT [X] SPACES.
        txa
        sbc trmpos
        bcc notabr              ; NEGATIVE, DON'T PRINT ANY.
aspac:  tax
xspac:  inx
xspac2: dex                     ; DECREMENT THE COUNT.
        bne xspac1
notabr: jsr chrget              ; REGET LAST CHARACTER.
        jmp printc              ; DON'T CALL CRDO.
xspac1: jsr outspc
        bnea xspac2
;
; PRINT THE STRING POINTED TO BY [Y,A] WHICH ENDS WITH A ZERO.
; IF THE STRING IS BELOW DSCTMP IT WILL BE COPIED INTO STRING SPACE.
;
strout: jsr strlit              ; GET A STRING LITERAL.
;
; PRINT THE STRING WHOSE DESCRIPTOR IS POINTED TO BY FACMO.
;
strprt: jsr frefac              ; RETURN TEMP POINTER.
        tax                     ; PUT COUNT INTO COUNTER.
        ldy #0
        inx                     ; MOVE ONE AHEAD.
strpr2: dex
        beq prtrts              ; ALL DONE.
        lda (index),y           ; PNTR TO ACT STRNG SET BY FREFAC.
        jsr outdo
        iny
        cmp #13
        bne strpr2
        jsr crfin               ; TYPE REST OF CARRIAGE RETURN.
        jmp strpr2              ; AND ON AND ON.
;
; OUTDO OUTPUTS THE CHARACTER IN ACCA, USING CNTWFL
; (SUPPRESS OR NOT), TRMPOS (PRINT HEAD POSITION),
; TIMING, ETCQ. NO REGISTERS ARE CHANGED.
;
outspc: lda channl
        beq crtskp
        lda #' '
        skip2
crtskp: lda #29                 ; COMMODORE'S SKIP CHARACTER.
        skip2
outqst: lda #'?'
outdo:  bit cntwfl              ; SHOULDN'T AFFECT CHANNEL I/O!
        bmi outrts

outloc: jsr outch               ; OUTPUT THE CHARACTER.

outrts: and #255                ; SET Z=0.
getrts: rts
