; ----------------------------------------------------------------------
; DIMENSION AND VARIABLE SEARCHING.
; ----------------------------------------------------------------------

;
; THE "DIM" CODE SETS [DIMFLG] AND THEN FALLS INTO THE VARIABLE SEARCH
; ROUTINE, WHICH LOOKS AT DIMFLG AT THREE DIFFERENT POINTS.
; 1) IF AN ENTRY IS FOUND, "DIMFLG" BEING ON INDICATES
; A "DOUBLY" DIMENSIONED VARIABLE.
; 2) WHEN A NEW ENTRY IS BEING BUILT "DIMFLG" BEING ON
; INDICTAES THE INDICES SHOULD BE USED FOR THE
; SIZE OF EACH INDEX. OTHERWISE THE DEFAULT OF TEN
; IS USED.
; 3) WHEN THE BUILD ENTRY CODE FINISHES, ONLY IF "DIMFLG" IS OFF
; WILL INDEXING BE DONE.
;
dim3:   jsr chkcom              ; MUST BE A COMMA
dim:    tax                     ; SET [ACCX] NONZERO.
                                ; [ACCA] MUST BE NONZERO TO WORK RIGHT.
dim1:   jsr ptrgt1
dimcon: jsr chrgot              ; GET LAST CHARACTER.
        bne dim3
        rts
;
; ROUTINE TO READ THE VARIABLE NAME AT THE CURRENT TEXT POSITION
; AND  PUT A POINTER TO ITS VALUE IN VARPNT. [TXTPTR]
; POINTS TO THE TERMINATING CHARCTER.. NOT THAT EVALUATING SUBSCRIPTS
; IN A VARIABLE NAME CAN CAUSE RECURSIVE CALLS TO "PTRGET" SO AT
; THAT POINT ALL VALUES MUST BE STORED ON THE STACK.
;
ptrget: ldx #0                  ; MAKE [ACCX]=0.
        jsr chrgot              ; RETRIEVE LAST CHARACTER.
ptrgt1: stx dimflg              ; STORE FLAG AWAY.
ptrgt2: sta varnam
        jsr chrgot              ; GET CURRENT CHARACTER
                                ; MAYBE WITH FUNCTION BIT OFF.
        jsr isletc              ; CHECK FOR LETTER.
        bcs ptrgt3              ; MUST HAVE A LETTER.
interr: jmp snerr
ptrgt3: ldx #0                  ; ASSUME NO SECOND CHARACTER.
        stx valtyp              ; DEFAULT IS NUMERIC.
        stx intflg              ; ASSUME FLOATING.
        jsr chrget              ; GET FOLLOWING CHARACTER.
        bcc issec               ; CARRY RESET BY CHRGET IF NUMERIC.
        jsr isletc              ; SET CARRY IF NOT ALPHABETIC.
        bcc nosec               ; ALLOW ALPHABETICS.
issec:  tax                     ; IT IS A NUMBER -- SAVE IN ACCX.
eatem:  jsr chrget              ; LOOK AT NEXT CHARACTER.
        bcc eatem               ; SKIP NUMERICS.
        jsr isletc
        bcs eatem               ; SKIP ALPHABETICS.
nosec:  cmp #'$'                ; IS IT A STRING?
        bne notstr              ; IF NOT, [VALTYP]=0.
        lda #$FF                ; SET [VALTYP]=255 (STRING !).
        sta valtyp
        bnea turnon             ; ALWAYS GOES.
notstr: cmp #'%'                ; INTEGER VARIABLE?
        bne strnam              ; NO.
        lda subflg
        bne interr
        lda #128
        sta intflg              ; SET FLAG.
        ora varnam              ; TURN ON BOTH HIGH BITS.
        sta varnam
turnon: txa
        ora #128                ; TURN ON MSB OF SECOND CHARACTER.
        tax
        jsr chrget              ; GET CHARACTER AFTER $.
strnam: stx varnam+1            ; STORE AWAY SECOND CHARACTER.
        sec
        ora subflg              ; ADD FLAG WHETHER TO ALLOW ARRAYS.
        sbc #40                 ; (CHECK FOR "(") WON'T MATCH IF SUBFLG SET.
        jeq isary               ; IT IS!
        clr subflg              ; ALLOW SUBSCRIPTS AGAIN.
        lda vartab              ; PLACE TO START SEARCH.
        ldx vartab+1
        ldy #0
