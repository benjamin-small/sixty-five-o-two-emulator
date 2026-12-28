; ----------------------------------------------------------------------
; EXPONENTIATION AND SQUARE ROOT FUNCTION.
; ----------------------------------------------------------------------

; SQUARE ROOT FUNCTION --- SQR(A)
; USE SQR(X)=X^.5
sqr:    jsr movaf               ; MOVE FAC INTO ARG.
        ldwdi fhalf
        jsr movfm               ; PUT MEMORY INTO FAC.
                                ; LAST THING FETCHED IS FACEXP. INTO ACCX.
; JMP FPWRT ;FALL INTO FPWRT.

; EXPONENTIATION ---  X^Y.
; N.B.  0^0=1
; FIRST CHECK IF Y=0. IF SO, THE RESULT IS 1.
; NEXT CHECK IF X=0. IF SO THE RESULT IS 0.
; THEN CHECK IF X.GT.0. IF NOT CHECK THAT Y IS AN INTEGER.
; IF SO, NEGATE X, SO THAT LOG DOESN'T GIVE FCERR.
; IF X IS NEGATIVE AND Y IS ODD, NEGATE THE RESULT
; RETURNED BY EXP.
; TO COMPUTE THE RESULT USE X^Y=EXP((Y*LOG(X)).
fpwrt:  beq exp                 ; IF FAC=0, JUST EXPONENTIATE THAT.
        lda argexp              ; IS X=0?
        bne fpwrt1
        jmp zerof1              ; ZERO FAC.
fpwrt1: ldxyi tempf3            ; SAVE FOR LATER IN A TEMP.
        jsr movmf
                                ; Y=0 ALREADY. GOOD IN CASE NO ONE CALLS INT.
        lda argsgn
        bpl fpwr1               ; NO PROBLEMS IF X.GT.0.
        jsr int                 ; INTEGERIZE THE FAC.
        ldwdi tempf3            ; GET ADDR OF COMPERAND.
        jsr fcomp               ; EQUAL?
        bne fpwr1               ; LEAVE X NEG. LOG WILL BLOW HIM OUT.
                                ; A=-1 AND Y IS IRRELEVANT.
        tya                     ; NEGATE X. MAKE POSITIVE.
        ldy integr              ; GET EVENNESS.
fpwr1:  jsr movfa1              ; ALTERNATE ENTRY POINT.
        tya
        pha                     ; SAVE EVENNESS FOR LATER.
        jsr log                 ; FIND LOG.
        ldwdi tempf3            ; MULTIPLY FAC TIMES LOG(X).
        jsr fmult
        jsr exp                 ; EXPONENTIATE THE FAC.
        pla
        lsr a                   ; IS IT EVEN?
        bcc negrts              ; YES. OR X.GT.0.
                                ; NEGATE THE NUMBER IN FAC.
negop:  lda facexp
        beq negrts
        com facsgn
negrts: rts

; ----------------------------------------------------------------------
; EXPONENTIATION FUNCTION.
; ----------------------------------------------------------------------

; FIRST SAVE THE ORIGINAL ARGUMENT AND MULTIPLY THE FAC BY
; LOG2(E). THE RESULT IS USED TO DETERMINE IF OVERFLOW
; WILL OCCUR SINCE EXP(X)=2^(X*LOG2(E)) WHERE
; LOG2(E)=LOG(E) BASE 2. THEN SAVE THE INTEGER PART OF
; THIS TO SCALE THE ANSWER AT THE END. SINCE
; 2^Y=2^INT(Y)*2^(Y-INT(Y)) AND 2^INT(Y) IS EASY TO COMPUTE.
; NOW COMPUTE 2^(X*LOG2(E)-INT(X*LOG2(E)) BY
; P(LN(2)*(INT(X*LOG2(E))+1)-X) WHERE P IS AN APPROXIMATION
; POLYNOMIAL. THE RESULT IS THEN SCALED BY THE POWER OF 2
; PREVIOUSLY SAVED.

logeb2: .byte $81, $38, $AA, $3B, $29 ; LOG(E) BASE 2.

expcon: .byte $07               ; DEGREE-1
        .byte $71, $34, $58, $3E, $56 ; .000021498763697
        .byte $74, $16, $7E, $B3, $1B ; .00014352314036
        .byte $77, $2F, $EE, $E3, $85 ; .0013422634824
        .byte $7A, $1D, $84, $1C, $2A ; .0096140170119
        .byte $7C, $63, $59, $58, $0A ; .055505126860
        .byte $7E, $75, $FD, $E7, $C6 ; .24022638462
        .byte $80, $31, $72, $18, $10 ; .69314718608
        .byte $81, $00, $00, $00, $00 ; 1.0

exp:    ldwdi logeb2            ; MULTIPLY BY LOG(E) BASE 2.
        jsr fmult
        lda facov
        adc #$50
        bcc stold
        jsr incrnd
stold:  sta oldov
        jsr movef               ; TO SAVE IN ARG WITHOUT ROUND.
        lda facexp
        cmp #$88                ; IF ABS(FAC) .GE. 128, TOO BIG.
        bcc exp1
gomldv: jsr mldvex              ; OVERFLOW OR OVERFLOW.
exp1:   jsr int
        lda integr              ; GET LOW PART.
        clc
        adc #$81
        beq gomldv              ; OVERFLOW OR OVERFLOW !!
        sec
        sbc #1                  ; SUBTRACT 1.
        pha                     ; SAVE A WHILE.
        ldx #4+ADDPRC           ; PREP TO SWAP FAC AND ARG.
swaplp: lda argexp,x
        ldy facexp,x
        sta facexp,x
        sty argexp,x
        dex
        bpl swaplp
        lda oldov
        sta facov
        jsr fsubt
        jsr negop               ; NEGATE FAC.
        ldwdi expcon
        jsr poly
        clr arisgn              ; MULTIPLY BY POSITIVE 1.0.
        pla                     ; GET SCALE FACTOR.
        jsr mldexp              ; MODIFY FACEXP AND CHECK FOR OVERFLOW.
        rts                     ; HAS TO DO JSR DUE TO PULAS IN MULDIV.

; ----------------------------------------------------------------------
; POLYNOMIAL EVALUATOR AND THE RANDOM NUMBER GENERATOR.
; ----------------------------------------------------------------------

; EVALUATE P(X^2)*X
; POINTER TO DEGREE IS IN [Y,A].
; THE CONSTANTS FOLLOW THE DEGREE.
; FOR X=FAC, COMPUTE:
; C0*X+C1*X^3+C2*X^5+C3*X^7+...+C(N)*X^(2*N+1)
polyx:  stwd polypt             ; RETAIN POLYNOMIAL POINTER FOR LATER.
        jsr mov1f               ; SAVE FAC IN FACTMP.
        lda #tempf1
        jsr fmult               ; COMPUTE X^2.
        jsr poly1               ; COMPUTE P(X^2).
        ldwdi tempf1
        jmp fmult               ; MULTIPLY BY FAC AGAIN.

; POLYNOMIAL EVALUATOR.
; POINTER TO DEGREE IS IN [Y,A].
; COMPUTE:
; C0+C1*X+C2*X^2+C3*X^3+C4*X^4+...+C(N-1)*X^(N-1)+C(N)*X^N.
poly:   stwd polypt
poly1:  jsr mov2f               ; SAVE FAC.
        lda (polypt),y
        sta degree
        ldy polypt
        iny
        tya
        bne poly3
        inc polypt+1
poly3:  sta polypt
        ldy polypt+1
poly2:  jsr fmult
        ldwd polypt             ; GET CURRENT POINTER.
        clc
        adc #4+ADDPRC
        bcc poly4
        iny
poly4:  stwd polypt
        jsr fadd                ; ADD IN CONSTANT.
        ldwdi tempf2            ; MULTIPLY THE ORIGINAL FAC.
        dec degree              ; DONE?
        bne poly2
randrt: rts                     ; YES.

; PSUEDO-RANDOM NUMBER GENERATOR.
; IF ARG=0, THE LAST RANDOM NUMBER GENERATED IS RETURNED.
; IF ARG .LT. 0, A NEW SEQUENCE OF RANDOM NUMBERS IS
; STARTED USING THE ARGUMENT.
; TO FORM THE NEXT RANDOM NUMBER IN THE SEQUENCE,
; MULTIPLY THE PREVIOUS RANDOM NUMBER BY A RANDOM CONSTANT
; AND ADD IN ANOTHER RANDOM CONSTANT. THE THEN HO
; AND LO BYTES ARE SWITCHED, THE EXPONENT IS PUT WHERE
; IT WILL BE SHIFTED IN BY NORMAL, AND THE EXPONENT IN THE FAC
; IS SET TO 200 SO THE RESULT WILL BE LESS THAN 1. THIS
; IS THEN NORMALIZED AND SAVED FOR THE NEXT TIME.
; THE HO AND LOW BYTES WERE SWITCHED SO THERE WILL BE A
; RANDOM CHANCE OF GETTING A NUMBER LESS THAN OR GREATER
; THAN .5 .

rmulzc: .byte $98, $35, $44, $7A
raddzc: .byte $68, $28, $B1, $46

rnd:    jsr sign                ; GET SIGN INTO ACCX.
        bmi rnd1                ; START NEW SEQUENCE IF NEGATIVE.
        bne qsetnr
                                ; TIMERS ARE AT 9044(L0),45(HI),48(LO),49(HI) HEX.
                                ; FIRST TWO ARE ALWAYS FREE RUNNING.
                                ; SECOND PAIR IS NOT. LO IS FREER THAN HI THEN.
                                ; SO ORDER IN FAC IS 44,48,45,49.
        lda cqhtim
        sta facho
        lda cqhtim+2            ; C64: was +4. Its timers are side by side
        sta facmoh
        lda cqhtim+1
        sta facmo
        lda cqhtim+3            ; C64: was +5
        sta faclo
        jmp strnex
qsetnr: ldwdi rndx              ; GET LAST ONE INTO FAC.
        jsr movfm
        ldwdi rmulzc            ; MULTIPLY BY RANDOM CONSTANT.
        jsr fmult
        ldwdi raddzc
        jsr fadd                ; ADD RANDOM CONSTANT.
rnd1:   ldx faclo
        lda facho
        sta faclo
        stx facho               ; REVERSE HO AND LO.
        ldx facmoh
        lda facmo
        sta facmoh
        stx facmo
strnex: clr facsgn              ; MAKE NUMBER POSITIVE.
        lda facexp              ; PUT EXP WHERE IT WILL
        sta facov               ; BE SHIFTED IN BY NORMAL.
        lda #$80
        sta facexp              ; MAKE RESULT BETWEEN 0 AND 1.
        jsr normal              ; NORMALIZE.
        ldxyi rndx
gmovmf: jmp movmf               ; PUT NEW ONE INTO MEMORY.

; ----------------------------------------------------------------------
; SINE, COSINE AND TANGENT FUNCTIONS.
; ----------------------------------------------------------------------

; COSINE FUNCTION.
; USE COS(X)=SIN(X+PI/2)
cos:    ldwdi pi2               ; PNTR TO PI/2.
        jsr fadd                ; ADD IT IN.
                                ; FALL INTO SIN.

; SINE FUNCTION.
; USE IDENTITIES TO GET FAC IN QUADRANTS I OR IV.
; THE FAC IS DIVIDED BY 2*PI AND THE INTEGER PART IS IGNORED
; BECAUSE SIN(X+2*PI)=SIN(X). THEN THE ARGUMENT CAN BE COMPARED
; WITH PI/2 BY COMPARING THE RESULT OF THE DIVISION
; WITH PI/2/(2*PI)=1/4.
; IDENTITIES ARE THEN USED TO GET THE RESULT IN QUADRANTS
; I OR IV. AN APPROXIMATION POLYNOMIAL IS THEN USED TO
; COMPUTE SIN(X).
sin:    jsr movaf
        ldwdi twopi             ; GET PNTR TO DIVISOR.
        ldx argsgn              ; GET SIGN OF RESULT.
        jsr fdivf
        jsr movaf               ; GET RESULT INTO ARG.
        jsr int                 ; INTEGERIZE FAC.
        clr arisgn              ; ALWAYS HAVE THE SAME SIGN.
        jsr fsubt               ; KEEP ONLY THE FRACTIONAL PART.
        ldwdi fr4               ; GET PNTR TO 1/4.
        jsr fsub                ; COMPUTE 1/4-FAC.
        lda facsgn              ; SAVE SIGN FOR LATER.
        pha
        bpl sin1                ; FIRST QUADRANT.
        jsr faddh               ; ADD 1/2 TO FAC.
        lda facsgn              ; SIGN IS NEGATIVE?
        bmi sin2
        com tansgn              ; QUADRANTS II AND III COME HERE.
sin1:   jsr negop               ; IF POSITIVE, NEGATE IT.
sin2:   ldwdi fr4               ; POINTER TO 1/4.
        jsr fadd                ; ADD IT IN.
        pla                     ; GET ORIGINAL QUADRANT.
        bpl sin3
        jsr negop               ; IF NEGATIVE, NEGATE RESULT.
sin3:   ldwdi sincon
gpolyx: jmp polyx               ; DO APPROXIMATION POLYNOMIAL.

; TANGENT FUNCTION.
tan:    jsr mov1f               ; MOVE FAC INTO TEMPORARY.
        clr tansgn              ; REMEMBER WHETHER TO NEGATE.
        jsr sin                 ; COMPUTE THE SIN.
        ldxyi tempf3
        jsr gmovmf              ; PUT SIGN INTO OTHER TEMP.
        ldwdi tempf1
        jsr movfm               ; PUT THIS MEMORY LOC INTO FAC.
        clr facsgn              ; START OFF POSITIVE.
        lda tansgn
        jsr cosc                ; COMPUTE COSINE.
        ldwdi tempf3            ; ADDRESS OF SINE VALUE.
gfdiv:  jmp fdiv                ; DIVIDE SINE BY COSINE AND RETURN.
cosc:   pha
        jmp sin1

pi2:    .byte $81, $49, $0F, $DB-ADDPRC, $A2 ; PI/2
twopi:  .byte $83, $49, $0F, $DB-ADDPRC, $A2 ; 2*PI.
fr4:    .byte $7F, $00, $00, $00, $00 ; 1/4

sincon: .byte $05               ; DEGREE-1.
        .byte $84, $E6, $1A, $2D, $1B ; -14.381383816
        .byte $86, $28, $07, $FB, $F8 ; 42.07777095
        .byte $87, $99, $68, $89, $01 ; -76.704133676
        .byte $87, $23, $35, $DF, $E1 ; 81.605223690
        .byte $86, $A5, $5D, $E7, $28 ; -41.34170209
        .byte $83, $49, $0F, $DA, $A2 ; 6.2831853070
        .byte $A1, $54, $46, $8F, $13 ; 7.2362932E7
        .byte $8F, $52, $43, $89, $CD ; 73276.2515

; ----------------------------------------------------------------------
; ARCTANGENT FUNCTION.
; ----------------------------------------------------------------------

; USE IDENTITIES TO GET ARG BETWEEN 0 AND 1 AND THEN USE AN
; APPROXIMATION POLYNOMIAL TO COMPUTE ARCTAN(X).
atn:    lda facsgn              ; WHAT IS SIGN?
        pha                     ; (MEANWHILE SAVE FOR LATER.)
        bpl atn1
        jsr negop               ; IF NEGATIVE, NEGATE FAC.
                                ; USE ARCTAN(X)=-ARCTAN(-X) .
atn1:   lda facexp
        pha                     ; SAVE THIS TOO FOR LATER.
        cmp #$81                ; SEE IF FAC .GE. 1.0 .
        bcc atn2                ; IT IS LESS THAN 1.
        ldwdi fone              ; GET PNTR TO 1.0 .
        jsr fdiv                ; COMPUTE RECIPROCAL.
                                ; USE ARCTAN(X)=PI/2-ARCTAN(1/X) .
atn2:   ldwdi atncon            ; PNTR TO ARCTAN CONSTANTS.
        jsr polyx
        pla
        cmp #$81                ; WAS ORIGINAL ARGUMENT .LT. 1 ?
        bcc atn3                ; YES.
        ldwdi pi2
        jsr fsub                ; SUBTRACT ARCTAGN FROM PI/2.
atn3:   pla                     ; WAS ORIGINAL ARGUMENT POSITIVE?
        bpl atn4                ; YES.
        jmp negop               ; IF NEGATIVE, NEGATE RESULT.
atn4:   rts                     ; ALL DONE.

atncon: .byte $0B               ; DEGREE-1.
        .byte $76, $B3, $83, $BD, $D3 ; -.0006847939119
        .byte $79, $1E, $F4, $A6, $F5 ; .004850942156
        .byte $7B, $83, $FC, $B0, $10 ; -.01611170184
        .byte $7C, $0C, $1F, $67, $CA ; .03420963805
        .byte $7C, $DE, $53, $CB, $C1 ; -.05427913276
        .byte $7D, $14, $64, $70, $4C ; .07245719654
        .byte $7D, $B7, $EA, $51, $7A ; -.08980239538
        .byte $7D, $63, $30, $88, $7E ; .1109324134
        .byte $7E, $92, $44, $99, $3A ; -.1428398077
        .byte $7E, $4C, $CC, $91, $C7 ; .1999991205
        .byte $7F, $AA, $AA, $AA, $13 ; -.3333333157
        .byte $81, $00, $00, $00, $00 ; 1.0
