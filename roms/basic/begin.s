; ----------------------------------------------------------------------
; SYSTEM INITIALIZATION CODE.
; ----------------------------------------------------------------------

; THIS INITIALIZES THE BASIC INTERPRETER FOR THE M6502 AND SHOULD BE
; LOCATED WHERE IT WILL BE WIPED OUT IN RAM IF CODE IS ALL IN RAM.

initat: inc chrget+7            ; INCREMENT THE WHOLE TXTPTR.
        bne chzgot
        inc chrget+8
chzgot: lda 60000               ; A LOAD WITH AN EXT ADDR.
        cmp #':'                ; IS IT A ":"?
        bcs chzrts              ; IT IS .GE. ":"
        cmp #' '                ; SKIP SPACES.
        beq initat
        sec
        sbc #'0'                ; ALL CHARS .GT. "9" HAVE RET'D SO
        sec
        sbc #256-'0'            ; SEE IF NUMERIC.
                                ; TURN CARRY ON IF NUMERIC.
                                ; ALSO, SETZ IF NULL.
chzrts: rts                     ; RETURN TO CALLER.

        .byte 128               ; LOADED OR FROM ROM.
        .byte 79, 199, 82, 88   ; THE INITIAL RANDOM NUMBER.
init:   ldx #STKEND-256
        txs
        lda #76                 ; JMP INSTRUCTION.
        sta jmper
        sta usrpok
        ldwdi fcerr
        stwd usrpok+1
        lda #LINLEN             ; THESE MUST BE NON-ZERO SO CHEAD WILL
        sta linwid              ; WORK AFTER MOVING A NEW LINE IN BUF
                                ; INTO THE PROGRAM
        lda #NCMPOS
        sta ncmwid
        ldx #rndx+4-chrget
movchg: lda initat-1,x
        sta chrget-1,x          ; MOVE TO RAM.
        dex
        bne movchg
        lda #STRSIZ
        sta four6
        txa                     ; SET CONST IN RAM.
        sta bits
        sta channl
        sta lastpt+1
        pha                     ; PUT ZERO AT THE END OF THE STACK
                                ; SO FNDFOR WILL STOP
        sta cntwfl              ; BE TALKATIVE.
        inx                     ; MAKE [X]=1
        stx buf-3               ; SET PRE-BUF BYTES NON-ZERO FOR CHEAD
        stx buf-4
        ldx #tempst
        stx temppt              ; SET UP STRING TEMPORARIES.
        ldy #>RAMLOC
        stwd txttab             ; SET UP START OF PROGRAM LOCATION
        stwd linnum
        tay
loopmm: inc linnum
        bne loopm1
        inc linnum+1
        bmi usedec
loopm1: lda #85                 ; PUT RANDOM INFO INTO MEM.
        sta (linnum),y
        cmp (linnum),y          ; WAS IT SAVED?
        bne usedec              ; NO. THAT IS END OF MEMORY.
        asl a                   ; LOOKS LIKE IT. TRY ANOTHER.
        sta (linnum),y
        cmp (linnum),y          ; WAS IT SAVED?
        beq loopmm
usedec: ldwd linnum             ; GET SIZE OF MEMORY INPUT.
usedef:                         ; HIGHEST ADDRESS.
        stwd memsiz             ; THIS IS THE SIZE OF MEMORY.
        stwd fretop             ; TOP OF STRINGS TOO.
ttyw:   ldxyi RAMLOC
        stxy txttab
        ldy #0
        tya
        sta (txttab),y          ; SET UP TEXT TABLE.
        inc txttab
qroom:  ldwd txttab             ; PREPARE TO USE "REASON".
        jsr reason
        ldwdi fremes
        jsr strout
        lda memsiz              ; COMPUTE [MEMSIZ]-[VARTAB].
        sec
        sbc txttab
        tax
        lda memsiz+1
        sbc txttab+1
        jsr linprt              ; TYPE THIS VALUE.
        ldwdi words             ; MORE BULLSHIT.
        jsr strout
        jsr scrtch              ; SET UP EVERYTHING ELSE.
        jmp ready
words:  .byte " BYTES FREE"
        .byte $0D, 0
fremes: .byte "### COMMODORE BASIC ###"
        .byte $0D, $0D, 0
lastwr: .res 100, 0             ; SPACE FOR TEMP STACK.
