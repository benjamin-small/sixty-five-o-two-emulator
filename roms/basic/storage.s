; ----------------------------------------------------------------------
; GENERAL STORAGE MANAGEMENT ROUTINES.
; ----------------------------------------------------------------------

;
; FIND A "FOR" ENTRY ON THE STACK VIA "VARPNT".
;
FORSIZ = 2*ADDPRC+16
fndfor: tsx                     ; LOAD XREG WITH STK PNTR.
        .repeat 4               ; IGNORE ADR(NEWSTT) AND RTS ADDR.
          inx
        .endrepeat
ffloop: lda 257,x               ; GET STACK ENTRY.
        cmp #FORTK              ; IS IT A "FOR" TOKEN?
        bne ffrts               ; NO, NO "FOR" LOOPS WITH THIS PNTR.
        lda forpnt+1            ; GET HIGH.
        bne cmpfor
        lda 258,x               ; PNTR IS ZERO, SO ASSUME THIS ONE.
        sta forpnt
        lda 259,x
        sta forpnt+1
cmpfor: cmp 259,x
        bne addfrs              ; NOT THIS ONE.
        lda forpnt              ; GET DOWN.
        cmp 258,x
        beq ffrts               ; WE GOT IT! WE GOT IT!
addfrs: txa
        clc                     ; ADD 16 TO X.
        adc #FORSIZ
        tax                     ; RESULT BACK INTO X.
        bne ffloop
ffrts:  rts                     ; RETURN TO CALLER.

;
; THIS IS THE BLOCK TRANSFER ROUTINE.
; IT MAKES SPACE BY SHOVING EVERYTHING FORWARD.
;
; ON ENTRY:
; [Y,A]=[HIGHDS]    (FOR REASON).
; [HIGHDS]= DESTINATION OF [HIGH ADDRESS].
; [LOWTR]= LOWEST ADDR TO BE TRANSFERRED.
; [HIGHTR]= HIGHEST ADDR TO BE TRANSFERRED.
;
; A CHECK IS MADE TO ASCERTAIN THAT A REASONABLE
; AMOUNT OF SPACE REMAINS BETWEEN THE BOTTOM
; OF THE STRINGS AND THE HIGHEST LOCATION TRANSFERRED INTO.
;
; ON EXIT:
; [LOWTR] ARE UNCHANGED.
; [HIGHTR]=[LOWTR]-200 OCTAL.
; [HIGHDS]=LOWEST ADDR TRANSFERRED INTO MINUS 200 OCTAL.
;
bltu:   jsr reason              ; ASCERTAIN THAT STRING SPACE WON'T
                                ; BE OVERRUN.
        stwd strend
bltuc:  sec                     ; PREPARE TO SUBTRACT.
        lda hightr
        sbc lowtr               ; COMPUTE NUMBER OF THINGS TO MOVE.
        sta index               ; SAVE FOR LATER.
        tay
        lda hightr+1
        sbc lowtr+1
        tax                     ; PUT IT IN A COUNTER REGISTER.
        inx                     ; SO THAT COUNTER ALGORITHM WORKS.
        tya                     ; SEE IF LOW PART OF COUNT IS ZERO.
        beq decblt              ; YES, GO START MOVING BLOCKS.
        lda hightr              ; NO, MUST MODIFY BASE ADDR.
        sec
        sbc index               ; BORROW IS OFF SINCE [HIGHTR].GT.[LOWTR].
        sta hightr              ; SAVE MODIFIED BASE ADDR.
        bcs blt1                ; IF NO BORROW, GO SHOVE IT.
        dec hightr+1            ; BORROW IMPLIES SUB 1 FROM HIGH ORDER.
        sec
blt1:   lda highds              ; MOD BASE OF DEST ADDR.
        sbc index
        sta highds
        bcs moren1              ; NO BORROW.
        dec highds+1            ; DECREMENT HIGH ORDER BYTE.
        bcc moren1              ; ALWAYS SKIP.
bltlp:  lda (hightr),y          ; FETCH BYTE TO MOVE
        sta (highds),y          ; MOVE IT IN, MOVE IT OUT.
moren1: dey
        bne bltlp
        lda (hightr),y          ; MOVE LAST OF THE BLOCK.
        sta (highds),y
decblt: dec hightr+1
        dec highds+1            ; START ON NEW BLOCKS.
        dex
        bne moren1
        rts                     ; RETURN TO CALLER.

;
; THIS ROUTINE IS USED TO ASCERTAIN THAT A GIVEN
; NUMBER OF LOCS REMAIN AVAILABLE FOR THE STACK.
; THE CALL IS:
; LDAI NUMBER OF 2-BYTE ENTRIES NEEDED.
; JSR GETSTK
;
; THIS ROUTINE MUST BE CALLED BY ANY ROUTINE WHICH PUTS
; AN ARBITRARY AMOUNT OF STUFF ON THE STACK,
; I.E., ANY RECURSIVE ROUTINE LIKE "FRMEVL".
; IT IS ALSO CALLED BY ROUTINES SUCH AS "GOSUB" AND "FOR"
; WHICH MAKE PERMANENT ENTRIES ON THE STACK.
;
; ROUTINES WHICH MERELY USE AND FREE UP THE GUARANTEED
; NUMLEV LOCATIONS NEED NOT CALL THIS.
;
;
; ON EXIT:
; [A] AND [X] HAVE BEEN MODIFIED.
;
getstk: asl a                   ; MULT [A] BY 2. NB, CLEARS C BIT.
        adc #2*NUMLEV+(3*ADDPRC)+13 ; MAKE SURE 2*NUMLEV+13 LOCS
                                ; (13 BECAUSE OF FBUFFR)
        bcs omerr               ; WILL REMAIN IN STACK.
        sta index
        tsx                     ; GET STACKED.
        cpx index               ; COMPARE.
        bcc omerr               ; IF STACK.LE.INDEX1, OM.
        rts

;
; [Y,A] IS A CERTAIN ADDRESS. "REASON" MAKES SURE
; IT IS LESS THAN [FRETOP].
;
reason: cpy fretop+1
        bcc rearts
        bne trymor              ; GO GARB COLLECT.
        cmp fretop
        bcc rearts
trymor: pha
        ldx #8+ADDPRC           ; IF TEMPF2 HAS ZERO IN BETWEEN.
        tya
reasav: pha
        lda highds-1,x          ; SAVE HIGHDS ON STACK.
        dex
        bpl reasav              ; PUT 8 OF THEM ON STK.
        jsr garba2              ; GO GARB COLLECT.
        ldx #256-8-ADDPRC
reasto: pla
        sta highds+8+ADDPRC,x   ; RESTORE AFTER GARB COLLECT.
        inx
        bmi reasto
        pla
        tay
        pla                     ; RESTORE A AND Y.
        cpy fretop+1            ; COMPARE HIGHS
        bcc rearts
        bne omerr               ; HIGHER IS BAD.
        cmp fretop              ; AND THE LOWS.
        bcs omerr
rearts: rts
