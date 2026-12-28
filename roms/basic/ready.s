; ----------------------------------------------------------------------
; ERROR HANDLER, READY, TERMINAL INPUT, COMPACTIFY, NEW, REINIT.
; ----------------------------------------------------------------------

omerr:  ldx #ERROM
error:  lsr cntwfl              ; FORCE OUTPUT.
        lda channl              ; CLOSE NON-TERMINAL CHANNEL.
        beq errcrd
        jsr cqcchn              ; CLOSE IT.
        lda #0
        sta channl
errcrd: jsr crdo                ; OUTPUT CRLF.
        jsr outqst              ; PRINT A QUESTION MARK
geterr: lda errtab,x
        pha
        and #127                ; GET RID OF HIGH BIT.
        jsr outdo               ; OUTPUT IT.
        inx
        pla                     ; LAST CHAR OF MESSAGE?
        bpl geterr              ; NO. GO GET NEXT AND OUTPUT IT.
typerr: jsr stkini              ; RESET THE STACK AND FLAGS.
        ldwdi err               ; GET PNTR TO " ERROR".
errfin: jsr strout              ; OUTPUT IT.
        ldy curlin+1
        iny                     ; WAS NUMBER 64000?
        beq ready               ; YES, DON'T TYPE LINE NUMBER.
        jsr inprt
ready:  lsr cntwfl              ; TURN OUTPUT BACK ON IF SUPRESSED
        ldwdi reddy             ; SAY "OK".
        jsr strout              ; NO INIT ERRORS POSSIBLE.
main:   jsr inlin               ; GET A LINE FROM TERMINAL.
        stxy txtptr
        jsr chrget
        tax                     ; SET ZERO FLAG BASED ON [A]
                                ; THIS DISTINGUISHES ":" AND 0
        beq main                ; IF BLANK LINE, GET ANOTHER.
        ldx #255                ; SET DIRECT LINE NUMBER.
        stx curlin+1
        bcc main1               ; IS A LINE NUMBER. NOT DIRECT.
        jsr crunch              ; COMPACTIFY.
        jmp gone                ; EXECUTE IT.
main1:  jsr linget              ; READ LINE NUMBER INTO "LINNUM".
        jsr crunch
        sty count               ; RETAIN CHARACTER COUNT.
        jsr fndlin
        bcc nodel               ; NO MATCH, SO DON'T DELETE.
        ldy #1
        lda (lowtr),y
        sta index1+1
        lda vartab
        sta index1
        lda lowtr+1             ; SET TRANSFER TO.
        sta index2+1
        lda lowtr
        dey
        sbc (lowtr),y           ; COMPUTE NEGATIVE LENGTH.
        clc
        adc vartab              ; COMPUTE NEW VARTAB.
        sta vartab
        sta index2              ; SET LOW OF TRANS TO.
        lda vartab+1
        adc #255
        sta vartab+1            ; COMPUTE HIGH OF VARTAB.
        sbc lowtr+1             ; COMPUTE NUMBER OF BLOCKS TO MOVE.
        tax
        sec
        lda lowtr
        sbc vartab              ; COMPUTE OFFSET.
        tay
        bcs qdect1              ; IF VARTAB.LE.LOWTR,
        inx                     ; DECR DUE TO CARRY, AND
        dec index2+1            ; DECREMENT STORE SO CARRY WORKS.
qdect1: clc
        adc index1
        bcc mloop
        dec index1+1
        clc                     ; FOR LATER ADCQ
mloop:  lda (index1),y
        sta (index2),y
        iny
        bne mloop               ; BLOCK DONE?
        inc index1+1
        inc index2+1
        dex
        bne mloop               ; DO ANOTHER BLOCK. ALWAYS.
nodel:  jsr runc                ; RESET ALL VARIABLE INFO SO GARBAGE
                                ; COLLECTION CAUSED BY REASON WILL WORK
        jsr lnkprg              ; FIX UP THE LINKS
        lda buf                 ; SEE IF ANYTHNG THERE
        beq main
        clc
        lda vartab
        sta hightr              ; SETUP HIGHTR.
        adc count               ; ADD LENGTH OF LINE TO INSERT.
        sta highds              ; THIS GIVES DEST ADDR.
        ldy vartab+1
        sty hightr+1            ; SAME FOR HIGH ORDERS.
        bcc nodelc
        iny
