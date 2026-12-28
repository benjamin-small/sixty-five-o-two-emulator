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
        cmp #>ROMLOC            ; IF WITHIN BASIC,
        bcc getcon
        cmp #>lastwr
        bcc dosgfl              ; GIVE HIM ZERO FOR AN ANSWER.
getcon: lda (poker),y           ; GET THAT BYTE.
        tay
dosgfl: pulwd poker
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
        ldy #0
waiter: lda (poker),y
        eor eormsk
        and andmsk
        beq waiter
zerrts: rts                     ; GOT A NONZERO.
