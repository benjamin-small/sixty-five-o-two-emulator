; ----------------------------------------------------------------------
; STRING FUNCTIONS.
; ----------------------------------------------------------------------

;
; THE STR$ FUNCTION TAKES A NUMBER AND GIVES A STRING
; WITH THE CHARACTERS THE OUTPUT OF THE NUMBER
; WOULD HAVE GIVEN.
;
str:    jsr chknum              ; ARG HAS TO BE NUMERIC.
        ldy #0
        jsr foutc               ; DO ITS OUTPUT.
        pla
        pla
timstr: ldwdi lofbuf
        beqa strlit             ; SCAN IT AND TURN IT INTO A STRING.
;
; "STRINI" GET STRING SPACE FOR THE CREATION OF A STRING AND
; CREATES A DESCRIPTOR FOR IT IN "DSCTMP".
;
strini: ldxy facmo              ; GET FACMO TO STORE IN DSCPNT.
        stxy dscpnt             ; RETAIN THE DESCRIPTOR POINTER.
strspa: jsr getspa              ; GET STRING SPACE.
        stxy dsctmp+1           ; SAVE LOCATION.
        sta dsctmp              ; SAVE LENGTH.
        rts                     ; ALL DONE.
;
; "STRLT2" TAKES THE STRING LITERAL WHOSE FIRST CHARACTER
; IS POINTED TO BY [Y,A] AND BUILDS A DESCRIPTOR FOR IT.
; THE DESCRIPTOR IS INITIALLY BUILT IN "DSCTMP", BUT "PUTNEW"
; TRANSFERS IT INTO A TEMPORARY AND LEAVES A POINTER
; AT THE TEMPORARY IN FACMO&LO. THE CHARACTERS OTHER THAN
; ZERO THAT TERMINATE THE STRING SHOULD BE SET UP IN "CHARAC"
; AND "ENDCHR". IF THE TERMINATOR IS A QUOTE, THE QUOTE IS SKIPPED
; OVER. LEADING QUOTES SHOULD BE SKIPPED BEFORE JSR. ON RETURN
; THE CHARACTER AFTER THE STRING LITERAL IS POINTED TO
; BY [STRNG2].
;
strlit: ldx #34                 ; ASSUME STRING ENDS ON QUOTE.
        stx charac
        stx endchr
strlt2: stwd strng1             ; SAVE POINTER TO STRING.
        stwd dsctmp+1           ; IN CASE NO STRCPY.
        ldy #255                ; INITIALIZE CHARACTER COUNT.
strget: iny
        lda (strng1),y          ; GET CHARACTER.
        beq strfi1              ; IF ZERO.
        cmp charac              ; THIS TERMINATOR?
        beq strfin              ; YES.
        cmp endchr
        bne strget              ; LOOK FURTHER.
strfin: cmp #34                 ; QUOTE?
        beq strfi2
strfi1: clc                     ; NO, BACK UP.
strfi2: sty dsctmp              ; RETAIN COUNT.
        tya
        adc strng1              ; WISHING TO SET [TXTPTR].
        sta strng2
        ldx strng1+1
        bcc strst2
        inx
strst2: stx strng2+1
        lda strng1+1            ; IF PAGE 0, COPY SINCE IT IS EITHER
                                ; A STRING CONSTANT IN BUF OR A STR$
                                ; RESULT IN LOFBUF
        beq strcp
        cmp #BUFPAG
        bne putnew
strcp:  tya
        jsr strini
        ldxy strng1
        jsr movstr              ; MOVE STRING.
;
; SOME STRING FUNCTION IS RETURNING A RESULT IN DSCTMP.
; SETUP A TEMP DESCRIPTOR WITH DSCTMP IN IT.
; PUT A POINTER TO THE DESCRIPTOR IN FACMO&LO AND FLAG THE
; RESULT AS TYPE STRING.
;
putnew: ldx temppt              ; POINTER TO FIRST FREE TEMP.
        cpx #tempst+STRSIZ*NUMTMP
        bne putnw1
        ldx #ERRST              ; STRING TEMPORARY ERROR.
errgo2: jmp error               ; GO TELL HIM.
putnw1: lda dsctmp
        sta 0,x
        lda dsctmp+1
        sta 1,x
        lda dsctmp+2
        sta 2,x
        ldy #0
        stxy facmo
        sty facov
        dey
        sty valtyp              ; TYPE IS "STRING".
        stx lastpt              ; SET POINTER TO LAST-USED TEMP.
        inx
        inx
        inx                     ; POINT FURTHER.
        stx temppt              ; SAVE POINTER TO NEXT TEMP IF ANY.
        rts                     ; ALL DONE.