nodelc: sty highds+1
        jsr bltu
        ldwd linnum             ; POSITION THE BINARY LINE NUMBER
        stwd buf-2              ; IN FRONT OF BUF
        ldwd strend
        stwd vartab
        ldy count
        dey
stolop: lda buf-4,y
        sta (lowtr),y
        dey
        bpl stolop
fini:   jsr runc                ; DO CLEAR & SET UP STACK.
                                ; AND SET [TXTPTR] TO [TXTTAB]-1.
        jsr lnkprg              ; FIX UP PROGRAM LINKS
        jmp main
lnkprg: ldwd txttab             ; SET [INDEX] TO [TXTTAB].
        stwd index
        clc
;
; CHEAD GOES THROUGH PROGRAM STORAGE AND FIXES
; UP ALL THE LINKS. THE END OF EACH LINE IS FOUND
; BY SEARCHING FOR THE ZERO AT THE END.
; THE DOUBLE ZERO LINK IS USED TO DETECT THE END OF THE PROGRAM.
;
chead:  ldy #1
        lda (index),y           ; ARRIVED AT DOUBLE ZEROES?
        beq lnkrts
        ldy #4
czloop: iny                     ; THERE IS AT LEAST ONE BYTE.
        lda (index),y
        bne czloop              ; NO, CONTINUE SEARCHING.
        iny                     ; GO ONE BEYOND.
        tya
        adc index
        tax
        ldy #0
        sta (index),y
        lda index+1
        adc #0
        iny
        sta (index),y
        stx index
        sta index+1
        bcca chead              ; ALWAYS BRANCHES.
lnkrts: rts
;
; THIS IS THE LINE INPUT ROUTINE.
; IT READS CHARACTERS INTO BUF USING BACKARROW (UNDERSCORE, OR
; SHIFT O) AS THE DELETE CHARACTER AND @ AS THE
; LINE DELETE CHARACTER. IF MORE THAN BUFLEN CHARACTERS
; ARE TYPED, NO ECHOING IS DONE UNTIL A BACKARROW OR @ OR CR
; IS TYPED. CONTROL-G WILL BE TYPED FOR EACH EXTRA CHARACTER.
; THE ROUTINE IS ENTERED AT INLIN.
;
inlin:  ldx #0
inlinc: jsr inchr               ; GET A CHARACTER.
        cmp #13                 ; CARRIAGE RETURN?
        beq finin1              ; YES, FINISH UP.
goodch: sta buf,x
        inx
        bne inlinc
finin1: jmp fininl              ; GO TO FININL FAR, FAR AWAY.
inchr:  jsr cqinch              ; FOR COMMODORE.

        ldy channl              ; CNT-O HAS NO EFFECT IF NOT FROM TERM.
        bne incrts
        cmp #CONTW              ; SUPPRESS OUTPUT CHARACTER (^W).
        bne incrts              ; NO, RETURN.
        pha
        com cntwfl              ; COMPLEMENT ITS STATE.
        pla
incrts: rts                     ; END OF INCHR.

;
; ALL "RESERVED" WORDS ARE TRANSLATED INTO SINGLE
; BYTES WITH THE MSB ON. THIS SAVES SPACE AND TIME
; BY ALLOWING FOR TABLE DISPATCH DURING EXECUTION.
; THEREFORE ALL STATEMENTS APPEAR TOGETHER IN THE
; RESERVED WORD LIST IN THE SAME ORDER THEY
; APPEAR IN STMDSP.
;
bufofs = (buf/256)*256          ; THE AMOUNT TO OFFSET THE LOW BYTE
                                ; OF THE TEXT POINTER TO GET TO BUF
                                ; AFTER TXTPTR HAS BEEN SETUP TO POINT INTO BUF

crunch: ldx txtptr              ; SET SOURCE POINTER.
        ldy #4                  ; SET DESTINATION OFFSET.
        sty dores               ; ALLOW CRUNCHING.
