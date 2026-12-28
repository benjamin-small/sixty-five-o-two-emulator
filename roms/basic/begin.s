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
        sta val_open            ; C64: ours
        inx                     ; MAKE [X]=1
        stx buf-3               ; SET PRE-BUF BYTES NON-ZERO FOR CHEAD
        stx buf-4
        ldx #tempst
        stx temppt              ; SET UP STRING TEMPORARIES.
; C64: the PET version found the end of memory by writing to it until nothing
; answered. Here, memory for programs ends where BASIC starts.
        ldwdi start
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
        jsr take_vectors        ; C64: ours
        jsr scrtch              ; C64: was at the end, but the example comes after
        jsr load_example        ; C64: ours
        ldwdi hello             ; C64: was fremes
        jsr strout
        lda memsiz              ; COMPUTE [MEMSIZ]-[VARTAB].
        sec
        sbc vartab              ; C64: was txttab. Allow for the example
        tax
        lda memsiz+1
        sbc vartab+1
        jsr linprt              ; TYPE THIS VALUE.
        ldwdi words             ; MORE BULLSHIT.
        jsr strout
        ldwdi advice            ; C64: ours
        jsr strout
        jmp ready
words:  .byte " BYTES FREE"
        .byte $0D, 0