stxfnd: stx lowtr+1
lopfnd: sta lowtr
        cpx arytab+1            ; AT END OF TABLE YET?
        bne lopfn
        cmp arytab
        beq notfns              ; YES. WE COULDN'T FIND IT.
lopfn:  lda varnam
        cmp (lowtr),y           ; COMPARE HIGH ORDERS.
        bne notit               ; NO COMPARISON.
        lda varnam+1
        iny
        cmp (lowtr),y           ; AND THE LOW PART?
        beq finptr              ; THAT'S IT ! THAT'S IT !
        dey
notit:  clc
        lda lowtr
        adc #6+ADDPRC           ; MAKES NO DIF AMONG TYPES.
        bcc lopfnd
        inx
        bnea stxfnd             ; ALWAYS BRANCHES.

;
; TEST FOR A LETTER. / CARRY OFF= NOT A LETTER.
; CARRY ON= A LETTER.
;
isletc: cmp #'A'
        bcc islrts              ; IF LESS THAN "A", RET.
        sbc #'Z'+1
        sec
        sbc #256-'Z'-1          ; RESET CARRY IF [A] .GT. "Z".
islrts: rts                     ; RETURN TO CALLER.

notfns: pla                     ; CHECK WHO'S CALLING.
        pha                     ; RESTORE IT.
        cmp #<(isvret-1)                 ; IS EVAL CALLING?
        bne notevl              ; NO, CARRY ON.
ldzr:   ldwdi zero              ; SET UP PNTR TO SIMULATED ZERO.
        rts                     ; FOR STRINGS OR NUMERIC.
                                ; AND FOR INTEGERS TOO.
notevl: ldwd varnam
        cmp #'T'
        bne qstavr
        cpy #'I'+128
        beq ldzr
        cpy #'I'
        bne qstavr
gobadv: jmp snerr
qstavr: cmp #'S'
        bne varok
        cpy #'T'
        beq gobadv
varok:  ldwd arytab
        stwd lowtr              ; LOWEST THING TO MOVE.
        ldwd strend             ; GET HIGHEST ADDR TO MOVE.
        stwd hightr
        clc
        adc #6+ADDPRC
        bcc noteve
        iny
noteve: stwd highds             ; PLACE TO STUFF IT.
        jsr bltu                ; MOVE IT ALL.
                                ; NOTE [Y,A] HAS [HIGHDS] FOR REASON.
        ldwd highds             ; AND SET UP
        iny
        stwd arytab             ; NEW START OF ARRAY TABLE.
        ldy #0                  ; GET ADDR OF VARIABLE ENTRY.
        lda varnam
        sta (lowtr),y
        iny
        lda varnam+1
        sta (lowtr),y           ; STORE NAME OF VARIABLE.
        lda #0
        iny
        sta (lowtr),y
        iny
        sta (lowtr),y
        iny
        sta (lowtr),y
        iny
        sta (lowtr),y           ; FOURTH ZERO FOR DEF FUNC.
        iny
        sta (lowtr),y
finptr: lda lowtr
        clc
        adc #2
        ldy lowtr+1
        bcc finnow
        iny
finnow: stwd varpnt             ; THIS IS IT.
        rts

; ----------------------------------------------------------------------
; MULTIPLE DIMENSION CODE.
; ----------------------------------------------------------------------

fmaptr: lda count
        asl a
        adc #5                  ; POINT TO ENTRIES. C CLR'D BY ASL.
        adc lowtr
        ldy lowtr+1
        bcc jsrgm
        iny
jsrgm:  stwd arypnt
        rts

n32768: .byte 144, 128, 0, 0    ; -32768.

;
; INTIDX READS A FORMULA FROM THE CURRENT POSITION AND
; TURNS IT INTO A POSITIVE INTEGER
; LEAVING THE RESULT IN FACMO&LO. NEGATIVE ARGUMENTS
; ARE NOT ALLOWED.
;
intidx: jsr chrget
        jsr frmevl              ; GET A NUMBER