kloop:  lda bufofs,x
        bpl cmpspc              ; GO LOOK AT SPACES.
        cmp #PI                 ; PI??
        beq stuffh              ; GO SAVE IT.
        inx                     ; SKIP NO PRINTING.
        bne kloop               ; ALWAYS GOES.
cmpspc: cmp #' '                ; IS IT A SPACE TO SAVE?
        beq stuffh              ; YES, GO SAVE IT.
        sta endchr              ; IF IT'S A QUOTE, THIS WILL
                                ; STOP LOOP WHEN OTHER QUOTE APPEARS.
        cmp #34                 ; QUOTE SIGN?
        beq strng               ; YES, DO SPECIAL STRING HANDLING.
        bit dores               ; TEST FLAG.
        bvs stuffh              ; NO CRUNCH, JUST STORE.
        cmp #'?'                ; A QMARK?
        bne kloop1
        lda #PRINTK             ; YES, STUFF A "PRINT" TOKEN.
        bne stuffh              ; ALWAYS GO TO STUFFH.
kloop1: cmp #'0'                ; SKIP NUMERICS.
        bcc mustcr
        cmp #60                 ; ":" AND ";" ARE ENTERED STRAIGHTAWAY.
        bcc stuffh
mustcr: sty bufptr              ; SAVE BUFFER POINTER.
        ldy #0                  ; LOAD RESLST POINTER.
        sty count               ; ALSO CLEAR COUNT.
        dey
        stx txtptr              ; SAVE TEXT POINTER FOR LATER USE.
        dex
reser:  iny
respul: inx
rescon: lda bufofs,x
        sec                     ; PREPARE TO SUBSTARCT.
        sbc reslst,y            ; CHARACTERS EQUAL?
        beq reser               ; YES, CONTINUE SEARCH.
        cmp #128                ; NO BUT MAYBE THE END IS HERE.
        bne nthis               ; NO, TRULY UNEQUAL.
        ora count
getbpt: ldy bufptr              ; GET BUFFER PNTR.
stuffh: inx
        iny
        sta buf-5,y
        lda buf-5,y
        beq crdone              ; NULL IMPLIES END OF LINE.
        sec                     ; PREPARE TO SUBSTARCT.
        sbc #':'                ; IS IT A ":"?
        beq colis               ; YES, ALLOW CRUNCHING AGAIN.
        cmp #DATATK-':'         ; IS IT A DATATK?
        bne nodatt              ; NO, SEE IF IT IS REM TOKEN.
colis:  sta dores               ; SETUP FLAG.
nodatt: sec                     ; PREP TO SBCQ
        sbc #REMTK-':'          ; REM ONLY STOPS ON NULL.
        bne kloop               ; NO, CONTINUE CRUNCHING.
        sta endchr              ; REM STOPS ONLY ON NULL, NOT : OR ".
str1:   lda bufofs,x
        beq stuffh              ; YES, END OF LINE, SO DONE.
        cmp endchr              ; END OF GOBBLE?
        beq stuffh              ; YES, DONE WITH STRING.
strng:  iny                     ; INCREMENT BUFFER POINTER.
        sta buf-5,y
        inx
        bne str1                ; PROCESS NEXT CHARACTER.
nthis:  ldx txtptr              ; RESTORE TEXT POINTER.
        inc count               ; INCREMENT RES WORD COUNT.
nthis1: iny
        lda reslst-1,y          ; GET RES CHARACTER.
        bpl nthis1              ; END OF ENTRY?
        lda reslst,y            ; YES. IS IT THE END?
        bne rescon              ; NO, TRY THE NEXT WORD.
        lda bufofs,x            ; YES, END OF TABLE. GET 1ST CHR.
        bpl getbpt              ; STORE IT AWAY (ALWAYS BRANCHES).
crdone: sta buf-3,y             ; SO THAT IF THIS IS A DIR STATEMENT
                                ; ITS END WILL LOOK LIKE END OF PROGRAM.
        dec txtptr+1
        lda #<(buf-1)           ; MAKE TXTPTR POINT TO
        sta txtptr              ; CRUNCHED LINE.
