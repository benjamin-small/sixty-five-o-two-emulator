; ----------------------------------------------------------------------
; FORMULA EVALUATION CODE.
; ----------------------------------------------------------------------

;
; THESE ROUTINES CHECK FOR CERTAIN "VALTYP".
; [C] IS NOT PRESERVED.
;
frmnum: jsr frmevl
chknum: clc
        skip1
chkstr: sec                     ; SET CARRY.
chkval: bit valtyp              ; WILL NOT F UP "VALTYP".
        bmi docstr
        bcs chkerr
chkok:  rts
docstr: bcs chkok
chkerr: ldx #ERRTM
errgo4: jmp error
;
; THE FORMULA EVALUATOR STARTS WITH
; [TXTPTR] POINTING TO THE FIRST CHARACTER OF THE FORMULA.
; AT THE END [TXTPTR] POINTS TO THE TERMINATOR.
; THE RESULT IS LEFT IN THE FAC.
; ON RETURN [A] DOES NOT REFLECT THE TERMINATOR.
;
; THE FORMULA EVALUATOR USES THE OPERATOR LIST (OPTAB)
; TO DETERMINE PRECEDENCE AND DISPATCH ADDRESSES FOR
; EACH OPERATOR.
; A TEMPORARY RESULT ON THE STACK HAS THE FOLLOWING FORMAT.
; THE ADDRESS OF THE OPERATOR ROUTINE.
; THE FLOATING POINT TEMPORARY RESULT.
; THE PRECEDENCE OF THE OPERATOR.
;
frmevl: ldx txtptr
        bne frmev1
        dec txtptr+1
frmev1: dec txtptr
        ldx #0                  ; INITIAL DUMMY PRECEDENCE IS 0.
        skip1
lpoper: pha                     ; SAVE LOW PRECEDENCE. (MASK.)
        txa
        pha                     ; SAVE HIGH PRECEDENCE.
        lda #1
        jsr getstk              ; MAKE SURE THERE IS ROOM FOR
                                ; RECURSIVE CALLS.
        jsr eval                ; EVALUATE SOMETHING.
        clr opmask              ; PREPARE TO BUILD MASK MAYBE.
tstop:  jsr chrgot              ; REGET LAST CHARACTER.
loprel: sec                     ; PREP TO SUBTRACT.
        sbc #GREATK             ; IS CURRENT CHARACTER A RELATION?
        bcc endrel              ; NO. RELATIONS ALL THROUGH.
        cmp #LESSTK-GREATK+1    ; REALLY RELATIONAL?
        bcs endrel              ; NO -- JUST BIG.
        cmp #1                  ; RESET CARRY FOR ZERO ONLY.
        rol a                   ; 0 TO 1, 1 TO 2, 2 TO 4.
        eor #1
        eor opmask              ; BRING IN THE OLD BITS.
        cmp opmask              ; MAKE SURE THE NEW MASK IS BIGGER.
        bcc snerr5              ; SYNTAX ERROR. BECAUSE TWO OF THE SAME.
        sta opmask              ; SAVE MASK.
        jsr chrget
        jmp loprel              ; GET THE NEXT CANDIDATE.
endrel: ldx opmask              ; WERE THERE ANY?
        bne finrel              ; YES, HANDLE AS SPECIAL OP.
        bcs qop                 ; NOT AN OPERATOR.
        adc #GREATK-PLUSTK
        bcc qop                 ; NOT AN OPERATOR.
        adc valtyp              ; [C]=1.
        jeq cat                 ; ONLY IF [A]=0 AND [VALTYP]=-1 (A STR).
        adc #$FF                ; GET BACK ORIGINAL [A].
        sta index1
        asl a                   ; MULTIPLY BY 2.
        adc index1              ; BY THREE.
        tay                     ; SET UP FOR LATER.
