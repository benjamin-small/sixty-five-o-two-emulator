; ----------------------------------------------------------------------
; FLOATING POINT MOVEMENT ROUTINES.
; ----------------------------------------------------------------------

; MOVE RESULT TO FAC.
movfr:  lda resho
        sta facho
        lda resmoh
        sta facmoh
        lda resmo
        sta facmo
        lda reslo               ; MOVE LO AND SGN.
        sta faclo
        jmp normal              ; ALL DONE.

; MOVE MEMORY INTO FAC (UNPACKED).
movfm:  stwd index1
        ldy #3+ADDPRC
        lda (index1),y
        sta faclo
        dey
        lda (index1),y
        sta facmo
        dey
        lda (index1),y
        sta facmoh
        dey
        lda (index1),y
        sta facsgn
        ora #$80
        sta facho
        dey
        lda (index1),y
        sta facexp              ; LEAVE SWITCHES SET ON EXP.
        sty facov
        rts

; MOVE NUMBER FROM FAC TO MEMORY.
mov2f:  ldx #tempf2
        skip2
mov1f:  ldx #tempf1
movml:  ldy #0
        beq movmf               ; ALWAYS BRANCHES.
movvf:  ldxy forpnt
movmf:  jsr round
        stxy index1
        ldy #3+ADDPRC
        lda faclo
        sta (index),y
        dey
        lda facmo
        sta (index),y
        dey
        lda facmoh
        sta (index),y
        dey
        lda facsgn              ; INCLUDE SIGN IN HO.
        ora #$7F
        and facho
        sta (index),y
        dey
        lda facexp
        sta (index),y
        sty facov               ; ZERO IT SINCE ROUNDED.
        rts                     ; [Y]=0.

; MOVE ARG INTO FAC.
movfa:  lda argsgn
movfa1: sta facsgn
        ldx #4+ADDPRC
movfal: lda argexp-1,x
        sta facexp-1,x
        dex
        bne movfal
        stx facov
        rts

; MOVE FAC INTO ARG.
movaf:  jsr round
movef:  ldx #5+ADDPRC
movafl: lda facexp-1,x
        sta argexp-1,x
        dex
        bne movafl
        stx facov               ; ZERO IT SINCE ROUNDED.
movrts: rts

round:  lda facexp              ; ZERO?
        beq movrts              ; YES. DONE ROUNDING.
        asl facov               ; ROUND?
        bcc movrts              ; NO. MSB OFF.
incrnd: jsr incfac              ; YES, ADD ONE TO LSB(FAC).
        bne movrts              ; NO CARRY MEANS DONE.
        jmp rndshf              ; SQUEEZ MSB IN AND RTS.
                                ; NOTE [C]=1 SINCE INCFAC DOESNT TOUCH C.

; ----------------------------------------------------------------------
; SIGN, SGN, FLOAT, NEG, ABS.
; ----------------------------------------------------------------------

; PUT SIGN OF FAC IN ACCA.
sign:   lda facexp
        beq signrt              ; IF NUMBER IS ZERO, SO IS RESULT.
fcsign: lda facsgn
fcomps: rol a
        lda #$FF                ; ASSUME NEGATIVE.
        bcs signrt
        lda #1                  ; GET +1.
signrt: rts

; SGN FUNCTION.
sgn:    jsr sign

; FLOAT THE SIGNED INTEGER IN ACCA.
float:  sta facho               ; PUT [ACCA] IN HIGH ORDER.
        lda #0
        sta facho+1
        ldx #$88                ; GET THE EXPONENT.

; FLOAT THE SIGNED NUMBER IN FAC.
floats: lda facho
        eor #$FF
        rol a                   ; GET COMP OF SIGN IN CARRY.
floatc: lda #0                  ; ZERO [ACCA] BUT NOT CARRY.
        sta faclo
        sta facmo
floatb: stx facexp
        sta facov
        sta facsgn
        jmp fadflt

; ABSOLUTE VALUE OF FAC.
abs:    lsr facsgn
        rts

; ----------------------------------------------------------------------
; COMPARE TWO NUMBERS.
; ----------------------------------------------------------------------

