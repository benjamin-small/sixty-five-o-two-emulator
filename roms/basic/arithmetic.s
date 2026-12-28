; ----------------------------------------------------------------------
; FLOATING POINT MATH PACKAGE CONFIGURATION.
; ----------------------------------------------------------------------

; THROUGHOUT THE MATH PACKAGE.
; THE FLOATING POINT FORMAT IS AS FOLLOWS:
;
; THE SIGN IS THE FIRST BIT OF THE MANTISSA.
; THE MANTISSA IS 24 BITS LONG.
; THE BINARY POINT IS TO THE LEFT OF THE MSB.
; NUMBER = MANTISSA * 2 ^ EXPONENT.
; THE MANTISSA IS POSITIVE WITH A ONE ASSUMED TO BE WHERE THE SIGN BIT IS.
; THE SIGN OF THE EXPONENT IS THE FIRST BIT OF THE EXPONENT.
; THE EXPONENT IS STORED IN EXCESS 200, I.E. WITH A BIAS OF +200.
; SO, THE EXPONENT IS A SIGNED 8-BIT NUMBER WITH 200 ADDED TO IT.
; AN EXPONENT OF ZERO MEANS THE NUMBER IS ZERO.
; THE OTHER BYTES MAY NOT BE ASSUMED TO BE ZERO.
; TO KEEP THE SAME NUMBER IN THE FAC WHILE SHIFTING,
;         TO SHIFT RIGHT, EXP:=EXP+1
;         TO SHIFT LEFT,  EXP:=EXP-1
;
; IN MEMORY THE NUMBER LOOKS LIKE THIS:
;         [THE EXPONENT AS A SIGNED NUMBER +200]
;         [THE SIGN BIT IN 7, BITS 2-8 OF MANTISSA ARE IN BITS 6-0].
;                 (REMEMBER BIT 1 OF MANTISSA IS ALWAYS A ONE.)
;         [BITS 9-16 OF THE MANTISSA]
;         [BITS 17-24] OF THE MANTISSA]
;
; ARITHMETIC ROUTINE CALLING CONVENTIONS:
;
; FOR ONE ARGUMENT FUNCTIONS:
;         THE ARGUMENT IS IN THE FAC.
;         THE RESULT IS LEFT IN THE FAC.
; FOR TWO ARGUMENT OPERATIONS:
;         THE FIRST ARGUMENT IS IN ARG (ARGEXP,HO,MO,LO AND ARGSGN).
;         THE SECOND ARGUMENT IS IN THE FAC.
;         THE RESULT IS LEFT IN THE FAC.
;
; THE "T" ENTRY POINTS TO THE TWO-ARGUMENT OPERATIONS HAVE BOTH ARGUMENTS
; SETUP IN THE RESPECTIVE REGISTERS. BEFORE CALLING ARG MAY HAVE BEEN
; POPPED OFF THE STACK AND INTO ARG, FOR EXAMPLE.
; THE OTHER ENTRY POINT ASSUMES [Y,A] POINTS TO THE ARGUMENT
; SOMEWHERE IN MEMORY. IT IS UNPACKED INTO ARG BY "CONUPK".
;
; ON THE STACK, THE SGN IS PUSHED ON FIRST, THE LO,MO,HO AND FINALLY EXP.
; NOTE ALL THINGS ARE KEPT UNPACKED IN ARG, FAC AND ON THE STACK.
;
; IT IS ONLY WHEN SOMETHING IS STORED AWAY THAT IT IS PACKED TO FOUR
; BYTES. THE UNPACKED FORMAT HAS A SGN BYTE REFLECTING THE SIGN OF THE
; NUMBER (POSITIVE=0, NEGATIVE=-1) A HO,MO AND LO WITH THE HIGH BIT
; OF THE HO TURNED ON. THE EXP IS THE SAME AS STORED FORMAT.
; THIS IS DONE FOR SPEED OF OPERATION.

; ----------------------------------------------------------------------
; FLOATING POINT ADDITION AND SUBTRACTION.
; ----------------------------------------------------------------------

faddh:  ldwdi fhalf             ; ENTRY TO ADD 1/2.
        jmp fadd                ; UNPACK AND GO ADD IT.