qprec:  pla                     ; GET PREVIOUS PRECEDENCE.
        cmp optab,y             ; IS OLD PRECEDENCE GREATER OR EQUAL?
        bcs qchnum              ; YES, GO OPERATE.
        jsr chknum              ; CAN'T BE STRING HERE.
doprec: pha                     ; SAVE OLD PRECEDENCE.
negprc: jsr dopre1              ; SET A RETURN ADDRESS FOR OP.
        pla                     ; PULL OFF PREVIOUS PRECEDENCE.
        ldy opptr               ; GET POINTER TO OP.
        bpl qprec1              ; THAT'S A REAL OPERATOR.
        tax                     ; DONE ?
        beq qopgo               ; DONE !
        bne pulstk
finrel: lsr valtyp              ; GET VALUE TYPE INTO "C".
        txa
        rol a                   ; PUT VALTYP INTO LOW ORDER BIT OF MASK.
        ldx txtptr              ; DECREMENT TEXT POINTER.
        bne finre2
        dec txtptr+1
finre2: dec txtptr
        ldy #ptdorl-optab       ; MAKE [YREG] POINT AT OPERATOR ENTRY.
        sta opmask              ; SAVE THE OPERATION MASK.
        bne qprec               ; SAVE IT ALL. BR ALWAYS.
                                ; NOTE B7(VALTYP)=0 SO CHKNUM CALL IS OK.
qprec1: cmp optab,y             ; LAST PRECEDENCE IS GREATER?
        bcs pulstk              ; YES, GO OPERATE.
        bcc doprec              ; NO SAVE ARGUMENT AND GET OTHER OPERAND.
dopre1: lda optab+2,y
        pha                     ; DISP ADDR GOES ONTO STACK.
        lda optab+1,y
        pha
        jsr pushf1              ; SAVE FAC ON STACK UNPACKED.
        lda opmask              ; [ACCA] MAY BE MASK FOR REL.
        jmp lpoper
snerr5: jmp snerr               ; GO TO AN ERROR.
pushf1: lda facsgn
        ldx optab,y             ; GET HIGH PRECEDENCE.
pushf:  tay                     ; GET POINTER INTO STACK.
        pla
        sta index1
        inc index1
        pla
        sta index1+1
        tya
                                ; STORE FAC ON STACK UNPACKED.
        pha                     ; START WITH SIGN SET UP.
forpsh: jsr round               ; PUT ROUNDED FAC ON STACK.
        lda faclo               ; ENTRY POINT TO SKIP STORING SIGN.
        pha
        lda facmo
        pha
        lda facmoh
        pha
        lda facho
        pha
        lda facexp
        pha
        jmp (index1)            ; RETURN.
qop:    ldy #255
        pla                     ; GET HIGH PRECEDENCE OF LAST OP.
qopgo:  beq qoprts              ; DONE !
qchnum: cmp #100                ; RELATIONAL OPERATOR?
        beq unpstk              ; YES, DON'T CHECK OPERAND.
        jsr chknum              ; MUST BE NUMBER.
unpstk: sty opptr               ; SAVE OPERATOR'S POINTER FOR NEXT TIME.
pulstk: pla                     ; GET MASK FOR REL OP IF IT IS ONE.
        lsr a                   ; SETUP [C] FOR DOREL'S "CHKVAL".
        sta domask              ; SAVE FOR "DOCMP".
        pla                     ; UNPACK STACK INTO ARG.
        sta argexp
        pla
        sta argho
        pla
        sta argmoh
        pla
        sta argmo
        pla
        sta arglo
        pla
        sta argsgn
        eor facsgn              ; GET PROBABLE RESULT SIGN.
        sta arisgn              ; ARITHMETIC SIGN. USED BY
                                ; ADD, SUB, MULT, DIV.
qoprts: lda facexp              ; GET IT AND SET CODES.
unprts: rts                     ; RETURN.

eval:   clr valtyp              ; ASSUME VALUE WILL BE NUMERIC.
eval0:  jsr chrget              ; GET A CHARACTER.
        bcs eval2