listrt: rts                     ; RETURN TO CALLER.
;
; FNDLIN SEARCHES THE PROGRAM TEXT FOR THE LINE
; WHOSE NUMBER IS PASSED IN "LINNUM".
; THERE ARE TWO POSSIBLE RETURNS:
;
; 1) CARRY SET.
; LOWTR POINTS TO THE LINK FIELD IN THE LINE
; WHICH IS THE ONE SEARCHED FOR.
;
; 2) CARRY NOT SET.
; LINE NOT FOUND. [LOWTR] POINTS TO THE LINE IN THE
; PROGRAM GREATER THAN THE ONE SOUGHT AFTER.
;
fndlin: ldwx txttab             ; LOAD [X,A] WITH [TXTTAB]
fndlnc: ldy #1
        stwx lowtr              ; STORE [X,A] INTO LOWTR
        lda (lowtr),y           ; SEE IF LINK IS 0
        beq flinrt
        iny
        iny
        lda linnum+1            ; COMP HIGH ORDERS OF LINE NUMBERS.
        cmp (lowtr),y
        bcc flnrts              ; NO SUCH LINE NUMBER.
        beq fndlo1
        dey
        bne affrts              ; ALWAYS BRANCH.
fndlo1: lda linnum
        dey
        cmp (lowtr),y           ; COMPARE LOW ORDERS.
        bcc flnrts              ; NO SUCH NUMBER.
        beq flnrts              ; GO TIT.
affrts: dey
        lda (lowtr),y           ; FETCH LINK.
        tax
        dey
        lda (lowtr),y
        bcs fndlnc              ; ALWAYS BRANCHES.
flinrt: clc                     ; C MAY BE HIGH.
flnrts: rts                     ; RETURN TO CALLER.
;
; THE "NEW" COMMAND CLEARS THE PROGRAM TEXT AS WELL
; AS VARIABLE SPACE.
;
scrath: bne flnrts              ; MAKE SURE THERE IS A TERMINATOR.
scrtch: lda #0                  ; GET A CLEARER.
        tay                     ; SET UP INDEX.
        sta (txttab),y          ; CLEAR FIRST LINK.
        iny
        sta (txttab),y
        lda txttab
        clc
        adc #2
        sta vartab              ; SETUP [VARTAB].
        lda txttab+1
        adc #0
        sta vartab+1
runc:   jsr stxtpt
        lda #0                  ; SET ZERO FLAG
;
; THIS CODE IS FOR THE CLEAR COMMAND.
;
clear:  bne stkrts              ; SYNTAX ERROR IF NO TERMINATOR.
;
; CLEAR INITIALIZES THE VARIABLE AND
; ARRAY SPACE BY RESETING ARYTAB (THE END OF SIMPLE VARIABLE SPACE)
; AND STREND (THE END OF ARRAY STORAGE). IT FALLS INTO "STKINI"
; WHICH RESETS THE STACK.
;
clearc: ldwd memsiz             ; FREE UP STRING SPACE.
        stwd fretop
        jsr cqcall              ; CLOSE ALL OPEN FILES.
        ldwd vartab             ; LIBERATE THE
        stwd arytab             ; VARIABLES AND
        stwd strend             ; ARRAYS.
fload:  jsr restor              ; RESTORE DATA.
;
; STKINI RESETS THE STACK POINTER ELIMINATING
; GOSUB AND FOR CONTEXT. STRING TEMPORARIES ARE FREED
; UP, SUBFLG IS RESET. CONTINUING IS PROHIBITED.
; AND A DUMMY ENTRY IS LEFT AT THE BOTTOM OF THE STACK SO "FNDFOR" WILL ALWAYS
; FIND A NON-"FOR" ENTRY AT THE BOTTOM OF THE STACK.
;
stkini: ldx #tempst             ; INITIALIZE STRING TEMPORARIES.
        stx temppt
        pla                     ; SETUP RETURN ADDRESS.
        tay
        pla
        ldx #STKEND-257
        txs
        pha
        tya
        pha
        lda #0
        sta oldtxt+1            ; DISALLOWING CONTINUING
        sta subflg              ; ALLOW SUBSCRIPTS.
stkrts: rts

stxtpt: clc
        lda txttab
        adc #255
        sta txtptr
        lda txttab+1
        adc #255
        sta txtptr+1            ; SETUP TEXT POINTER.
        rts
