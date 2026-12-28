; ----------------------------------------------------------------------
; INPUT AND READ CODE.
; ----------------------------------------------------------------------

;
; HERE WHEN THE DATA THAT WAS TYPED IN OR IN "DATA" STATEMENTS
; IS IMPROPERLY FORMATTED. FOR "INPUT" WE START AGAIN.
; FOR "READ" WE GIVE A SYNTAX ERROR AT THE DATA LINE.
;
trmnok: lda inpflg
        beq trmno1              ; IF INPUT TRY AGAIN.
        bmi getdtl
        ldy #255                ; MAKE IT LOOK DIRECT.
        bnea stcurl             ; ALWAYS GOES.
getdtl: ldwd datlin             ; GET DATA LINE NUMBER.
stcurl: stwd curlin             ; MAKE IT CURRENT LINE.
snerr4: jmp snerr
trmno1: lda channl              ; IF NOT TERMINAL, GIVE BAD DATA.
        beq doagin
        ldx #ERRBD
        jmp error
doagin: ldwdi tryagn
        jsr strout              ; PRINT "?REDO FROM START".
        ldwd oldtxt             ; POINT AT START
        stwd txtptr             ; OF THIS CURRENT LINE.
        rts                     ; GO TO "NEWSTT".
get:    jsr errdir              ; DIRECT IS NOT OK.
        cmp #'#'                ; SEE IF "GET#".
        bne gettty              ; NO, JUST GET TTY INPUT.
        jsr chrget              ; MOVE UP TO NEXT BYTE.
        jsr getbyt              ; GET CHANNEL INTO X
        synchk 44               ; COMMA?
; C64: was cqoin itself, which only says whether it worked.
        jsr open_input          ; GET CHANNEL OPEN FOR INPUT.
        stx channl
gettty: ldxyi buf+1             ; POINT TO 0.
        lda #0                  ; TO STUFF AND TO POINT.
        sta buf+1
        lda #64                 ; TURN ON V-BIT.
        jsr inpco1              ; DO THE GET.
        ldx channl
        bne iorele              ; RELEASE.
        rts

inputn: jsr getbyt              ; GET CHANNEL NUMBER.
        synchk 44               ; A COMMA?
        jsr open_input          ; GO WHERE COMMODORE CHECKS IN OPEN.
        stx channl
        jsr notqti              ; DO INPUT TO VARIABLES.
iodone: lda channl              ; RELEASE CHANNEL.
iorele: jsr cqcchn
        ldx #0                  ; RESET CHANNEL TO TERMINAL.
        stx channl
        rts
input:  lsr cntwfl              ; BE TALKATIVE.
        cmp #34                 ; A QUOTE?
        bne notqti              ; NO MESSAGE.
        jsr strtxt              ; LITERALIZE THE STRING IN TEXT
        synchk 59               ; MUST END WITH SEMICOLON.
        jsr strprt              ; PRINT IT OUT.
notqti: jsr errdir              ; USE COMMON ROUTINE SINCE DEF DIRECT
        lda #44                 ; GET COMMA.
        sta buf-1
                                ; IS ALSO ILLEGAL.
getagn: jsr qinlin              ; TYPE "?" AND INPUT A LINE OF TEXT.
        lda channl
        beq bufful
        lda cqstat              ; GET STATUS BYTE.
        and #2
        beq bufful              ; A-OK.
        jsr iodone              ; BAD. CLOSE CHANNEL.
        jmp data                ; SKIP REST OF INPUT.
bufful: lda buf                 ; ANYTHING INPUT?
        bne inpcon              ; YES, CONTINUE.
        lda channl              ; BLANK LINE MEANS GET ANOTHER.
        bne getagn              ; IF NOT TERMINAL.
        clc                     ; MAKE SURE DONT PRINT BREAK
        jmp stpend              ; NO, STOP.
qinlin: lda channl
        bne ginlin
        jsr outqst
        jsr outspc
ginlin: jmp inlin
read:   ldxy datptr             ; GET LAST DATA LOCATION.
        .byte $A9               ; LDAI TYA TO MAKE IT NONZERO.
        tya
        skip2
inpcon: lda #0                  ; SET FLAG THAT THIS IS INPUT
inpco1: sta inpflg              ; STORE THE FLAG.
;
; IN THE PROCESSING OF DATA AND READ STATEMENTS:
; ONE POINTER POINTS TO THE DATA (IE, THE NUMBERS BEING FETCHED)
; AND ANOTHER POINTS TO THE LIST OF VARIABLES.
;
; THE POINTER INTO THE DATA ALWAYS STARTS POINTING TO A
; TERMINATOR -- A , : OR END-OF-LINE.
;
; AT THIS POINT TXTPTR POINTS TO LIST OF VARIABLES AND
; [Y,X] POINTS TO DATA OR INPUT LINE.
;
        stxy inpptr
inloop: jsr ptrget              ; READ VARIABLE LIST.
        stwd forpnt             ; SAVE POINTER FOR "LET" STRING STUFFING.
                                ; RETURNS PNTR TOP VAR IN VARPNT.
        ldwd txtptr             ; SAVE TEXT PNTR.
        stwd vartxt
        ldxy inpptr
        stxy txtptr
        jsr chrgot              ; GET IT AND SET Z IF TERM.
        bne datbk1
        bit inpflg
        bvc qdata
        jsr czgetl              ; DON'T WANT INCHR. JUST ONE.
        sta buf                 ; MAKE IT FIRST CHARACTER.
        ldxyi buf-1             ; POINT JUST BEFORE IT.
        bnea datbk              ; GO PROCESS.
qdata:  bmi datlop              ; SEARCH FOR ANOTHER DATA STATEMENT.
        lda channl
        bne getnth
        jsr outqst
getnth: jsr qinlin              ; GET ANOTHER LINE.
datbk:  stxy txtptr             ; SET FOR "CHRGET".
datbk1: jsr chrget
        bit valtyp              ; GET VALUE TYPE.
        bpl numins              ; INPUT A NUMBER IF NUMERIC.
        bit inpflg              ; GET?
        bvc setqut              ; NO, GO SET QUOTE.
        inx
        stx txtptr
        lda #0                  ; ZERO TERMINATORS.
        sta charac
        beqa resetc
setqut: sta charac              ; ASSUME QUOTED STRING.
        cmp #34                 ; TERMINATORS OK?
        beq nowget              ; YES.
        lda #':'                ; SET TERMINATORS TO ":" AND
        sta charac
        lda #44                 ; COMMA.
resetc: clc
nowget: sta endchr
        ldwd txtptr
        adc #0                  ; C IS SET PROPERLY ABOVE.
        bcc nowge1
        iny
nowge1: jsr strlt2              ; MAKE A STRING DESCRIPTOR FOR THE VALUE
                                ; AND COPY IF NECESSARY.
        jsr st2txt              ; SET TEXT POINTER.
        jsr inpcom              ; DO ASSIGNMENT.
        jmp strdn2
numins: jsr fin
        lda intflg              ; SET CODES ON FLAG.
        jsr qintgr              ; GO DECIDE ON FLOAT.
strdn2: jsr chrgot              ; READ LAST CHARACTER.
        beq trmok               ; ":" OR EOL IS OK.
        cmp #44                 ; A COMMA?
        jne trmnok
trmok:  ldwd txtptr
        stwd inpptr             ; SAVE FOR MORE READS.
        ldwd vartxt
        stwd txtptr             ; POINT TO VARIABLE LIST.
        jsr chrgot              ; LOOK AT LAST VARIABLE LIST CHARACTER.
        beq varend              ; THAT'S THE END OF THE LIST.
        jsr chkcom              ; NOT END. CHECK FOR COMMA.
        jmp inloop
;
; SUBROUTINE TO FIND DATA
; THE SEARCH IS MADE BY USING THE EXECUTION CODE FOR DATA TO
; SKIP OVER STATEMENTS. THE START WORD OF EACH STATEMENT
; IS COMPARED WITH "DATATK". EACH NEW LINE NUMBER
; IS STORED IN "DATLIN" SO THAT IF AN ERROR OCCURS
; WHILE READING DATA THE ERROR MESSAGE CAN GIVE THE LINE
; NUMBER OF THE ILL-FORMATTED DATA.
;
datlop: jsr datan               ; SKIP SOME TEXT.
        iny
        tax                     ; END OF LINE?
        bne nowlin              ; SHO AIN'T.
        ldx #ERROD              ; YES = "NO DATA" ERROR.
        iny
        lda (txtptr),y
        beq errgo5
        iny
        lda (txtptr),y          ; GET HIGH BYTE OF LINE NUMBER.
        sta datlin
        iny
        lda (txtptr),y          ; GET LOW BYTE.
        iny
        sta datlin+1
nowlin: lda (txtptr),y          ; HOW IS IT?
        tax
        jsr addon               ; ADD [Y] TO [TXTPTR].
        cpx #DATATK             ; IS IT A "DATA" STATEMENT.
        bne datlop              ; NOT QUITE RIGHT. KEEP LOOKING.
        jmp datbk1              ; THIS IS THE ONE !
varend: ldwd inpptr             ; PUT AWAY A NEW DATA PNTR MAYBE.
        ldx inpflg
        bpl vary0
        jmp resfin
vary0:  ldy #0
        lda (inpptr),y          ; LAST DATA CHR COULD HAVE BEEN
                                ; COMMA OR COLON BUT SHOULD BE NULL.
        beq inprts              ; IT IS NULL.
        lda channl              ; IF NOT TERMINAL, NO TYPE.
        bne inprts
        ldwdi exignt
        jmp strout              ; TYPE "?EXTRA IGNORED"
inprts: rts                     ; DO NEXT STATEMENT.
exignt: .byte "?EXTRA IGNORED"
        .byte 13, 10
        .byte 0
tryagn: .byte "?REDO FROM START"
        .byte 13, 10
        .byte 0

; ----------------------------------------------------------------------
; THE NEXT CODE IS THE "NEXT CODE"
; ----------------------------------------------------------------------

;
; A "FOR" ENTRY ON THE STACK HAS THE FOLLOWING FORMAT:
;
; LOW ADDRESS
; TOKEN (FORTK) 1 BYTE
; A POINTER TO THE LOOP VARIABLE 2 BYTES
; THE STEP 4+ADDPRC BYTES
; A BYTE REFLECTING THE SIGN OF THE INCREMENT 1 BYTE
; THE UPPER VALUE (PACKED) 4+ADDPRC BYTES
; THE LINE NUMBER OF THE "FOR" STATEMENT 2 BYTES
; A TEXT POINTER INTO THE "FOR" STATEMENT 2 BYTES
; HIGH ADDRESS
;
; TOTAL 16+2*ADDPRC BYTES.
;
next:   bne getfor
        ldy #0                  ; WITHOUT ARG CALL "FNDFOR" WITH
        beqa stxfor             ; [FORPNT]=0.
getfor: jsr ptrget              ; GET A POINTER TO LOOP VARIABLE
stxfor: stwd forpnt             ; INTO "FORPNT".
        jsr fndfor              ; FIND THE MATCHING ENTRY IF ANY.
        beq havfor
        ldx #ERRNF              ; "NEXT WITHOUT FOR".
errgo5: beq errgo4
havfor: txs                     ; SETUP STACK. CHOP FIRST.
        txa
        clc
        adc #4                  ; POINT TO INCREMENT
        pha                     ; SAVE THIS POINTER TO RESTORE TO [A]
        adc #5+ADDPRC           ; POINT TO UPPER LIMIT
        sta index2              ; SAVE AS INDEX
        pla                     ; RESTORE POINTER TO INCREMENT
        ldy #1                  ; SET HI ADDR OF THING TO MOVE.
        jsr movfm               ; GET QUANTITY INTO THE FAC.
        tsx
        lda 257+7+ADDPRC,x      ; SET SIGN CORRECTLY.
        sta facsgn
        ldwd forpnt
        jsr fadd                ; ADD INC TO LOOP VARIABLE.
        jsr movvf               ; PACK THE FAC INTO MEMORY.
        ldy #1
        jsr fcompn              ; COMPARE FAC WITH UPPER VALUE.
        tsx
        sec
        sbc 257+7+ADDPRC,x      ; SUBTRACT SIGN OF INC FROM SIGN OF
                                ; OF (CURRENT VALUE-FINAL VALUE).
        beq loopdn              ; IF SIGN (FINAL-CURRENT)-SIGN STEP=0
                                ; THEN LOOP IS DONE.
        lda 2*ADDPRC+12+257,x
        sta curlin              ; STORE LINE NUMBER OF "FOR" STATEMENT.
        lda 257+13+(2*ADDPRC),x
        sta curlin+1
        lda 2*ADDPRC+15+257,x
        sta txtptr              ; STORE TEXT PNTR INTO "FOR" STATEMENT.
        lda 2*ADDPRC+14+257,x
        sta txtptr+1
newsgo: jmp newstt              ; PROCESS NEXT STATEMENT.
loopdn: txa
        adc #2*ADDPRC+15        ; ADDS 16 WITH CARRY.
        tax
        txs                     ; NEW STACK PNTR.
        jsr chrgot
        cmp #44                 ; COMMA AT END?
        bne newsgo
        jsr chrget
        jsr getfor              ; DO NEXT BUT DON'T ALLOW BLANK VARIABLE
                                ; PNTR. [VARPNT] IS THE STK PNTR WHICH
                                ; NEVER MATCHES ANY POINTER.
                                ; JSR TO PUT ON DUMMY NEWSTT ADDR.