eval1:  jmp fin                 ; IT IS A NUMBER.
eval2:  jsr isletc              ; VARIABLE NAME?
        bcs isvar               ; YES.
        cmp #PI
        bne qdot
        ldwdi pival
        jsr movfm               ; PUT VALUE IN FOR PI.
        jmp chrget
pival:  .byte $82, $49, $0F, $DA, $A1
qdot:   cmp #'.'                ; LEADING CHARACTER OF CONSTANT?
        beq eval1
        cmp #MINUTK             ; NEGATION?
        beq domin               ; SHO IS.
        cmp #PLUSTK
        beq eval0
        cmp #34                 ; A QUOTE? A STRING?
        bne eval3
strtxt: ldwd txtptr
        adc #0                  ; TO INC, ADD C=1.
        bcc strtx2
        iny
strtx2: jsr strlit              ; YES. GO PROCESS IT.
        jmp st2txt
eval3:  cmp #NOTTK              ; CHECK FOR "NOT" OPERATOR.
        bne eval4
        ldy #nottab-optab       ; "NOT" HAS PRECEDENCE 90.
        bne gonprc              ; GO DO ITS EVALUATION.
notop:  jsr ayint               ; INTEGERIZE.
        lda faclo               ; GET THE ARGUMENT.
        eor #255
        tay
        lda facmo
        eor #255
        jmp givayf              ; FLOAT [Y,A] AS RESULT IN FAC.
                                ; AND RETURN.
eval4:  cmp #FNTK               ; USER-DEFINED FUNCTION?
        jeq fndoer
        cmp #ONEFUN             ; A FUNCTION NAME?
        bcc parchk              ; FUNCTIONS ARE THE HIGHEST NUMBERED
        jmp isfun               ; CHARACTERS SO NO NEED TO CHECK
                                ; AN UPPER-BOUND.
parchk: jsr chkopn              ; ONLY POSSIBILITY LEFT IS
        jsr frmevl              ; A FORMULA IN PARENTHESIS.
                                ; RECURSIVELY EVALUATE THE FORMULA.
chkcls: lda #41                 ; CHECK FOR A RIGHT PARENTHESE
        skip2
chkopn: lda #40
        skip2
chkcom: lda #44
;
; "SYNCHK" LOOKS AT THE CURRENT CHARACTER TO MAKE SURE IT
; IS THE SPECIFIC THING LOADED INTO ACCA JUST BEFORE THE CALL TO
; "SYNCHK". IF NOT, IT CALLS THE "SYNTAX ERROR" ROUTINE.
; OTHERWISE IT GOBBLES THE NEXT CHAR AND RETURNS,
;
; [A]=NEW CHAR AND TXTPTR IS ADVANCED BY "CHRGET".
;
synchr: ldy #0
        cmp (txtptr),y          ; CHARACTERS EQUAL?
        bne snerr
chrgo5: jmp chrget
snerr:  ldx #ERRSN              ; "SYNTAX ERROR"
        jmp error
domin:  ldy #negtab-optab       ; A PRECEDENCE BELOW "^".
gonprc: pla                     ; GET RID OF RTS ADDR.
        pla
        jmp negprc              ; EVALUTE FOR NEGATION.

isvar:  jsr ptrget              ; GET A PNTR TO VARIABLE.
isvret: stwd facmo
        ldwd varnam             ; CHECK TIME,TIME$,STATUS.
        ldx valtyp
        beq gooo                ; THE STRING IS SET UP.
        ldx #0
        stx facov
        bit faclo               ; AN ARRAY?
        bpl strrts              ; YES.
        cmp #'T'                ; TI$?
        bne strrts
        cpy #'I'+128
        bne strrts
        jsr gettim              ; YES. PUT TIME IN FACMOH-LO.
        sty tenexp              ; Y=0.
        dey
        sty fbufpt
        ldy #6                  ; SIX DIGITS TO PRINT.
        sty deccnt
        ldy #fdcend-foutbl
        jsr foutim              ; CONVERT TO ASCII.
        jmp timstr