fsub:   jsr conupk              ; UNPACK ARGUMENT INTO ARG.
fsubt:  lda facsgn
        eor #$FF                ; COMPLEMENT IT.
        sta facsgn
        eor argsgn              ; COMPLEMENT ARISGN.
        sta arisgn
        lda facexp              ; SET CODES ON FACEXP.
        jmp faddt               ; [Y]=ARGEXP..

; C64: a joke that Microsoft hid here. WAIT 6502,1 writes MICROSOFT! at the top of
; the screen, and WAIT 6502,2 does it twice. The letters are in SINCON, after the
; numbers. The PET's screen was at $8000, which is where BASIC is on this C64, so
; it goes to the C64's screen now, and stops when that is full.
zstord: lda poker
        cmp #$66
        bne stordo
        lda poker+1
        sbc #$19
        bne stordo
        sta poker
        tay
        lda #>SCREEN            ; C64: was $80
        sta poker+1
        ldx andmsk              ; C64: 100 copies fill the screen
        dex                     ; 0 means 256, as it did before
        cpx #100
        bcc mrchkr
        lda #100
        sta andmsk
mrchkr: ldx #$0A
mrchr:  lda sincon+$1E,x
        and #$3F
        sta (poker),y
        iny
        bne pkinc
        inc poker+1
pkinc:  dex
        bne mrchr
        dec andmsk
        bne mrchkr
        rts

fadd5:  jsr shiftr              ; DO A LONG SHIFT.
        bcc fadd4               ; CONTINUE WITH ADDITION.
fadd:   jsr conupk
faddt:  jeq movfa               ; IF FAC=0, RESULT IS IN ARG.
        ldx facov
        stx oldov
        ldx #argexp             ; DEFAULT IS SHIFT ARGUMENT.
        lda argexp              ; IF ARG=0, FAC IS RESULT.
faddc:  tay                     ; ALSO COPY ACCA INTO ACCY.
        beq zerrts              ; RETURN.
        sec
        sbc facexp
        beq fadd4               ; NO SHIFTING.
        bcc fadda               ; BR IF ARGEXP.LT.FACEXP.
        sty facexp              ; RESULTING EXPONENT.
        ldy argsgn              ; SINCE ARG IS BIGGER, IT'S
        sty facsgn              ; SIGN IS SIGN OF RESULT.
        eor #$FF                ; SHIFT A NEGATIVE NUMBER OF PLACES.
        adc #0                  ; COMPLETE NEGATION. W/ C=1.
        ldy #0                  ; ZERO OLDOV.
        sty oldov
        ldx #fac                ; SHIFT THE FAC INSTEAD.
        bne fadd1
fadda:  ldy #0
        sty facov
fadd1:  cmp #256-7              ; FOR SPEED AND NECESSITY.  GETS
                                ; MOST LIKELY CASE TO SHIFTR FASTEST
                                ; AND ALLOWS SHIFTING OF NEG NUMS
                                ; BY "QINT".
        bmi fadd5               ; SHIFT BIG.
        tay
        lda facov               ; SET FACOV.
        lsr 1,x                 ; GETS 0 IN MOST SIG BIT.
        jsr rolshf              ; DO THE ROLLING.
fadd4:  bit arisgn              ; GET RESULTING SIGN.
        bpl fadd2               ; IF POSITIVE, ADD.
                                ; CARRY IS CLEAR.
fadd3:  ldy #facexp
        cpx #argexp             ; FAC IS BIGGER.
        beq subit
        ldy #argexp             ; ARG IS BIGGER.
subit:  sec
        eor #$FF
        adc oldov
        sta facov
        lda 3+ADDPRC,y
        sbc 3+ADDPRC,x
        sta faclo
        lda 2+ADDPRC,y
        sbc 2+ADDPRC,x
        sta facmo
        lda 2,y
        sbc 2,x
        sta facmoh
        lda 1,y
        sbc 1,x
        sta facho
fadflt: bcs normal              ; HERE IF SIGNS DIFFER. IF CARRY,
                                ; FAC IS SET OK.
        jsr negfac              ; NEGATE [FAC].
normal: ldy #0
        tya
        clc
norm3:  ldx facho
        bne norm1
        ldx facho+1             ; SHIFT 8 BITS AT A TIME FOR SPEED.
        stx facho
        ldx facmoh+1
        stx facmoh
        ldx facmo+1
        stx facmo
        ldx facov
        stx faclo
        sty facov
        adc #8
        cmp #8*ADDPRC+$18
        bne norm3
