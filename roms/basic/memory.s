; ----------------------------------------------------------------------
; PEEK, POKE, AND FNWAIT.
; ----------------------------------------------------------------------

getnum: jsr frmnum              ; GET ADDRESS.
        jsr getadr              ; GET THAT LOCATION.
combyt: jsr chkcom              ; CHECK FOR A COMMA.
        jmp getbyt              ; GET SOMETHING TO STORE AND RETURN.
getadr: lda facsgn              ; EXAMINE SIGN.
        bmi gofuc               ; FUNCTION CALL ERROR.
        lda facexp              ; EXAMINE EXPONENT.
        cmp #145
        bcs gofuc               ; FUNCTION CALL ERROR.
        jsr qint                ; INTEGERIZE IT.
        ldwd facmo
        sty poker
        sta poker+1
        rts                     ; IT'S DONE !.

peek:   pshwd poker
        jsr getadr
        ldy #0
; C64: the PET version gave zero for any address inside BASIC, to keep it secret.
; Here, people may look.
getcon: lda (poker),y           ; GET THAT BYTE.
        tay
        pulwd poker
        jmp sngflt              ; FLOAT IT.

poke:   jsr getnum
        txa
        ldy #0
        sta (poker),y           ; STORE VALUE AWAY.
        rts                     ; SCANNED  EVERYTHING.

; THE WAIT LOCATION,MASK1,MASK2 STATEMENT WAITS UNTIL THE CONTENTS
; OF LOCATION IS NONZERO WHEN XORED WITH MASK2
; AND THEN ANDED WITH MASK1. IF MASK2 IS NOT PRESENT, IT
; IS ASSUMED TO BE ZERO.

fnwait: jsr getnum
        stx andmsk
        ldx #0
        jsr chrgot
        beq zstord
        jsr combyt              ; GET MASK2.
stordo: stx eormsk
waiter: ldy #0
        lda (poker),y
        eor eormsk
        and andmsk
        bne zerrts
; C64: STOP gets out of this too. Before, only STOP with RESTORE did, and phones
; have no RESTORE.
        jsr cqstop
        bne waiter
        jmp stop_waiting
zerrts: rts                     ; GOT A NONZERO.