strrts: rts
gooo:   ldx intflg
        bpl gooooo
        ldy #0
        lda (facmo),y           ; FETCH HIGH.
        tax
        iny
        lda (facmo),y
        tay                     ; PUT LOW IN Y.
        txa                     ; GET HIGH IN A.
        jmp givayf              ; FLOAT AND RETURN.
gooooo: bit faclo               ; AN ARRAY?
        bpl gomovf              ; YES.
        cmp #'T'
        bne qstatv
        cpy #'I'
        bne gomovf
        jsr gettim
        tya                     ; FOR FLOATB.
        ldx #160                ; SET EXPONNENT.
        jmp floatb
gettim: ldwdi cqtimr-2
        sei                     ; TURN OF INT SYS.
        jsr movfm
        cli                     ; BACK ON.
        sty facho               ; ZERO HIGHEST.
        rts
qstatv: cmp #'S'
        bne gomovf
        cpy #'T'
        bne gomovf
        lda cqstat
        jmp float
gomovf: ldwd facmo
        jmp movfm               ; MOVE ACTUAL VALUE IN.
                                ; AND RETURN.

isfun:  asl a                   ; MULTIPLY BY TWO.
        pha
        tax
        jsr chrget              ; SET UP FOR SYNCHK.
        cpx #2*LASNUM-256+1     ; IS IT PAST "LASNUM"?
        bcc oknorm              ; NO, MUST BE NORMAL FUNCTION.
;
; MOST FUNCTIONS TAKE A SINGLE ARGUMENT.
; THE RETURN ADDRESS OF THESE FUNCTIONS IS "CHKNUM"
; WHICH ASCERTAINS THAT [VALTYP]=0  (NUMERIC).
; NORMAL FUNCTIONS THAT RETURN STRING RESULTS
; (E.G., CHR$) MUST POP OFF THAT RETURN ADDR AND
; RETURN DIRECTLY TO "FRMEVL".
;
; THE SO-CALLED "FUNNY" FUNCTIONS CAN TAKE MORE THAN ONE ARGUMENT,
; THE FIRST OF WHICH MUST BE STRING AND THE SECOND OF WHICH
; MUST BE A NUMBER BETWEEN 0 AND 255.
; THE CLOSED PARENTHESIS MUST BE CHECKED AND RETURN IS DIRECTLY
; TO "FRMEVL" WITH THE TEXT PNTR POINTING BEYOND THE ")".
; THE POINTER TO THE DESCRIPTOR OF THE STRING ARGUMENT
; IS STORED ON THE STACK UNDERNEATH THE VALUE OF THE
; INTEGER ARGUMENT.
;
        jsr chkopn              ; CHECK FOR AN OPEN PARENTHESE
        jsr frmevl              ; EAT OPEN PAREN AND FIRST ARG.
        jsr chkcom              ; TWO ARGS SO COMMA MUST DELIMIT.
        jsr chkstr              ; MAKE SURE FIRST WAS STRING.
        pla                     ; GET FUNCTION NUMBER.
        tax
        pshwd facmo             ; SAVE POINTER AT STRING DESCRIPTOR
        txa
        pha                     ; RESAVE FUNCTION NUMBER.
                                ; THIS MUST BE ON STACK SINCE RECURSIVE.
        jsr getbyt              ; [X]=VALUE OF FORMULA.
        pla                     ; GET FUNCTION NUMBER.
        tay
        txa
        pha
        jmp fingo               ; DISPATCH TO FUNCTION.
oknorm: jsr parchk              ; READ A FORMULA SURROUNDED BY PARENS.
        pla                     ; GET DISPATCH FUNCTION.
        tay