zerofc: lda #0                  ; NOT NEED BY NORMAL BUT BY OTHERS.
zerof1: sta facexp              ; NUMBER MUST BE ZERO.
zeroml: sta facsgn              ; MAKE SIGN POSITIVE.
        rts                     ; ALL DONE.
fadd2:  adc oldov
        sta facov
        lda faclo
        adc arglo
        sta faclo
        lda facmo
        adc argmo
        sta facmo
        lda facmoh
        adc argmoh
        sta facmoh
        lda facho
        adc argho
        sta facho
        jmp squeez              ; GO ROUND IF SIGNS SAME.

norm2:  adc #1                  ; DECREMENT SHIFT COUNT.
        asl facov               ; SHIFT ALL LEFT ONE BIT.
        rol faclo
        rol facmo
        rol facmoh
        rol facho
norm1:  bpl norm2               ; IF MSB=0 SHIFT AGAIN.
        sec
        sbc facexp
        bcs zerofc
        eor #$FF
        adc #1                  ; COMPLEMENT.
        sta facexp
squeez: bcc rndrts              ; BITS TO SHIFT?
rndshf: inc facexp
        beq overr
        ror facho
        ror facmoh
        ror facmo
        ror faclo
        ror facov
rndrts: rts                     ; ALL DONE ADDING.

negfac: com facsgn              ; COMPLEMENT FAC  ENTIRELY.
negfch: com facho               ; COMPLEMENT JUST THE NUMBER.
        com facmoh
        com facmo
        com faclo
        com facov
        inc facov
        bne incfrt
incfac: inc faclo
        bne incfrt
        inc facmo
        bne incfrt              ; IF NO CARRY, RETURN.
        inc facmoh
        bne incfrt
        inc facho               ; CARRY INCREMENT.
incfrt: rts

overr:  ldx #ERROV
        jmp error               ; TELL USER.
;
; "SHIFTR" SHIFTS [X+1:X+3] [-ACCA]  BITS RIGHT.
; SHIFTS BYTES TO START WITH IF POSSIBLE.
;
mulshf: ldx #resho-1            ; ENTRY POINT FOR MULTIPLIER.
shftr2: ldy 3+ADDPRC,x          ; SHIFT BYTES FIRST.
        sty facov
        ldy 3,x
        sty 4,x
        ldy 2,x                 ; GET MO.
        sty 3,x                 ; STORE LO.
        ldy 1,x                 ; GET HO.
        sty 2,x                 ; STORE MO.
        ldy bits
        sty 1,x                 ; STORE HO.
shiftr: adc #8
        bmi shftr2
        beq shftr2
        sbc #8                  ; C CAN BE EITHER 1,0 AND IT WORKS.
        tay
        lda facov
        bcs shftrt              ; EQUIV TO BEQ HERE.
shftr3: asl 1,x
        bcc shftr4
        inc 1,x
shftr4: ror 1,x
        ror 1,x                 ; YES, TWO OF THEM.
rolshf: ror 2,x
        ror 3,x
        ror 4,x                 ; ONE MO TIME.

        ror a                   ; ROTATE ARGUMENT 1 BIT RIGHT.
shftr7: iny
        bne shftr3              ; $$$ ( MOST EXPENSIVE ! )
shftrt: clc                     ; CLEAR OUTPUT OF FACOV.
        rts

; ----------------------------------------------------------------------
; NATURAL LOG FUNCTION.
; ----------------------------------------------------------------------

;
; CALCULATION IS BY:
; LN(F*2^N)=(N+LOG2(F))*LN(2)
; AN APPROXIMATION POLYNOMIAL IS USED TO CALCULATE LOG2(F).
; CONSTANTS USED BY LOG:
fone:   .byte $81, $00, $00, $00, $00 ; 1.0

logcn2: .byte $03               ; DEGREE-1
        .byte $7F, $5E, $56, $CB, $79 ; .43425594188
        .byte $80, $13, $9B, $0B, $64 ; .57658454134
        .byte $80, $76, $38, $93, $16 ; .96180075921
        .byte $82, $38, $AA, $3B, $20 ; 2.8853900728