posint: jsr chknum
        lda facsgn
        bmi nonono              ; IF NEGATIVE, BLOW HIM OUT.
ayint:  lda facexp
        cmp #144                ; FAC .GT. 32767?
        bcc qintgo
        ldwdi n32768            ; GET ADDR OF -32768.
        jsr fcomp               ; SEE IF FAC=[[Y,A]].
nonono: bne fcerr               ; NO, FAC IS TOO BIG.
qintgo: jmp qint                ; GO TO QINT AND SHOVE IT.
;
; FORMAT OF ARRAYS IN CORE.
;
; DESCRIPTOR:
; LOWBYTE = FIRST CHARACTER.
; HIGHBYTE = SECOND CHARACTER (200 BIT IS STRING FLAG).
; LENGTH OF ARRAY IN CORE IN BYTES (INCLUDES EVERYTHING).
; NUMBER OF DIMENSIONS.
; FOR EACH DIMENSION STARTING WITH THE FIRST A LIST
; (2 BYTES EACH) OF THE MAX INDICE+1
; THE VALUES
;
isary:  lda dimflg
        ora intflg
        pha                     ; SAVE [DIMFLG] FOR RECURSION.
        lda valtyp
        pha                     ; SAVE [VALTYP] FOR RECURSION.
        ldy #0                  ; SET NUMBER OF DIMENSIONS TO ZERO.