; A=1 IF ARG .LT. FAC.
; A=0 IF ARG=FAC.
; A=-1 IF ARG .GT. FAC.
fcomp:  sta index2
fcompn: sty index2+1
        ldy #0
        lda (index2),y          ; HAS ARGEXP.
        iny                     ; BUMP PNTR UP.
        tax                     ; SAVE A IN X AND RESET CODES.
        beq sign
        lda (index2),y
        eor facsgn              ; SIGNS THE SAME.
        bmi fcsign              ; SIGNS DIFFER SO RESULT IS
                                ; SIGN OF FAC AGAIN.
foutcp: cpx facexp
        bne fcompc
        lda (index2),y
        ora #$80
        cmp facho
        bne fcompc
        iny
        lda (index2),y
        cmp facmoh
        bne fcompc
        iny
        lda (index2),y
        cmp facmo
        bne fcompc
        iny
        lda #$7F
        cmp facov
        lda (index2),y
        sbc faclo               ; GET ZERO IF EQUAL.
        beq qintrt
fcompc: lda facsgn
        bcc fcompd
        eor #$FF
fcompd: jmp fcomps              ; A PART OF SIGN SETS ACCA UP.

; ----------------------------------------------------------------------
; GREATEST INTEGER FUNCTION.
; ----------------------------------------------------------------------

; QUICK GREATEST INTEGER FUNCTION.
; LEAVES INT(FAC) IN FACHO&MO&LO SIGNED.
; ASSUMES FAC .LT. 2^23 = 8388608
qint:   lda facexp
        beq clrfac              ; IF ZERO, GOT IT.
        sec
        sbc #8*ADDPRC+$98       ; GET NUMBER OF PLACES TO SHIFT.
        bit facsgn
        bpl qishft
        tax
        lda #$FF
        sta bits                ; PUT 377 IN WHEN SHFTR SHIFTS BYTES.
        jsr negfch              ; TRULY NEGATE QUANTITY IN FAC.
        txa
qishft: ldx #fac
        cmp #256-7
        bpl qint1               ; IF NUMBER OF PLACES .GE. 7
                                ; SHIFT 1 PLACE AT A TIME.
        jsr shiftr              ; START SHIFTING BYTES, THEN BITS.
        sty bits                ; ZERO BITS SINCE ADDER WANTS ZERO.
qintrt: rts
qint1:  tay                     ; PUT COUNT IN COUNTER.
        lda facsgn
        and #$80                ; GET SIGN BIT.
        lsr facho               ; SAVE FIRST SHIFTED BYTE.
        ora facho
        sta facho
        jsr rolshf              ; SHIFT THE REST.
        sty bits                ; ZERO [BITS].
        rts

; GREATEST INTEGER FUNCTION.
int:    lda facexp
        cmp #8*ADDPRC+$98
        bcs intrts              ; FORGET IT.
        jsr qint
        sty facov               ; CLR OVERFLOW BYTE.
        lda facsgn
        sty facsgn              ; MAKE FAC LOOK POSITIVE.
        eor #$80                ; GET COMPLEMENT OF SIGN IN CARRY.
        rol a
        lda #8*ADDPRC+$98
        sta facexp
        lda faclo
        sta integr
        jmp fadflt
clrfac: sta facho               ; MAKE IT REALLY ZERO.
        sta facmoh
        sta facmo
        sta faclo
        tay
intrts: rts

; ----------------------------------------------------------------------
; FLOATING POINT INPUT ROUTINE.
; ----------------------------------------------------------------------

; NUMBER INPUT IS LEFT IN FAC.
; AT ENTRY [TXTPTR] POINTS TO THE FIRST CHARACTER IN A TEXT BUFFER.
; THE FIRST CHARACTER IS ALSO IN ACCA. FIN PACKS THE DIGITS
; INTO THE FAC AS AN INTEGER AND KEEPS TRACK OF WHERE THE
; DECIMAL POINT IS. [DPTFLG] TELL WHETHER A DP HAS BEEN
; SEEN. [DECCNT] IS THE NUMBER OF DIGITS AFTER THE DP.
; AT THE END [DECCNT] AND THE EXPONENT ARE USED TO
; DETERMINE HOW MANY TIMES TO MULTIPLY OR DIVIDE BY TEN
; TO GET THE CORRECT NUMBER.
fin:    ldy #0                  ; ZERO FACSGN&SGNFLG.
        ldx #9+ADDPRC           ; ZERO EXP AND HO (AND MOH).