;
; GETSPA - GET SPACE FOR CHARACTER STRING.
; MAY FORCE GARBAGE COLLECTION.
;
; # OF CHARACTERS (BYTES) IN ACCA.
; RETURNS WITH POINTER IN [Y,X]. OTHERWISE (IF CAN'T GET
; SPACE) BLOWS OFF TO "OUT OF STRING SPACE" TYPE ERROR.
; ALSO PRESERVES [ACCA] AND SETS [FRESPC]=[Y,X]=PNTR AT SPACE.
;
getspa: lsr garbfl              ; SIGNAL NO GARBAGE COLLECTION YET.
tryag2: pha                     ; SAVE FOR LATER.
        eor #255
        sec                     ; ADD ONE TO COMPLETE NEGATION.
        adc fretop
        ldy fretop+1
        bcs tryag3
        dey
tryag3: cpy strend+1            ; COMPARE HIGH ORDERS.
        bcc garbag              ; MAKE ROOM FOR MORE.
        bne strfre              ; SAVE NEW FRETOP.
        cmp strend              ; COMPARE LOW ORDERS.
        bcc garbag              ; CLEAN UP.
strfre: stwd fretop             ; SAVE NEW [FRETOP].
        stwd frespc             ; PUT IT THERE OLD MAN.
        tax                     ; PRESERVE A IN X.
        pla                     ; GET COUNT BACK IN ACCA.
        rts                     ; ALL DONE.
garbag: ldx #ERROM              ; "OUT OF STRING SPACE"
        lda garbfl
        bmi errgo2
        jsr garba2
        lda #128
        sta garbfl
        pla                     ; GET BACK STRING LENGTH.
        bne tryag2              ; ALWAYS BRANCHES.
garba2:                         ; START FROM TOP DOWN.
        ldx memsiz
        lda memsiz+1
fndvar: stx fretop              ; LIKE SO.
        sta fretop+1
        ldy #0
        sty grbpnt+1
        sty grbpnt              ; BOTH BYTES SET TO ZERO (FIX BUG)
        ldwx strend
        stwx grbtop
        ldwxi tempst
        stwx index1
tvar:   cmp temppt              ; DONE WITH TEMPS?
        beq svars               ; YEP.
        jsr dvar
        beq tvar                ; LOOP.
svars:  lda #6+ADDPRC
        sta four6
        ldwx vartab             ; GET START OF SIMPLE VARIABLES.
        stwx index1
svar:   cpx arytab+1            ; DONE WITH SIMPLE VARIABLES?
        bne svargo              ; NO.
        cmp arytab
        beq aryvar              ; YEP.
svargo: jsr dvars               ; DO IT , AGAIN.
        beq svar                ; LOOP.
aryvar: stwx arypnt             ; SAVE FOR ADDITION.
        lda #STRSIZ
        sta four6
aryva2: ldwx arypnt             ; GET THE POINTER TO VARIABLE.
aryva3: cpx strend+1            ; DONE WITH ARRAYS?
        bne aryvgo              ; NO.
        cmp strend
        jeq grbpas              ; YES, GO FINISH UP.
aryvgo: stwx index1
        ldy #1-ADDPRC
        lda (index1),y
        tax
        iny
        lda (index1),y
        php
        iny
        lda (index1),y
        adc arypnt
        sta arypnt              ; FORM POINTER TO NEXT ARRAY VAR.
        iny
        lda (index1),y
        adc arypnt+1
        sta arypnt+1
        plp
        bpl aryva2
        txa
        bmi aryva2
        iny
        lda (index1),y
        ldy #0                  ; RESET INDEX Y.
        asl a
        adc #5                  ; CARRY IS OFF AND OFF AFTER ADD.
        adc index1
        sta index1
        bcc aryget
        inc index1+1
aryget: ldx index1+1
arystr: cpx arypnt+1            ; END OF THE ARRAY?
        bne gogo
        cmp arypnt
        beq aryva3              ; YES.
gogo:   jsr dvar
        beq arystr              ; CYCLE.
dvars:  lda (index1),y
        bmi dvarts
        iny
        lda (index1),y
        bpl dvarts
        iny