indlop: tya                     ; SAVE NUMBER OF DIMS.
        pha
        pshwd varnam            ; SAVE LOOKS.
        jsr intidx              ; EVALUATE INDICE INTO FACMO&LO.
        pulwd varnam            ; GET BACK ALL... WE'RE HOME.
        pla                     ; (# OF DIMS).
        tay
        tsx
        lda 258,x
        pha                     ; PUSH DIMFLG AND VALTYP FURTHER.
        lda 257,x
        pha
        lda indice              ; PUT INDICE ONTO STACK.
        sta 258,x               ; UNDER DIMFLG AND VALTYP.
        lda indice+1
        sta 257,x
        iny                     ; INCREMENT # OF DIMS.
        jsr chrgot              ; GET TERMINATING CHARACTER.
        cmp #44                 ; A COMMA?
        beq indlop              ; YES.
        sty count               ; SAVE COUNT OF DIMS.
        jsr chkcls              ; MUST BE CLOSED PAREN.
        pla
        sta valtyp              ; GET VALTYP AND
        pla
        sta intflg
        and #127
        sta dimflg              ; DIMFLG OFF STACK.
        ldx arytab              ; PLACE TO START SEARCH.
        lda arytab+1
lopfda: stx lowtr
        sta lowtr+1
        cmp strend+1            ; END OF ARRAYS?
        bne lopfdv
        cpx strend
        beq notfdd              ; A FINE THING! NO ARRAY!.
lopfdv: ldy #0
        lda (lowtr),y
        iny
        cmp varnam              ; COMPARE HIGH ORDERS.
        bne nmary1              ; NO WAY IS IT THIS. GET OUT OF HERE.
        lda varnam+1
        cmp (lowtr),y           ; LOW ORDERS?
        beq gotary              ; WELL, HERE IT IS !!
nmary1: iny
        lda (lowtr),y           ; GET LENGTH.
        clc
        adc lowtr
        tax
        iny
        lda (lowtr),y
        adc lowtr+1
        bcc lopfda              ; ALWAYS BRANCHES.
bserr:  ldx #ERRBS              ; GET BAD SUB ERROR NUMBER.
        skip2
fcerr:  ldx #ERRFC              ; TOO BIG. "FUNCTION CALL" ERROR.
errgo3: jmp error
gotary: ldx #ERRDD              ; PERHAPS A "RE-DIMENSION" ERROR
        lda dimflg              ; TEST THE DIMFLG
        bne errgo3
        jsr fmaptr
        lda count               ; GET NUMBER OF DIMS INPUT.
        ldy #4
        cmp (lowtr),y           ; # OF DIMS THE SAME?
        bne bserr               ; SAME SO GO GET DEFINITION.
        jmp getdef

;
; HERE WHEN VARIABLE IS NOT FOUND IN THE ARRAY TABLE.
;
; BUILDING AN ENTRY.
;
; PUT DOWN THE DESCRIPTOR.
; SETUP NUMBER OF DIMENSIONS.
; MAKE SURE THERE IS ROOM FOR THE NEW ENTRY.
; REMEMBER "VARPNT".
; TALLY=4.
; SKIP 2 LOCS FOR LATER FILL IN OF SIZE.
; LOOP: GET AN INDICE
; PUT DOWN NUMBER+1 AND INCREMENT VARPTR.
; TALLY=TALLY*NUMBER+1.
; DECREMENT NUMBER-DIMS.
; BNE LOOP
; CALL "REASON" WITH [Y,A] REFLECTING LAST LOC OF VARIABLE.
; UPDATE STREND.
; ZERO ALL.
; MAKE TALLY INCLUDE MAXDIMS AND DESCRIPTOR.
; PUT DOWN TALLY.
; IF CALLED BY DIMENSION, RETURN.
; OTHERWISE INDEX INTO THE VARIABLE AS IF IT
; WERE FOUND ON THE INITIAL SEARCH.
;
notfdd: jsr fmaptr              ; FORM ARYPNT.
        jsr reason
        lda #0
        tay
        sta curtol+1
        ldx #5
        lda varnam              ; THIS CODE ONLY WORKS FOR INTPRC=1
        sta (lowtr),y           ; IF ADDPRC=1.
        bpl notflt
        dex
notflt: iny
        lda varnam+1
        sta (lowtr),y
        bpl stomlt
        dex
        dex
stomlt: stx curtol
        lda count
        .repeat 3
          iny
        .endrepeat
        sta (lowtr),y           ; SAVE NUMBER OF DIMENSIONS.
loppta: ldx #11                 ; DEFAULT SIZE.
        lda #0
        bit dimflg
        bvc notdim              ; NOT IN A DIM STATEMENT.
        pla                     ; GET LOW ORDER OF INDICE.
        clc
        adc #1
        tax
        pla                     ; GET HIGH PART OF INDICE.
        adc #0
notdim: iny
        sta (lowtr),y           ; STORE HIGH PART OF INDICE.
        iny
        txa
        sta (lowtr),y           ; STORE LOW ORDER OF INDICE.
        jsr umult               ; [X,A]=[CURTOL]*[LOWTR,Y]
        stx curtol              ; SAVE NEW TALLY.
        sta curtol+1
        ldy index
        dec count               ; ANY MORE INDICES LEFT?
        bne loppta              ; YES.
        adc arypnt+1
        bcs omerr1              ; OVERFLOW.
        sta arypnt+1            ; COMPUTE WHERE TO ZERO.
        tay
        txa
        adc arypnt
        bcc grease
        iny
        beq omerr1
grease: jsr reason              ; GET ROOM.
        stwd strend             ; NEW END OF STORAGE.
        lda #0                  ; STORING [ACCA] IS FASTER THAN CLEAR.
        inc curtol+1
        ldy curtol
        beq deccur
zerita: dey
        sta (arypnt),y
        bne zerita              ; NO. CONTINUE.
deccur: dec arypnt+1
        dec curtol+1
        bne zerita              ; DO ANOTHER BLOCK.
        inc arypnt+1            ; BUMP BACK UP. WILL USE LATER.
        sec
        lda strend              ; RESTORE [ACCA].
        sbc lowtr               ; DETERMINE LENGTH.
        ldy #2
        sta (lowtr),y           ; LOW.
        lda strend+1
        iny
        sbc lowtr+1
        sta (lowtr),y           ; HIGH.
        lda dimflg
        bne dimrts              ; BYE.
        iny
;
; AT THIS POINT [LOWTR,Y] POINTS BEYOND THE SIZE TO THE NUMBER OF
; DIMENSIONS. STRATEGY:
; NUMDIM=NUMBER OF DIMENSIONS.
; CURTOL=0.
; INLPNM:GET A NEW INDICE.
; MAKE SURE INDICE IS NOT TOO BIG.
; MULTIPLY CURTOL BY CURMAX.
; ADD INDICE TO CURTOL.
; NUMDIM=NUMDIM-1.
; BNE INLPNM.
; USE [CURTOL]*4 AS OFFSET.
;
getdef: lda (lowtr),y
        sta count               ; SAVE A COUNTER.
        lda #0                  ; ZERO [CURTOL].
        sta curtol
inlpnm: sta curtol+1
        iny
        pla                     ; GET LOW INDICE.
        tax
        sta indice
        pla                     ; AND THE HIGH PART
        sta indice+1
        cmp (lowtr),y           ; COMPARE WITH MAX INDICE.
        bcc inlpn2
        bne bserr7              ; IF GREATER, "BAD SUBSCRIPT" ERROR.
        iny
        txa
        cmp (lowtr),y
        bcc inlpn1
bserr7: jmp bserr
omerr1: jmp omerr
inlpn2: iny
inlpn1: lda curtol+1            ; DON'T MULTIPLY IF CURTOL=0.
        ora curtol
        clc                     ; PREPARE TO GET INDICE BACK.
        beq addind              ; GET HIGH PART OF INDICE BACK.
        jsr umult               ; MULTIPLY [CURTOL] BY [LOWTR,Y,Y+1].
        txa
        adc indice              ; ADD IN [INDICE].
        tax
        tya
        ldy index1
addind: adc indice+1
        stx curtol
        dec count               ; ANY MORE?
        bne inlpnm              ; YES.
        sta curtol+1            ; FIX ARRAY BUG ****
        ldx #5                  ; THIS CODE ONLY WORKS FOR INTPRC=1
        lda varnam              ; IF ADDPRC=1.
        bpl notfl1
        dex
notfl1: lda varnam+1
        bpl stoml1
        dex
        dex
stoml1: stx addend
        lda #0
        jsr umultd              ; ON RTS, A&Y=HI . X=LO.
        txa
        adc arypnt
        sta varpnt
        tya
        adc arypnt+1
        sta varpnt+1
        tay
        lda varpnt
dimrts: rts                     ; RETURN TO CALLER.

; ----------------------------------------------------------------------
; INTEGER ARITHMETIC ROUTINES.
; ----------------------------------------------------------------------

; TWO BYTE UNSIGNED INTEGER MULTIPLY.
; THIS IS FOR MULTIPLY DIMENSIONED ARRAYS.
; [X,Y]=[X,A]=[CURTOL]*[LOWTR,Y,Y+1].
umult:  sty index
        lda (lowtr),y
        sta addend              ; LOW, THEN HIGH.
        dey
        lda (lowtr),y           ; PUT [LOWTR,Y,Y+1] IN FASTER MEMORY.
umultd: sta addend+1
        lda #16
        sta deccnt
        ldx #0                  ; CLR THE ACCS.
        ldy #0                  ; RESULT INITIALLY ZERO.
umultc: txa
        asl a                   ; MULTIPLY BY TWO.
        tax
        tya
        rol a
        tay
        bcs omerr1              ; TWO MUCH !
        asl curtol
        rol curtol+1
        bcc umlcnt              ; NOTHING IN THIS POSITION TO MULTIPLY.
        clc
        txa
        adc addend
        tax
        tya
        adc addend+1
        tay
        bcs omerr1              ; MAN, JUST TOO MUCH !
umlcnt: dec deccnt              ; DONE?
        bne umultc              ; KEEP IT UP.
umlrts: rts                     ; YES, ALL DONE.

; ----------------------------------------------------------------------
; FRE FUNCTION AND INTEGER TO FLOATING ROUTINES.
; ----------------------------------------------------------------------

fre:    lda valtyp
        beq nofref
        jsr frefac
nofref: jsr garba2
        sec
        lda fretop              ; WE WANT
        sbc strend              ; [FRETOP]-[STREND].
        tay
        lda fretop+1
        sbc strend+1

givayf: ldx #0
        stx valtyp
        stwd facho
        ldx #144                ; SET EXPONENT TO 2^16.
        jmp floats              ; TURN IT TO A FLOATING PNT #.

pos:    ldy trmpos              ; GET POSITION.
sngflt: lda #0
        beqa givayf             ; FLOAT IT.

; ----------------------------------------------------------------------
; SIMPLE-USER-DEFINED-FUNCTION CODE.
; ----------------------------------------------------------------------

;
; NOTE ONLY SINGLE ARGUMENTS ARE ALLOWED TO FUNCTIONS
; AND FUNCTIONS MUST BE OF THE SINGLE LINE FORM:
; DEF FNA(X)=X^2+X-2
; NO STRINGS CAN BE INVOLVED WITH THESE FUNCTIONS.
;
; IDEA: CREATE A SIMPLE VARIABLE ENTRY
; WHOSE FIRST CHARACTER HAS THE 200 BIT SET.
; THE VALUE WILL BE:
;
; A TEXT PNTR TO THE FORMULA.
; A PNTR TO THE ARGUMENT VARIABLE.
;
; FUNCTION NAMES CAN BE LIKE "FNA4".
;
;
; SUBROUTINE TO SEE IF WE ARE IN DIRECT MODE.
; AND COMPLAIN IF SO.
;
errdir: ldx curlin+1            ; DIR MODE HAS [CURLIN]=0,255
        inx                     ; SO NOW, IS RESULT ZERO?
        bne dimrts              ; YES.
        ldx #ERRID              ; INPUT DIRECT ERROR CODE.
        skip2
errguf: ldx #ERRUF              ; USER DEFINED FUNCTION NEVER DEFINED
errgo1: jmp error

def:    jsr getfnm              ; GET A PNTR TO THE FUNCTION.
        jsr errdir
        jsr chkopn              ; MUST HAVE "(".
        lda #128
        sta subflg              ; PROHIBIT SUBSCRIPTED VARIABLES.
        jsr ptrget              ; GET PNTR TO ARGUMENT.
        jsr chknum              ; IS IT A NUMBER?
        jsr chkcls              ; MUST HAVE ")"
        synchk EQULTK           ; MUST HAVE "=".
        pha                     ; PUT CRAZY BYTE ON.
        pshwd varpnt
        pshwd txtptr
        jsr data
        jmp deffin
;
; SUBROUTINE TO GET A PNTR TO A FUNCTION NAME.
;
getfnm: synchk FNTK             ; MUST START WITH FN.
        ora #128                ; PUT FUNCTION BIT ON.
        sta subflg
        jsr ptrgt2              ; GET POINTER TO FUNCTION OR CREATE ANEW.
        stwd defpnt
        jmp chknum              ; MAKE SURE IT'S NOT A STRING AND RETURN.

fndoer: jsr getfnm              ; GET THE FUNCTION'S NAME.
        pshwd defpnt
        jsr parchk              ; EVALUATE PARAMETER.
        jsr chknum
        pulwd defpnt
        ldy #2
        lda (defpnt),y          ; GET POINTER TO VARIABLE.
        sta varpnt              ; SAVE VARIABLE POINTER.
        tax
        iny
        lda (defpnt),y
        beq errguf
        sta varpnt+1
        iny                     ; SINCE DEF USES ONLY 4.
defstf: lda (varpnt),y
        pha                     ; PUSH IT ALL ON STACK.
        dey                     ; SINCE WE ARE RECURSING MAYBE.
        bpl defstf
        ldy varpnt+1
        jsr movmf               ; PUT CURRENT FAC INTO OUR ARG VARIABLE.
        pshwd txtptr            ; SAVE TEXT POINTER.
        lda (defpnt),y          ; PNTR TO FUNCTION.
        sta txtptr
        iny
        lda (defpnt),y
        sta txtptr+1
        pshwd varpnt            ; SAVE VARIABLE POINTER.
        jsr frmnum              ; EVALUATE FORMULA AND CHECK NUMERIC.
        pulwd defpnt
        jsr chrgot
        jne snerr               ; IT DIDN'T TERMINATE. HUH?
        pulwd txtptr            ; RESTORE TEXT PNTR.
deffin: ldy #0
        pla                     ; GET OLD ARG VALUE OFF STACK
        sta (defpnt),y          ; AND PUT IT BACK IN VARIABLE.
        pla
        iny
        sta (defpnt),y
        pla
        iny
        sta (defpnt),y
        pla
        iny
        sta (defpnt),y
        pla
        iny
        sta (defpnt),y
defrts: rts