finzlp: sty deccnt,x            ; ZERO MO AND LO.
        dex                     ; ZERO TENEXP AND EXPSGN
        bpl finzlp              ; ZERO DECCNT, DPTFLG.
        bcc findgq              ; FLAGS STILL SET FROM CHRGET.
        cmp #'-'                ; A NEGATIVE SIGN?
        bne qplus               ; NO, TRY PLUS SIGN.
        stx sgnflg              ; IT'S NEGATIVE. (X=377).
        beq finc                ; ALWAYS BRANCHES.
qplus:  cmp #'+'                ; PLUS SIGN?
        bne fin1                ; YES, SKIP IT.
finc:   jsr chrget
findgq: bcc findig
fin1:   cmp #'.'                ; THE DP?
        beq findp               ; NO KIDDING.
        cmp #'E'                ; EXPONENT FOLLOWS.
        bne fine                ; NO.
                                ; HERE TO CHECK FOR SIGN OF EXP.
        jsr chrget              ; YES. GET ANOTHER.
        bcc fnedg1              ; IT IS A DIGIT. (EASIER THAN
                                ; BACKING UP POINTER.)
        cmp #MINUTK             ; MINUS?
        beq finec1              ; NEGATE.
        cmp #'-'                ; MINUS SIGN?
        beq finec1
        cmp #PLUSTK             ; PLUS?
        beq finec
        cmp #'+'                ; PLUS SIGN?
        beq finec
        bne finec2
finec1: ror expsgn              ; TURN IT ON.
finec:  jsr chrget              ; GET ANOTHER.
fnedg1: bcc finedg              ; IT IS A DIGIT.
finec2: bit expsgn
        bpl fine
        lda #0
        sec
        sbc tenexp
        jmp fine1
findp:  ror dptflg
        bit dptflg
        bvc finc
fine:   lda tenexp
fine1:  sec
        sbc deccnt              ; GET NUMBER OF PLACES TO SHIFT.
        sta tenexp
        beq finqng              ; NEGATE?
        bpl finmul              ; POSITIVE SO MULTIPLY.
findiv: jsr div10
        inc tenexp              ; DONE?
        bne findiv              ; NO.
        beq finqng              ; YES.
finmul: jsr mul10
        dec tenexp              ; DONE?
        bne finmul              ; NO
finqng: lda sgnflg
        bmi negxqs              ; IF POSITIVE, RETURN.
        rts
negxqs: jmp negop               ; OTHERWISE, NEGATE AND RETURN.

findig: pha
        bit dptflg
        bpl findg1
        inc deccnt
findg1: jsr mul10
        pla                     ; GET IT BACK.
        sec
        sbc #'0'
        jsr finlog              ; ADD IT IN.
        jmp finc

finlog: pha
        jsr movaf               ; SAVE FAC FOR LATER.
        pla
        jsr float               ; FLOAT THE VALUE IN ACCA.
        lda argsgn
        eor facsgn
        sta arisgn              ; RESULTANT SIGN.
        ldx facexp              ; SET SIGNS ON THING TO ADD.
        jmp faddt               ; ADD TOGETHER AND RETURN.

; HERE PACK IN THE NEXT DIGIT OF THE EXPONENT.
; MULTIPLY THE OLD EXP BY 10 AND ADD IN THE NEXT
; DIGIT. NOTE: EXP OVERFLOW IS NOT CHECKED FOR.
finedg: lda tenexp              ; GET EXP SO FAR.
        cmp #$0A                ; WILL RESULT BE .GE. 100?
        bcc mlex10
        lda #$64                ; GET 100.
        bit expsgn
        bmi mlexmi              ; IF NEG EXP, NO CHK FOR OVERR.
        jmp overr
mlex10: asl a                   ; MULT BY 2 TWICE
        asl a
        clc                     ; POSSIBLE SHIFT OUT OF HIGH.
        adc tenexp              ; LIKE MULTIPLYING BY FIVE.
        asl a                   ; AND NOW BY TEN.
        clc
        ldy #0
        adc (txtptr),y
        sec
        sbc #'0'
mlexmi: sta tenexp              ; SAVE RESULT.
        jmp finec

; ----------------------------------------------------------------------
; FLOATING POINT OUTPUT ROUTINE.
; ----------------------------------------------------------------------