dvar:   lda (index1),y          ; IS LENGTH=0?
        beq dvarts              ; YES, RETURN.
        iny
        lda (index1),y          ; GET LOW(ADR).
        tax
        iny
        lda (index1),y
        cmp fretop+1            ; COMPARE HIGHS.
        bcc dvar2               ; IF THIS STRING'S PNTR .GE. [FRETOP]
        bne dvarts              ; NO NEED TO MESS WITH IT FURTHER.
        cpx fretop              ; COMPARE LOWS.
        bcs dvarts
dvar2:  cmp grbtop+1
        bcc dvarts              ; IF THIS STRING IS BELOW PREVIOUS,
                                ; FORGET IT.
        bne dvar3
        cpx grbtop              ; COMPARE LOW ORDERS.
        bcc dvarts              ; [X,A] .LE. [GRBTOP].
dvar3:  stx grbtop
        sta grbtop+1
        ldwx index1
        stwx grbpnt
        lda four6
        sta size
dvarts: lda four6
        clc
        adc index1
        sta index1
        bcc grbrts
        inc index1+1
grbrts: ldx index1+1
        ldy #0
        rts                     ; DONE.
;
; HERE WHEN MADE ONE COMPLETE PASS THROUGH STRING VARIABLES.
;
grbpas: lda grbpnt+1            ; VARIABLE POINTER.
        ora grbpnt
        beq grbrts              ; ALL DONE.
        lda size
        and #4                  ; LEAVES C OFF.
        lsr a
        tay
        sta size
        lda (grbpnt),y
                                ; NOTE: GRBTOP=LOWTR SO NO NEED TO SET LOWTR.
        adc lowtr
        sta hightr
        lda lowtr+1
        adc #0
        sta hightr+1
        ldwx fretop
        stwx highds             ; WHERE IT ALL GOES.
        jsr bltuc
        ldy size
        iny
        lda highds              ; GET POSITION OF START OF RESULT.
        sta (grbpnt),y
        tax
        inc highds+1
        lda highds+1
        iny
        sta (grbpnt),y          ; CHANGE ADDR OF STRING IN VAR.
        jmp fndvar              ; GO TO FNDVAR WITH SOMETHING FOR
                                ; [FRETOP].
;
; THE FOLLOWING ROUTINE CONCATENATES TWO STRINGS.
; THE FAC CONTAINS THE FIRST ONE AT THIS POINT.
; [TXTPTR] POINTS TO THE + SIGN.
;
cat:    lda faclo               ; PSH HIGH ORDER ONTO STACK.
        pha
        lda facmo               ; AND THE LOW.
        pha
        jsr eval                ; CAN COME BACK HERE SINCE
                                ; OPERATOR IS KNOWN.
        jsr chkstr              ; RESULT MUST BE STRING.
        pla
        sta strng1              ; GET HIGH ORDER OF OLD DESC.
        pla
        sta strng1+1
        ldy #0
        lda (strng1),y          ; GET LENGTH OF OLD STRING.
        clc
        adc (facmo),y
        bcc sizeok              ; RESULT IS LESS THAN 256.
        ldx #ERRLS              ; ERROR "LONG STRING".
        jmp error
sizeok: jsr strini              ; INITIALIZE STRING.
        jsr movins              ; MOVE IT.
        ldwd dscpnt             ; GET POINTER TO SECOND.
        jsr fretmp              ; FREE IT.
        jsr movdo
        ldwd strng1
        jsr fretmp
        jsr putnew
        jmp tstop               ; "CAT" REENTERS FORM EVAL AT TSTOP.

movins: ldy #0                  ; GET ADDR OF STRING.
        lda (strng1),y
        pha
        iny
        lda (strng1),y
        tax
        iny
        lda (strng1),y
        tay
        pla
movstr: stxy index
movdo:  tay
        beq mvdone
        pha
movlp:  dey
        lda (index),y
        sta (frespc),y
qmove:  tya
        bne movlp
        pla
mvdone: clc
        adc frespc
        sta frespc
        bcc mvstrt
        inc frespc+1
mvstrt: rts
;
; "FRETMP" IS PASSED A STRING DESCRIPTOR PNTR IN [Y,A].
; A CHECK IS MADE TO SEE IF THE STRING DESCRIPTOR POINTS TO THE LAST
; TEMPORARY DESCRIPTOR ALLOCATED BY PUTNEW.
; IF SO, THE TEMPORARY IS FREED UP BY THE UPDATING OF [TEMPPT].
; IF A TEMP IS FREED UP, A FURTHER CHECK SEES IF THE STRING DATA THAT
; THAT STRING TEMP PNT'D TO IS THE LOWEST PART OF STRING SPACE IN USE.
; IF SO, [FRETOP] IS UPDATED TO REFLECT THE FACT THE FACT THAT THE SPACE
; IS NO LONGER IN USE.
; THE ADDR OF THE ACTUAL STRING IS RETURNED IN [Y,X] AND
; ITS LENGTH IN ACCA.
;
frestr: jsr chkstr              ; MAKE SURE ITS A STRING.
frefac: ldwd facmo              ; FREE UP STR PNT'D TO BY FAC.
fretmp: stwd index              ; GET LENGTH FOR LATER.
        jsr fretms              ; FREE UP THE TEMPORARY DESC.
        php                     ; SAVE CODES.
        ldy #0                  ; PREP TO GET STUFF.
        lda (index),y           ; GET COUNT AND
        pha                     ; SAVE IT.
        iny
        lda (index),y
        tax                     ; SAVE LOW ORDER.
        iny
        lda (index),y
        tay                     ; SAVE HIGH ORDER.
        pla
        plp                     ; RETURN STATUS.
        bne fretrt
        cpy fretop+1            ; STRING IS LAST ONE IN?
        bne fretrt
        cpx fretop
        bne fretrt
        pha
        clc
        adc fretop
        sta fretop
        bcc frepla
        inc fretop+1
frepla: pla                     ; GET COUNT BACK.
fretrt: stxy index              ; SAVE FOR LATER USE.
        rts
fretms: cpy lastpt+1            ; LAST ENTRY TO TEMP?
        bne frerts
        cmp lastpt
        bne frerts
        sta temppt
        sbc #STRSIZ             ; POINT TO LAST ONE.
        sta lastpt              ; UPDATE TEMP PNTR.
        ldy #0                  ; ALSO CLEARS ZFLG SO WE DO REST OF FRETMP.
frerts: rts                     ; ALL DONE.
;
; CHR$(#) CREATES A STRING WHICH CONTAINS AS ITS ONLY
; CHARACTER THE ASCII EQUIVALENT OF THE INTEGER ARGUMENT (#)
; WHICH MUST BE .LT. 255.
;
chr:    jsr conint              ; GET INTEGER IN RANGE.
        txa
        pha
        lda #1                  ; ONE-CHARACTER STRING.
        jsr strspa              ; GET SPACE FOR STRING.
        pla
        ldy #0
        sta (dsctmp+1),y
        pla                     ; GET RID OF "CHKNUM" RETURN ADDR.
        pla
rlzret: jmp putnew              ; SETUP FAC TO POINT TO DESC.
;
; THE FOLLOWING IS THE LEFT$($,#) FUNCTION.
; IT TAKES THE LEFTMOST # CHARACTERS OF THE STRING.
; IF # .GT. THE LEN OF THE STRING, IT RETURNS THE WHOLE STRING.
;
left:   jsr pream               ; TEST PARAMETERS.
        cmp (dscpnt),y
        tya
rleft:  bcc rleft1
        lda (dscpnt),y
        tax                     ; PUT LENGTH INTO X.
        tya                     ; ZERO A, THE OFFSET.
rleft1: pha                     ; SAVE OFFSET.
rleft2: txa
rleft3: pha                     ; SAVE LENGTH.
        jsr strspa              ; GET SPACE.
        ldwd dscpnt
        jsr fretmp
        pla
        tay
        pla
        clc
        adc index               ; COMPUTE WHERE TO COPY.
        sta index
        bcc pulmor
        inc index+1
pulmor: tya
        jsr movdo               ; GO MOVE IT.
        jmp putnew
right:  jsr pream
        clc                     ; [LENGTH DES'D]-[LENGTH]-1.
        sbc (dscpnt),y
        eor #255                ; NEGATE.
        jmp rleft
;
; MID ($,#) RETURNS STRING WITH CHARS FROM # POSITION
; ONWARD. IF # .GT. LEN ($) THEN RETURN NULL STRING.
; MID ($,#,#) RETURNS STRING WITH CHARACTERS FROM
; # POSITION FOR #2 CHARACTERS. IF #2 GOES PAST END OF STRING
; RETURN AS MUCH AS POSSIBLE.
;
mid:    lda #255                ; DEFAULT.
        sta faclo               ; SAVE FOR LATER COMPARE.
        jsr chrgot              ; GET CURRENT CHARACTER.
        cmp #41                 ; IS IT A RIGHT PAREN )?
        beq mid2                ; NO THIRD PARAM.
        jsr chkcom              ; MUST HAVE COMMA.
        jsr getbyt              ; GET THE LENGTH INTO "FACLO".
mid2:   jsr pream               ; CHECK IT OUT.
        beq gofuc               ; THERE IS NO POSTION 0
        dex                     ; COMPUTE OFFSET.
        txa
        pha                     ; PRSERVE AWHILE.
        clc
        ldx #0
        sbc (dscpnt),y          ; GET LENGTH OF WHAT'S LEFT.
        bcs rleft2              ; GIVE NULL STRING.
        eor #255                ; IN SUB C WAS 0 SO JUST COMPLEMENT.
        cmp faclo               ; GREATER THAN WHAT'S DESIRED?
        bcc rleft3              ; NO, COPY THAT MUCH.
        lda faclo               ; GET LENGTH OF WHAT'S DESIRED.
        bcs rleft3              ; COPY IT.

;
; USED BY RIGHT$, LEFT$, MID$ FOR PARAMETER CHECKING AND SETUP.
;
pream:  jsr chkcls              ; PARAM LIST SHOULD END.
        pla                     ; GET THE RETURN ADDRESS INTO
        tay                     ; [JMPER+1,Y]
        pla
        sta jmper+1
        pla                     ; GET RID OF FINGO'S JSR RET ADDR.
        pla
        pla                     ; GET LENGTH.
        tax
        pulwd dscpnt
        lda jmper+1             ; PUT RETURN ADDRESS BACK ON
        pha
        tya
        pha
        ldy #0
        txa
        rts
;
; THE FUNCTION LEN($) RETURNS THE LENGTH OF THE STRING
; PASSED AS AN ARGUMENT.
;
len:    jsr len1
        jmp sngflt
len1:   jsr frestr              ; FREE UP STRING.
        ldx #0
        stx valtyp              ; FORCE NUMERIC.
        tay                     ; SET CODES ON LENGTH.
        rts                     ; DONE.
;
; THE FOLLOWING IS THE ASC($) FUNCTION. IT RETURNS
; AN INTEGER WHICH IS THE DECIMAL ASCII EQUIVALENT.
;
asc:    jsr len1
        beq gofuc               ; NULL STRING, BAD ARG.
        ldy #0
        lda (index1),y          ; GET CHARACTER.
        tay
        jmp sngflt
gofuc:  jmp fcerr               ; YES.

gtbytc: jsr chrget
getbyt: jsr frmnum              ; READ FORMULA INTO FAC.
conint: jsr posint              ; CONVERT THE FAC TO A SINGLE BYTE INT.
        ldx facmo
        bne gofuc               ; RESULT MUST BE .LE. 255.
        ldx faclo
chrgo2: jmp chrgot              ; SET CONDITION CODES ON TERMINATOR.
;
; THE "VAL" FUNCTION TAKES A STRING AND TURNS IT INTO
; A NUMBER BY INTERPRETING THE ASCII DIGITS ETCQ
; EXCEPT FOR THE PROBLEM THAT A TERMINATOR MUST BE SUPPLIED
; BY REPLACING THE CHARACTER BEYOND THE STRING, VAL IS MERELY
; A CALL TO FLOATING POINT INPUT ("FIN").
;
val:    jsr len1                ; DO SETUP. SET RESULT=NUMERIC.
        jeq zerofc              ; ZERO THE FAC ON A NULL STRING
        ldxy txtptr
        stxy strng2             ; SAVE FOR LATER.
        ldx index1
        stx txtptr
        clc
        adc index1
        sta index2
        ldx index1+1
        stx txtptr+1
        bcc val2                ; NO CARRY, NO INC.
        inx
val2:   stx index2+1
        ldy #0
        lda (index2),y          ; PRESERVE CHARACTER.
        sta val_saved           ; C64: was on the stack, and lost if FIN gave up
        sec
        ror val_open
        lda #0                  ; SET A TERMINATOR.
        sta (index2),y
        jsr chrgot              ; GET CHARACTER PNT'D TO AND SET FLAGS.
        jsr fin
        jsr end_val             ; STUFF IT BACK.
st2txt: ldxy strng2
        stxy txtptr
valrts: rts                     ; ALL DONE WITH STRINGS.