fingo:  lda fundsp-2*ONEFUN+256,y ; MODIFY DISPATCH ADDRESS.
        sta jmper+1
        lda fundsp-2*ONEFUN+257,y
        sta jmper+2
        jsr jmper               ; DISPATCH!
                                ; STRING FUNCTIONS REMOVE THIS RET ADDR.
        jmp chknum              ; CHECK IT FOR NUMERICNESS AND RETURN.

orop:   ldy #255                ; MUST ALWAYS COMPLEMENT..
        skip2
andop:  ldy #0
        sty count               ; OPERATOR.
        jsr ayint               ; [FACMO&LO]=INT VALUE AND CHECK SIZE.
        lda facmo               ; USE DEMORGAN'S LAW ON HIGH
        eor count
        sta integr
        lda faclo               ; AND LOW.
        eor count
        sta integr+1
        jsr movfa
        jsr ayint               ; [FACMO&LO]=INT OF ARG.
        lda faclo
        eor count
        and integr+1
        eor count               ; FINISH OUT DEMORGAN.
        tay                     ; SAVE HIGH.
        lda facmo
        eor count
        and integr
        eor count
        jmp givayf              ; FLOAT [A.Y] AND RET TO USER.

;
; TIME TO PERFORM A RELATIONAL OPERATOR.
; [DOMASK] CONTAINS THE BITS AS TO WHICH RELATIONAL
; OPERATOR IT WAS. CARRY BIT ON=STRING COMPARE.
;
dorel:  jsr chkval              ; CHECK FOR MATCH.
        bcs strcmp              ; IT IS A STRING.
        lda argsgn              ; PACK ARG FOR FCOMP.
        ora #127
        and argho
        sta argho
        ldwdi argexp
        jsr fcomp
        tax
        jmp qcomp
strcmp: clr valtyp              ; RESULT WILL BE NUMERIC.
        dec opmask              ; TURN OFF VALTYP WHICH WAS STRING.
        jsr frefac              ; FREE THE FACLO STRING.
        sta dsctmp              ; SAVE FOR LATER.
        stxy dsctmp+1
        ldwd argmo              ; GET POINTER TO OTHER STRING.
        jsr fretmp              ; FREES FIRST DESC POINTER.
        stxy argmo
        tax                     ; COPY COUNT INTO X.
        sec
        sbc dsctmp              ; WHICH IS GREATER. IF 0, ALL SET UP.
        beq stasgn              ; JUST PUT SIGN OF DIFFERENCE AWAY.
        lda #1
        bcc stasgn              ; SIGN IS POSITIVE.
        ldx dsctmp              ; LENGTH OF FAC IS SHORTER.
        lda #$FF                ; GET A MINUS 1 FOR NEGATIVES.
stasgn: sta facsgn              ; KEEP FOR LATER.
        ldy #255                ; SET POINTER TO FIRST STRING. (ARG.)
        inx                     ; TO LOOP PROPERLY.
nxtcmp: iny
        dex                     ; ANY CHARACTERS LEFT TO COMPARE?
        bne getcmp              ; NOT DONE YET.
        ldx facsgn              ; USE SIGN OF LENGTH DIFFERENCE
                                ; SINCE ALL CHARACTERS ARE THE SAME.
qcomp:  bmi docmp               ; C IS ALWAYS SET THEN.
        clc
        bcc docmp               ; ALWAYS BRANCH.
getcmp: lda (argmo),y           ; GET NEXT CHAR TO COMPARE.
        cmp (dsctmp+1),y        ; SAME?
        beq nxtcmp              ; YEP. TRY FURTHER.
        ldx #$FF                ; SET A POSITIVE DIFFERENCE.
        bcs docmp               ; PUT STACK BACK TOGETHER.
        ldx #1                  ; SET A NEGATIVE DIFFERENCE.
docmp:  inx                     ; -1 TO 1, 0 TO 2, 1 TO 4.
        txa
        rol a
        and domask
        beq goflot
        lda #$FF                ; MAP 0 TO 0. ALL OTHERS TO -1.
goflot: jmp float               ; FLOAT THE ONE-BYTE RESULT INTO FAC.
