; ----------------------------------------------------------------------
; THE "LIST" COMMAND.
; ----------------------------------------------------------------------

list:   bcc golst               ; IT IS A DIGIT.
        beq golst               ; IT IS A TERMINATOR.
        cmp #MINUTK             ; DASH PRECEDING?
        bne stkrts              ; NO, SO SYNTAX ERROR.
golst:  jsr linget              ; GET LINE NUMBER INTO NUMLIN.
        jsr fndlin              ; FIND LINE .GE. [NUMLIN].
        jsr chrgot              ; GET LAST CHARACTER.
        beq lstend              ; IF END OF LINE, # IS THE END.
        cmp #MINUTK             ; DASH?
        bne flnrts              ; IF NOT, SYNTAX ERROR.
        jsr chrget              ; GET NEXT CHAR.
        jsr linget              ; GET END #.
        bne flnrts              ; IF NOT TERMINATOR, ERROR.
lstend: pla
        pla                     ; GET RID OF "NEWSTT" RTS ADDR.
        lda linnum              ; SEE IF IT WAS EXISTENT.
        ora linnum+1
        bne list4               ; IT WAS TYPED.
        lda #255
        sta linnum
        sta linnum+1            ; MAKE IT HUGE.
list4:  ldy #1
        sty dores
        lda (lowtr),y           ; IS LINK ZERO?
        beq grody               ; YES, GO TO READY.
        jsr iscntc              ; LISTEN FOR CONT-C.
        jsr crdo                ; PRINT CRLF TO START WITH.
        iny
        lda (lowtr),y
        tax
        iny
        lda (lowtr),y           ; GET LINE NUMBER.
        cmp linnum+1            ; SEE IF BEYOND LAST.
        bne tstdun              ; GO DETERMINE RELATION.
        cpx linnum              ; WAS EQUAL SO TEST LOW ORDER.
        beq typlin              ; EQUAL, SO LIST IT.
tstdun: bcs grody               ; IF LINE IS GR THAN LAST, THEN DUNE.
typlin: sty lstpnt
        jsr linprt              ; PRINT AS INT WITHOUT LEADING SPACE.
        lda #' '                ; ALWAYS PRINT SPACE AFTER NUMBER.
prit4:  ldy lstpnt              ; GET POINTER TO LINE BACK.
        and #127
ploop:  jsr outdo               ; PRINT CHAR.
        cmp #34
        bne ploop1
        com dores               ; IF QUOTE, COMPLEMENT FLAG.
ploop1: iny
        beq grody               ; IF WE HAVE PRINTED 256 CHARACTERS
                                ; THE PROGRAM MUST BE MISFORMATED IN
                                ; MEMORY DUE TO A BAD LOAD OR BAD
                                ; HARDWARE. LET THE GUY RECOVER
        lda (lowtr),y           ; GET NEXT CHAR. IS IT ZERO?
        bne qplop               ; YES. END OF LINE.
        tay
        lda (lowtr),y
        tax
        iny
        lda (lowtr),y
        stx lowtr
        sta lowtr+1
        bne list4               ; BRANCH IF SOMETHING TO LIST.
grody:  jmp ready
                                ; IS IT A TOKEN?
qplop:  bpl ploop               ; NO, HEAD FOR PRINTER.
        cmp #PI_KEY             ; C64: in comments, it is stored as it was typed
        beq ploop
        cmp #PI
        bne :+
        lda #PI_KEY             ; C64: was printed as it is
        bne ploop               ; Always
:       bit dores               ; INSIDE QUOTE MARKS?
        bmi ploop               ; YES, JUST TYPE THE CHARACTER.
        sec
        sbc #127                ; GET RID OF SIGN BIT AND ADD 1.
        tax                     ; MAKE IT A COUNTER.
        sty lstpnt              ; SAVE POINTER TO LINE.
        ldy #255                ; LOOK AT RES'D WORD LIST.
resrch: dex                     ; IS THIS THE RES'D WORD?
        beq prit3               ; YES, GO TOSS IT UP..
rescr1: iny
        lda reslst,y            ; END OF ENTRY?
        bpl rescr1              ; NO, CONTINUE PASSING.
        bmi resrch
prit3:  iny
        lda reslst,y
        bmi prit4               ; END OF RESERVED WORD.
        jsr outdo               ; PRINT IT.
        bne prit3               ; END OF ENTRY? NO, TYPE REST.