sqrhlf: .byte $80, $35, $04, $F3, $34 ; SQR(0.5)
sqrtwo: .byte $81, $35, $04, $F3, $34 ; SQR(2.0)
neghlf: .byte $80, $80, $00, $00, $00 ; -1/2
log2:   .byte $80, $31, $72, $17, $F8 ; LN(2)

log:    jsr sign                ; IS IT POSITIVE?
        beq logerr
        bpl log1
logerr: jmp fcerr               ; CAN'T TOLERATE NEG OR ZERO.
log1:   lda facexp              ; GET EXPONENT INTO ACCA.
        sbc #$7F                ; REMOVE BIAS. (CARRY IS OFF)
        pha                     ; SAVE AWHILE.
        lda #$80
        sta facexp              ; RESULT IS FAC IN RANGE [0.5,1].
        ldwdi sqrhlf            ; GET POINTER TO SQR(0.5).

; CALCULATE (F-SQR(.5))/(F+SQR(.5))

        jsr fadd                ; ADD TO FAC.
        ldwdi sqrtwo            ; GET SQR(2.).
        jsr fdiv
        ldwdi fone
        jsr fsub
        ldwdi logcn2
        jsr polyx               ; EVALUATE APPROXIMATION POLYNOMIAL.
        ldwdi neghlf            ; ADD IN LAST CONSTANT.
        jsr fadd
        pla                     ; GET EXPONENT BACK.
        jsr finlog              ; ADD IT IN.
mulln2: ldwdi log2              ; MULTIPLY RESULT BY LOG(2.0).
; JMP FMULT ;MULTIPLY TOGETHER.

; ----------------------------------------------------------------------
; FLOATING MULTIPLICATION AND DIVISION.
; ----------------------------------------------------------------------

; MULTIPLICATION FAC:=ARG*FAC.
fmult:  jsr conupk              ; UNPACK THE CONSTANT INTO ARG FOR USE.
fmultt: jeq multrt              ; IF FAC=0, RETURN. FAC IS SET.
        jsr muldiv              ; FIX UP THE EXPONENTS.
        lda #0                  ; TO CLEAR RESULT.
        sta resho
        sta resmoh
        sta resmo
        sta reslo
        lda facov
        jsr mltply
        lda faclo               ; MLTPLY ARG BY FACLO.
        jsr mltply
        lda facmo               ; MLTPLY ARG BY FACMO.
        jsr mltply
        lda facmoh
        jsr mltply
        lda facho               ; MLTPLY ARG BY FACHO.
        jsr mltpl1
        jmp movfr               ; MOVE RESULT INTO FAC,
                                ; NORMALIZE RESULT, AND RETURN.
mltply: jeq mulshf              ; SHIFT RESULT RIGHT 1 BYTE.
mltpl1: lsr a
        ora #$80
mltpl2: tay
        bcc mltpl3              ; IT MULT BIT=0, JUST SHIFT.
        clc
        lda reslo
        adc arglo
        sta reslo
        lda resmo
        adc argmo
        sta resmo
        lda resmoh
        adc argmoh
        sta resmoh
        lda resho
        adc argho
        sta resho
mltpl3: ror resho
        ror resmoh
        ror resmo
        ror reslo
        ror facov               ; SAVE FOR ROUNDING.
        tya
        lsr a                   ; CLEAR MSB SO WE GET A CLOSER TO 0.
        bne mltpl2              ; SLOW AS A TURTLE !
multrt: rts

; ROUTINE TO UNPACK MEMORY INTO ARG.
conupk: stwd index1
        ldy #3+ADDPRC
        lda (index1),y
        sta arglo
        dey
        lda (index1),y
        sta argmo
        dey
        lda (index1),y
        sta argmoh
        dey
        lda (index1),y
        sta argsgn
        eor facsgn
        sta arisgn
        lda argsgn
        ora #$80
        sta argho
        dey
        lda (index1),y
        sta argexp
        lda facexp              ; SET CODES OF FACEXP.
        rts

; CHECK SPECIAL CASES AND ADD EXPONENTS FOR FMULT, FDIV.
muldiv: lda argexp              ; EXP OF ARG=0?
mldexp: beq zeremv              ; SO WE GET ZERO EXPONENT.
        clc
        adc facexp              ; RESULT IS IN ACCA.
        bcc tryoff              ; FIND [C] XOR [N].
        bmi goover              ; OVERFLOW IF BITS MATCH.
        clc
        skip2