nz0999: .byte $9B, $3E, $BC, $1F, $FD ; 99999999.9499
nz9999: .byte $9E, $6E, $6B, $27, $FD ; 999999999.499
nzmil:  .byte $9E, $6E, $6B, $28, $00 ; 10^9
                                ; ENTRY TO LINPRT.
inprt:  ldwdi intxt
        jsr strou2
        lda curlin+1
        ldx curlin
linprt: stwx facho
        ldx #$90                ; EXPONENT OF 16.
        sec                     ; NUMBER IS POSITIVE.
        jsr floatc
        jsr fout
strou2: jmp strout              ; PRINT AND RETURN.

fout:   ldy #1
foutc:  lda #' '                ; PRINT SPACE IF POSITIVE.
        bit facsgn
        bpl fout1
        lda #'-'
fout1:  sta fbuffr-1,y          ; STORE THE CHARACTER.
        sta facsgn              ; MAKE FAC POS FOR QINT.
        sty fbufpt              ; SAVE FOR LATER.
        iny
        lda #'0'                ; GET ZERO TO TYPE IF FAC=0.
        ldx facexp
        jeq fout19
        lda #0
        cpx #$80                ; IS NUMBER .LT. 1.0 ?
        beq fout37              ; NO.
        bcs fout7
fout37: ldwdi nzmil             ; MULTIPLY BY 10^6.
        jsr fmult
        lda #256-3*ADDPRC-6
fout7:  sta deccnt              ; SAVE COUNT OR ZERO IT.
fout4:  ldwdi nz9999
        jsr fcomp               ; IS NUMBER .GT. 999999.499 ?
                                ; OR 999999999.499?
        beq bigges
        bpl fout9               ; YES. MAKE IT SMALLER.
fout3:  ldwdi nz0999
        jsr fcomp               ; IS NUMBER .GT. 99999.9499 ?
                                ; OR 99999999.9499?
        beq fout38
        bpl fout5               ; YES. DONE MULTIPLYING.
fout38: jsr mul10               ; MAKE IT BIGGER.
        dec deccnt
        bne fout3               ; SEE IF THAT DOES IT.
                                ; THIS ALWAYS GOES.
fout9:  jsr div10               ; MAKE IT SMALLER.
        inc deccnt
        bne fout4               ; SEE IF THAT DOES IT.
                                ; THIS ALWAYS GOES.

fout5:  jsr faddh               ; ADD A HALF TO ROUND UP.
bigges: jsr qint
        ldx #1                  ; DECIMAL POINT COUNT.
        lda deccnt
        clc
        adc #3*ADDPRC+7         ; SHOULD NUMBER BE PRINTED IN E NOTATION?
                                ; IE, IS NUMBER .LT. .01 ?
        bmi foutpi              ; YES.
        cmp #3*ADDPRC+8         ; IS IT .GT. 999999 (999999999)?
        bcs fout6               ; YES. USE E NOTATION.
        adc #$FF                ; NUMBER OF PLACES BEFORE DECIMAL POINT.
        tax                     ; PUT INTO ACCX.
        lda #2                  ; NO E NOTATION.
foutpi: sec
fout6:  sbc #2                  ; EFFECTIVELY ADD 5 TO ORIG EXP.
        sta tenexp              ; THAT IS THE EXPONENT TO PRINT.
        stx deccnt              ; NUMBER OF DECIMAL PLACES.
        txa
        beq fout39
        bpl fout8               ; SOME PLACES BEFORE DEC PNT.
fout39: ldy fbufpt              ; GET POINTER TO OUTPUT.
        lda #'.'                ; PUT IN "."
        iny
        sta fbuffr-1,y
        txa
        beq fout16
        lda #'0'                ; GET THE ENSUING ZERO.
        iny
        sta fbuffr-1,y
fout16: sty fbufpt              ; SAVE FOR LATER.
fout8:  ldy #0
foutim: ldx #$80                ; FIRST PASS THRU, ACCX HAS MSB SET.
fout2:  lda faclo
        clc
        adc foutbl+2+ADDPRC,y
        sta faclo
        lda facmo
        adc foutbl+1+ADDPRC,y
        sta facmo
        lda facmoh
        adc foutbl+1,y
        sta facmoh
        lda facho
        adc foutbl,y
        sta facho
        inx                     ; IT WAS DONE YET ANOTHER TIME.
        bcs fout41
        bpl fout2
        bmi fout40