; ----------------------------------------------------------------------
; THE "FOR" STATEMENT.
; ----------------------------------------------------------------------

;
; A "FOR" ENTRY ON THE STACK HAS THE FOLLOWING FORMAT:
;
; LOW ADDRESS
; TOKEN (FORTK) 1 BYTE
; A POINTER TO THE LOOP VARIABLE 2 BYTES
; THE STEP 4+ADDPRC BYTES
; A BYTE REFLECTING THE SIGN OF THE INCREMENT 1 BYTE
; THE UPPER VALUE 4+ADDPRC BYTES
; THE LINE NUMBER OF THE "FOR" STATEMENT 2 BYTES
; A TEXT POINTER INTO THE "FOR" STATEMENT 2 BYTES
; HIGH ADDRESS
;
; TOTAL 16+2*ADDPRC BYTES.
;

for:    lda #128                ; DON'T RECOGNIZE
        sta subflg              ; SUBSCRIPTED VARIABLES.
        jsr let                 ; READ THE VARIABLE AND ASSIGN IT
                                ; THE CORRECT INITIAL VALUE AND STORE
                                ; A POINTER TO THE VARIABLE IN VARPNT.
        jsr fndfor              ; PNTR IS IN VARPNT, AND FORPNT.
        bne notol               ; IF NO MATCH, DON'T ELIMINATE ANYTHING.
        txa                     ; MAKE IT ARITHMETICAL.
        adc #FORSIZ-3           ; ELIMINATE ALMOST ALL.
        tax                     ; NOTE C=1, THEN PLA, PLA.
        txs                     ; MANIFEST.
notol:  pla                     ; GET RID OF NEWSTT RETURN ADDRESS
        pla                     ; IN CASE THIS IS A TOTALLY NEW ENTRY.
        lda #8+ADDPRC
        jsr getstk              ; MAKE SURE 16 BYTES ARE AVAILABLE.
        jsr datan               ; GET A COUNT IN [Y] OF THE NUMBER OF
                                ; CHACRACTERS LEFT IN THE "FOR" STATEMENT
                                ; [TXTPTR] IS UNAFFECTED.
        clc                     ; PREP TO ADD.
        tya                     ; SAVE IT FOR PUSHING.
        adc txtptr
        pha
        lda txtptr+1
        adc #0
        pha
        pshwd curlin            ; PUT LINE NUMBER ON STACK.
        synchk TOTK             ; "TO" IS NECESSARY.
        jsr chknum              ; VALUE MUST BE A NUMBER.
        jsr frmnum              ; GET UPPER VALUE INTO FAC.
        lda facsgn              ; PACK FAC.
        ora #127
        and facho
        sta facho               ; SET PACKED SIGN BIT.
        ldwdi ldfone
        stwd index1
        jmp forpsh              ; PUT FAC ONTO STACK, PACKED.
ldfone: ldwdi fone              ; PUT 1.0 INTO FAC.
        jsr movfm
        jsr chrgot
        cmp #STEPTK             ; A STEP IS GIVEN?
        bne oneon               ; NO. ASSUME 1.0.
        jsr chrget              ; YES. ADVANCE POINTER.
        jsr frmnum              ; READ THE STEP.
oneon:  jsr sign                ; GET SIGN IN ACCA.
        jsr pushf               ; PUSH FAC ONTO STACK (THRU A).
        pshwd forpnt            ; PUT PNTR TO VARIABLE ON STACK.
nxtcon: lda #FORTK              ; PUT A FORTK ONTO STACK.
        pha
; BNEA NEWSTT ;SIMULATE BNE TO NEWSTT. JUST FALL IN.

; ----------------------------------------------------------------------
; NEW STATEMENT FETCHER.
; ----------------------------------------------------------------------

;
; BACK HERE FOR NEW STATEMENT. CHARACTER POINTED TO BY TXTPTR
; IS ":" OR END-OF-LINE. THE ADDRESS OF THIS LOC IS LEFT
; ON THE STACK WHEN A STATEMENT IS EXECUTED SO THAT
; IT CAN MERELY DO A RTS WHEN IT IS DONE.
;
newstt: jsr iscntc              ; LISTEN FOR CONTROL-C.
        ldwd txtptr             ; LOOK AT CURRENT CHARACTER.
        cpy #BUFPAG             ; SEE IF IT WAS DIRECT BY CHECK FOR BUF'S PAGE NUMBER
        beq dircon
        stwd oldtxt             ; SAVE IN CASE OF RESTART BY INPUT.
dircon: ldy #0
        lda (txtptr),y
        bne morsts              ; NOT NULL -- CHECK WHAT IT IS
        ldy #2                  ; LOOK AT LINK.
        lda (txtptr),y          ; IS LINK 0?
        clc                     ; CLEAR CARRY FOR ENDCON AND MATH THAT FOLLOWS
        jeq endcon              ; YES - RAN OFF THE END.
        iny                     ; PUT LINE NUMBER IN CURLIN.
        lda (txtptr),y
        sta curlin
        iny
        lda (txtptr),y
        sta curlin+1
        tya
        adc txtptr
        sta txtptr
        bcc gone
        inc txtptr+1
gone:   jsr chrget              ; GET THE STATEMENT TYPE.
        jsr gone3
        jmp newstt
gone3:  beq iscrts              ; IF TERMINATOR, TRY AGAIN.
                                ; NO NEED TO SET UP CARRY SINCE IT WILL
                                ; BE ON IF NON-NUMERIC AND NUMERICS
                                ; WILL CAUSE A SYNTAX ERROR LIKE THEY SHOULD
gone2:  sbc #ENDTK              ; " ON ... GOTO AND GOSUB" COME HERE.
        bcc glet
        cmp #SCRATK-ENDTK+1
        bcs snerrx              ; SOME RES'D WORD BUT NOT
                                ; A STATEMENT RES'D WORD.
        asl a                   ; MULTIPLY BY TWO.
        tay                     ; MAKE AN INDEX.
        lda stmdsp+1,y
        pha
        lda stmdsp,y
        pha                     ; PUT DISP ADDR ONTO STACK.
        jmp chrget
glet:   jmp let                 ; MUST BE A LET
morsts: cmp #':'
        beq gone                ; IF A ":" CONTINUE STATEMENT
snerr1: jmp snerr               ; NEITHER 0 OR ":" SO SYNTAX ERROR
snerrx: cmp #GOTK-ENDTK
        bne snerr1
        jsr chrget              ; READ IN THE CHARACTER AFTER "GO "
        synchk TOTK
        jmp goto

; ----------------------------------------------------------------------
; RESTORE,STOP,END,CONTINUE,NULL,CLEAR.
; ----------------------------------------------------------------------

restor: sec
        lda txttab
        sbc #1
        ldy txttab+1
        bcs resfin
        dey
resfin: stwd datptr             ; READ FINISHES COME TO "RESFIN".
iscrts: rts

; C64: the PET's own routine for the STOP key came here itself. The C64's says
; whether it is down, with [Z]. The [C] it leaves could be either.
iscntc: jsr cqstop
        sec
stop:   bcs stopc               ; MAKE [C] NONZERO AS A FLAG.
end:    clc
stopc:  bne contrt              ; RETURN IF NOT CONT-C OR
                                ; IF NO TERMINATOR FOR STOP OR END.
                                ; [C]=0 SO WILL NOT PRINT "BREAK".
        ldwd txtptr
        ldx curlin+1
        inx
        beq diris
        stwd oldtxt
stpend: ldwd curlin
        stwd oldlin
diris:  pla                     ; POP OFF NEWSTT ADDR.
        pla
endcon: ldwdi brktxt
        ldx #0
        stx cntwfl
        bcc gordy               ; CARRY CLEAR SO DON'T PRINT "BREAK".
        jmp errfin
gordy:  jmp ready               ; TYPE "READY".

cont:   bne contrt              ; MAKE SURE THERE IS A TERMINATOR.
        ldx #ERRCN              ; CONTINUE ERROR.
        ldy oldtxt+1            ; A STORED TXTPTR OF ZERO IS SETUP
                                ; BY STKINI AND INDICATES THERE IS
                                ; NOTHING TO CONTINUE.
        jeq error               ; "STOP", "END", TYPING CRLF TO
                                ; "INPUT" AND  ^C SETUP OLDTXT.
        lda oldtxt
        stwd txtptr
        ldwd oldlin
        stwd curlin
contrt: rts                     ; RETURN TO CALLER.

; ----------------------------------------------------------------------
; LOAD AND SAVE SUBROUTINES.
; ----------------------------------------------------------------------

; ----------------------------------------------------------------------
; RUN,GOTO,GOSUB,RETURN.
; ----------------------------------------------------------------------

run:    jeq runc                ; IF NO LINE # ARGUMENT.
        jsr clearc              ; CLEAN UP -- RESET THE STACK.
        jmp runc2               ; MUST REPLACE RTS ADDR.
;
; A GOSUB ENTRY ON THE STACK HAS THE FOLLOWING FORMAT:
;
; LOW ADDRESS:
; THE GOSUTK ONE BYTE
; THE LINE NUMBER OF THE GOSUB STATEMENT TWO BYTES
; A POINTER INTO THE TEXT OF THE GOSUB TWO BYTES
;
; HIGH ADDRESS.
;
; TOTAL FIVE BYTES.
;
gosub:  lda #3
        jsr getstk              ; MAKE SURE THERE IS ROOM.
        pshwd txtptr            ; PUSH ON THE TEXT POINTER.
        pshwd curlin            ; PUSH ON THE CURRENT LINE NUMBER.
        lda #GOSUTK
        pha                     ; PUSH ON A GOSUB TOKEN.
runc2:  jsr chrgot              ; GET CHARACTER AND SET CODES FOR LINGET.
        jsr goto                ; USE RTS SCHEME TO "NEWSTT".
        jmp newstt

goto:   jsr linget              ; PICK UP THE LINE NUMBER IN "LINNUM".
        jsr remn                ; SKIP TO END OF LINE.
        lda curlin+1
        cmp linnum+1
        bcs luk4it
        tya
        sec
        adc txtptr
        ldx txtptr+1
        bcc lukall
        inx
        bcsa lukall             ; ALWAYS GOES.
luk4it: ldwx txttab
lukall: jsr fndlnc              ; [X,A] ARE ALL SET UP.
qfound: bcc userr               ; GOTO LINE IS NONEXISTANT.
        lda lowtr
        sbc #1
        sta txtptr
        lda lowtr+1
        sbc #0
        sta txtptr+1
gorts:  rts                     ; PROCESS THE STATEMENT.
;
; "RETURN" RESTORES THE LINE NUMBER AND TEXT PNTR FROM THE STACK
; AND ELIMINATES ALL THE "FOR" ENTRIES IN FRONT OF THE "GOSUB" ENTRY.
;
return: bne gorts               ; NO TERMINATOR=BLOW HIM UP.
        lda #255
        sta forpnt+1            ; MAKE SURE THE VARIABLE'S PNTR
                                ; NEVER GETS MATCHED.
        jsr fndfor              ; GO PAST ALL THE "FOR" ENTRIES.
        txs
        cmp #GOSUTK             ; RETURN WITHOUT GOSUB?
        beq retu1
        ldx #ERRRG
        skip2
userr:  ldx #ERRUS              ; NO MATCH SO "US" ERROR.
        jmp error               ; YES.
snerr2: jmp snerr
retu1:  pla                     ; REMOVE GOSUTK.
        pulwd curlin            ; GET LINE NUMBER "GOSUB" WAS FROM.
        pulwd txtptr            ; GET TEXT PNTR FROM "GOSUB".
data:   jsr datan               ; SKIP TO END OF STATEMENT,
                                ; SINCE WHEN "GOSUB" STUCK THE TEXT  PNTR
                                ; ONTO THE STACK, THE LINE NUMBER ARG
                                ; HADN'T BEEN READ YET.
addon:  tya
        clc
        adc txtptr
        sta txtptr
        bcc remrts
        inc txtptr+1
remrts: rts                     ; "NEWSTT" RTS ADDR IS STILL THERE.

datan:  ldx #':'                ; "DATA" TERMINATES ON ":" AND NULL.
        skip2
remn:   ldx #0                  ; THE ONLY TERMINATOR IS NULL.
        stx charac              ; PRESERVE IT.
        ldy #0                  ; THIS MAKES CHARAC=0 AFTER SWAP.
        sty endchr
exchqt: lda endchr
        ldx charac
        sta charac
        stx endchr
remer:  lda (txtptr),y
        beq remrts              ; NULL ALWAYS TERMINATES.
        cmp endchr              ; IS IT THE OTHER TERMINATOR?
        beq remrts              ; YES, IT'S FINISHED.
        iny                     ; PROGRESS TO NEXT CHARACTER.
        cmp #34                 ; IS IT A QUOTE?
        bne remer               ; NO, JUST CONTINUE.
        beqa exchqt             ; YES, TIME TO TRADE.

; ----------------------------------------------------------------------
; "IF ... THEN" CODE.
; ----------------------------------------------------------------------

if:     jsr frmevl              ; EVALUATE A FORMULA.
        jsr chrgot              ; GET CURRENT CHARACTER.
        cmp #GOTOTK             ; IS TERMINATING CHARACTER A GOTOTK?
        beq okgoto              ; YES.
        synchk THENTK           ; NO, IT MUST BE "THEN".
okgoto: lda facexp              ; 0=FALSE. ALL OTHERS TRUE.
        bne docond              ; TRUE !
rem:    jsr remn                ; SKIP REST OF STATEMENT.
        beqa addon              ; WILL ALWAYS BRANCH.
docond: jsr chrgot              ; TEST CURRENT CHARACTER.
        bcs doco                ; IF A NUMBER, GOTO IT.
        jmp goto
doco:   jmp gone3               ; INTERPRET NEW STATEMENT.

; ----------------------------------------------------------------------
; "ON ... GO TO ..." CODE.
; ----------------------------------------------------------------------

ongoto: jsr getbyt              ; GET VALUE IN FACLO.
        pha                     ; SAVE FOR LATER.
        cmp #GOSUTK             ; AN "ON ... GOSUB" PERHAPS?
        beq onglop              ; YES.
snerr3: cmp #GOTOTK             ; MUST BE "GOTOTK".
        bne snerr2
onglop: dec faclo
        bne onglp1              ; SKIP ANOTHER LINE NUMBER.
        pla                     ; GET DISPATCH CHARACTER.
        jmp gone2
onglp1: jsr chrget              ; ADVANCE AND SET CODES.
        jsr linget
        cmp #44                 ; IS IT A COMMA?
        beq onglop
        pla                     ; REMOVE STACK ENTRY (TOKEN).
ongrts: rts                     ; EITHER END-OF-LINE OR SYNTAX ERROR.

; ----------------------------------------------------------------------
; LINGET -- READ A LINE NUMBER INTO LINNUM
; ----------------------------------------------------------------------

;
; "LINGET" READS A LINE NUMBER FROM THE CURRENT TEXT POSITION.
;
; LINE NUMBERS RANGE FROM 0 TO 64000-1.
;
; THE ANSWER IS RETURNED IN "LINNUM".
; "TXTPTR" IS UPDATED TO POINT TO THE TERMINATING CHARCTER
; AND [A] = THE TERMINATING CHARACTER WITH CONDITION
; CODES SET UP TO REFLECT ITS VALUE.
;
linget: ldx #0
        stx linnum              ; INITIALIZE LINE NUMBER TO ZERO.
        stx linnum+1
morlin: bcs ongrts              ; IT IS NOT A DIGIT.
        sbc #'0'-1              ; -1 SINCE C=0.
        sta charac              ; SAVE CHARACTER.
        lda linnum+1
        sta index
        cmp #25                 ; LINE NUMBER WILL BE .LT. 64000?
        bcs snerr3
        lda linnum
        asl a                   ; MULTIPLY BY 10.
        rol index
        asl a
        rol index
        adc linnum
        sta linnum
        lda index
        adc linnum+1
        sta linnum+1
        asl linnum
        rol linnum+1
        lda linnum
        adc charac              ; ADD IN DIGIT.
        sta linnum
        bcc nxtlgc
        inc linnum+1
nxtlgc: jsr chrget
        jmp morlin

; ----------------------------------------------------------------------
; "LET" CODE.
; ----------------------------------------------------------------------

let:    jsr ptrget              ; GET PNTR TO VARIABLE INTO "VARPNT".
        stwd forpnt             ; PRESERVE POINTER.
        synchk EQULTK           ; "=" IS NECESSARY.
        lda intflg              ; SAVE FOR LATER.
        pha
        lda valtyp              ; RETAIN THE VARIABLE'S VALUE TYPE.
        pha
        jsr frmevl              ; GET VALUE OF FORMULA INTO "FAC".
        pla
        rol a                   ; CARRY SET FOR STRING, OFF FOR
                                ; NUMERIC.
        jsr chkval              ; MAKE SURE "VALTYP" MATCHES CARRY.
                                ; AND SET ZERO FLAG FOR NUMERIC.
        bne copstr              ; IF NUMERIC, COPY IT.
copnum: pla                     ; GET NUMBER TYPE.
qintgr: bpl copflt              ; STORE A FLTING NUMBER.
        jsr round               ; ROUND INTEGER.
        jsr ayint               ; MAKE 2-BYTE NUMBER.
        ldy #0
        lda facmo               ; GET HIGH.
        sta (forpnt),y          ; STORE IT.
        iny
        lda faclo               ; GET LOW.
        sta (forpnt),y
        rts
copflt: jmp movvf               ; PUT NUMBER @FORPNT.

copstr: pla                     ; IF STRING, NO INTFLG.
inpcom: ldy forpnt+1            ; TI$?
        cpy #>zero              ; ONLY TI$ CAN BE THIS ON ASSIG.
        bne getspt              ; WAS NOT TI$.
        jsr frefac              ; WE WONT NEEDIT.
        cmp #6                  ; LENGTH CORRECT?
        bne fcerr2
        ldy #0                  ; YES. DO SETUP.
        sty facexp              ; ZERO FAC TO START WITH.
        sty facsgn
timelp: sty fbufpt              ; SAVE POSOTION.
        jsr timnum              ; GET A DIGIT.
        jsr mul10               ; WHOLE QTY BY 10.
        inc fbufpt
        ldy fbufpt
        jsr timnum
        jsr movaf
        tax                     ; IF NUM=0 THEN NO MULT.
        beq noml6               ; IF =0, GO TIT.
        inx                     ; MULT BY TWO.
        txa
        jsr finml6              ; ADD IN AND MULT BY 2 GIVES *6.
noml6:  ldy fbufpt
        iny
        cpy #6                  ; DONE ALL SIX?
        bne timelp
        jsr mul10               ; ONE LAST TIME.
        jsr qint                ; SHIFT IT OVER TO THE RIGHT.
        ldx #2
        sei                     ; DISALLOW INTERRUPTS.
timest: lda facmoh,x
        sta cqtimr,x
        dex
        bpl timest              ; LOOP 3 TIMES.
        cli                     ; TURN ON INTS AGAIN.
        rts
timnum: lda (index),y           ; INDEX SET UP BY FREFAC.
        jsr qnum
        bcc gotnum
fcerr2: jmp fcerr               ; MUST BE NUMERIC STRING.
gotnum: sbc #'0'-1              ; C IS OFF.
        jmp finlog              ; ADD IN DIGIT TO FAC.

getspt: ldy #2                  ; GET PNTR TO DESCRIPTOR.
        lda (facmo),y
        cmp fretop+1            ; SEE IF IT POINTS INTO STRING SPACE.
        bcc dntcpy              ; IF [FRETOP],GT.[2&3,FACMO], DON'T COPY.
        bne qvaria              ; IT IS LESS.
        dey
        lda (facmo),y
        cmp fretop              ; COMPARE LOW ORDERS.
        bcc dntcpy
qvaria: ldy faclo
        cpy vartab+1            ; IF [VARTAB].GT.[FACMO], DON'T COPY.
        bcc dntcpy
        bne copy                ; IT IS LESS.
        lda facmo
        cmp vartab              ; COMPARE LOW ORDERS.
        bcs copy
dntcpy: ldwd facmo
        jmp copyzc
copy:   ldy #0
        lda (facmo),y
        jsr strini              ; GET ROOM TO COPY STRING INTO.
        ldwd dscpnt             ; GET POINTER TO OLD DESCRIPTOR, SO
        stwd strng1             ; MOVINS CAN FIND STRING.
        jsr movins              ; COPY IT.
        ldwdi dsctmp            ; GET POINTER TO OLD DESCRIPTOR.
copyzc: stwd dscpnt             ; REMEMBER POINTER TO DESCRIPTOR.
        jsr fretms              ; FREE UP THE TEMPORARY WITHOUT
                                ; FREEING UP ANY STRING SPACE.
        ldy #0
        lda (dscpnt),y
        sta (forpnt),y
        iny                     ; POINT TO STRING PNTR.
        lda (dscpnt),y
        sta (forpnt),y
        iny
        lda (dscpnt),y
        sta (forpnt),y
        rts