tryoff: bpl zeremv              ; UNDERFLOW.
        adc #$80                ; ADD BIAS.
        sta facexp
        jeq zeroml              ; ZERO THE REST OF IT.
        lda arisgn
        sta facsgn              ; ARISGN IS RESULT'S SIGN.
        rts                     ; DONE.
mldvex: lda facsgn              ; GET SIGN.
        eor #$FF                ; COMPLEMENT IT.
        bmi goover
zeremv: pla                     ; GET ADDR OFF STACK.
        pla
        jmp zerofc              ; UNDERFLOW.
goover: jmp overr               ; OVERFLOW.

; MULTIPLY FAC BY 10.
mul10:  jsr movaf               ; COPY FAC INTO ARG.
        tax
        beq mul10r              ; IF [FAC]=0, GOT ANSWER.
        clc
        adc #2                  ; AUGMENT EXP BY 2.
        bcs goover              ; OVERFLOW.
finml6: ldx #0
        stx arisgn              ; SIGNS ARE SAME.
        jsr faddc               ; ADD TOGETHER.
        inc facexp              ; MULTIPLY BY TWO.
        beq goover              ; OVERFLOW.
mul10r: rts

; DIVIDE FAC BY 10.
tenzc:  .byte $84, $20, $00, $00, $00
div10:  jsr movaf               ; MOVE FAC TO ARG.
        ldwdi tenzc             ; POINT TO CONSTANT OF 10.0
        ldx #0                  ; SIGNS ARE BOTH POSITIVE.
fdivf:  stx arisgn
        jsr movfm               ; PUT IT INTO FAC.
        jmp fdivt               ; SKIP OVER NEXT TWO BYTES.
fdiv:   jsr conupk              ; UNPACK CONSTANT.
fdivt:  beq dv0err              ; CAN'T DIVIDE BY ZERO !
                                ; (NOT ENOUGH ROOM TO STORE RESULT.)
        jsr round               ; TAKE FACOV INTO ACCT IN FAC.
        lda #0                  ; NEGATE FACEXP.
        sec
        sbc facexp
        sta facexp
        jsr muldiv              ; FIX UP EXPONENTS.
        inc facexp              ; SCALE IT RIGHT.
        beq goover              ; OVERFLOW.
        ldx #256-3-ADDPRC       ; SETUP PROCEDURE.
        lda #1
divide:                         ; THIS IS THE BEST CODE IN THE WHOLE PILE.
        ldy argho               ; SEE WHAT RELATION HOLDS.
        cpy facho
        bne savquo              ; [C]=0,1. N(C=0)=0.
        ldy argmoh
        cpy facmoh
        bne savquo
        ldy argmo
        cpy facmo
        bne savquo
        ldy arglo
        cpy faclo
savquo: php
        rol a                   ; SAVE RESULT.
        bcc qshft               ; IF NOT DONE, CONTINUE.
        inx
        sta reslo,x
        beq ld100
        bpl divnrm              ; NOTE THIS REQ 1 MO RAM THEN NECESS.
        lda #1
qshft:  plp                     ; RETURN CONDITION CODES.
        bcs divsub              ; FAC .LE. ARG.
shfarg: asl arglo               ; SHIFT ARG ONE PLACE LEFT.
        rol argmo
        rol argmoh
        rol argho
        bcs savquo              ; SAVE A RESULT OF ONE FOR THIS POSITION
                                ; AND DIVIDE.
        bmi divide              ; IF MSB ON, GO DECIDE WHETHER TO SUB.
        bpl savquo
divsub: tay                     ; NOTICE C MUST BE ON HERE.
        lda arglo
        sbc faclo
        sta arglo
        lda argmo
        sbc facmo
        sta argmo
        lda argmoh
        sbc facmoh
        sta argmoh
        lda argho
        sbc facho
        sta argho
        tya
        jmp shfarg
ld100:  lda #$40                ; ONLY WANT TWO MORE BITS.
        bne qshft               ; ALWAYS BRANCHES.
divnrm: .repeat 6               ; GET LAST TWO BITS INTO MSB AND B6.
          asl a
        .endrepeat
        sta facov
        plp                     ; TO GET GARBAGE OFF STACK.
        jmp movfr               ; MOVE RESULT INTO FAC, THEN
                                ; NORMALIZE RESULT AND RETURN.
dv0err: ldx #ERRDV0
        jmp error