fout41: bmi fout2
fout40: txa
        bcc foutyp              ; CAN USE ACCA AS IS.
        eor #$FF                ; FIND 11.-[A].
        adc #$0A                ; C IS STILL ON TO COMPLETE NEGATION.
                                ; AND WILL ALWAYS BE ON AFTER.
foutyp: adc #'0'-1              ; GET A CHARACTER TO PRINT.
        .repeat 3+ADDPRC        ; BUMP POINTER UP.
          iny
        .endrepeat
        sty fdecpt
        ldy fbufpt
        iny                     ; POINT TO PLACE TO STORE OUTPUT.
        tax
        and #$7F                ; GET RID OF MSB.
        sta fbuffr-1,y
        dec deccnt
        bne stxbuf              ; NOT TIME FOR DP YET.
        lda #'.'
        iny
        sta fbuffr-1,y          ; STORE DP.
stxbuf: sty fbufpt              ; STORE PNTR FOR LATER.
        ldy fdecpt
foutcm: txa                     ; COMPLEMENT ACCX
        eor #$FF                ; COMPLEMENT ACCA.
        and #$80                ; SAVE ONLY MSB.
        tax
        cpy #fdcend-foutbl
        beq fouldy
        cpy #timend-foutbl
        bne fout2               ; CONTINUE WITH OUTPUT.
fouldy: ldy fbufpt              ; GET BACK OUTPUT PNTR.
fout11: lda fbuffr-1,y          ; REMOVE TRAILING ZEROES.
        dey
        cmp #'0'
        beq fout11
        cmp #'.'
        beq fout12              ; RUN INTO DP. STOP.
        iny                     ; SOMETHING ELSE. SAVE IT.
fout12: lda #'+'
        ldx tenexp
        beq fout17              ; NO EXPONENT TO OUTPUT.
        bpl fout14
        lda #0
        sec
        sbc tenexp
        tax
        lda #'-'                ; EXPONENT IS NEGATIVE.
fout14: sta fbuffr-1+2,y        ; STORE SIGN OF EXP
        lda #'E'
        sta fbuffr-1+1,y        ; STORE THE "E" CHARACTER.
        txa
        ldx #'0'-1
        sec
fout15: inx                     ; MOVE CLOSER TO OUTPUT VALUE.
        sbc #$0A                ; SUBTRACT 10.
        bcs fout15              ; NOT NEGATIVE YET.
        adc #'0'+$0A            ; GET SECOND OUTPUT CHARACTER.
        sta fbuffr-1+4,y        ; STORE HIGH DIGIT.
        txa
        sta fbuffr-1+3,y        ; STORE LOW DIGIT.
        lda #0                  ; PUT IN TERMINATOR.
        sta fbuffr-1+5,y
        beqa fout20             ; RETURN. (ALWAYS BRANCHES).
fout19: sta fbuffr-1,y          ; STORE THE CHARACTER.
fout17: lda #0                  ; A TERMINATOR.
        sta fbuffr-1+1,y
fout20: ldwdi fbuffr
fpwrrt: rts                     ; ALL DONE.
fhalf:  .byte $80, $00          ; 1/2
zero:   .byte $00, $00, $00

; POWER OF TEN TABLE

foutbl: .byte $FA, $0A, $1F, $00 ; -100,000,000
        .byte $00, $98, $96, $80 ; 10,000,000
        .byte $FF, $F0, $BD, $C0 ; -1,000,000
        .byte $00, $01, $86, $A0 ; 100,000
        .byte $FF, $FF, $D8, $F0 ; -10,000
        .byte $00, $00, $03, $E8 ; 1000
        .byte $FF, $FF, $FF, $9C ; -100
        .byte $00, $00, $00, $0A ; 10
        .byte $FF, $FF, $FF, $FF ; -1
fdcend: .byte $FF, $DF, $0A, $80 ; -2160000 FOR TIME CONVERTER.
        .byte $00, $03, $4B, $C0 ; 216000
        .byte $FF, $FF, $73, $60 ; -36000
        .byte $00, $00, $0E, $10 ; 3600
        .byte $FF, $FF, $FD, $A8 ; -600
        .byte $00, $00, $00, $3C ; 60
timend:
