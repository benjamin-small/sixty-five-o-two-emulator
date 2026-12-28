; ----------------------------------------------------------------------
; C64: parts the C64 needs that Microsoft's source doesn't have.
; ----------------------------------------------------------------------
;
; On the PET, most of these were in its own ROMs. They are written for this
; project, from descriptions of what the KERNAL's routines do.

; SYS runs machine code at an address, until its RTS. As on other C64s, POKE can
; choose what is in the registers first, and PEEK can see what was left in them.
sys:    jsr frmnum              ; Work out the address
        jsr getadr              ; and put it in poker
        jsr @run
        php
        sta sys_a
        stx sys_x
        sty sys_y
        pla
        sta sys_flags
        rts
@run:   lda sys_flags
        pha
        lda sys_a
        ldx sys_x
        ldy sys_y
        plp
        jmp (poker)             ; Its RTS goes back to where @run was called

; Someone pressed STOP during WAIT. OLDTXT is still where the statement starts, so
; CONT begins the wait again.
stop_waiting:
        sec                     ; Print BREAK
        ldx curlin+1
        inx
        beq :+                  ; Typed at the prompt, so there is no line
        jmp stpend
:       jmp diris

; VAL puts a zero after its text while it reads the number. This puts back what was
; there. It is also called at every error, as a number that is too big never gets
; back to VAL. X is kept, as it says which error.
end_val:
        bit val_open
        bpl :+
        ldy #0
        lda val_saved
        sta (index2),y
        sty val_open
:       rts

.segment "BSS"
val_open:
        .res 1                  ; Its top bit is on while VAL's zero is there
val_saved:
        .res 1                  ; What the zero replaced
.segment "CODE"

; There are no drives, so LOAD, SAVE, VERIFY, OPEN and CLOSE all end up here. So
; does anything that uses a file, since none can be open.
no_drives:
        jsr crdo
        ldwdi @reason
        jsr strout
        jsr outqst
        ldwdi @error
        jsr strout
        jmp typerr              ; Adds the word ERROR, and stops the program
@reason:
        .byte "SAVING AND LOADING AREN'T AVAILABLE YET", 13, 0
@error: .byte "NO DRIVES", 0

; Use a file for input or output. The number is in X.
open_input:
        jsr cqoin
        bcs no_drives
        rts
open_output:
        jsr cqoout
        bcs no_drives
        rts

; The KERNAL jumps here when someone presses RESTORE. Alone, it does nothing. With
; STOP, it is the way out of anything, even machine code that has gone wrong.
restore_pressed:
        pha
        txa
        pha
        tya
        pha
        jsr cqstop
        beq warm_start
        pla
        tay
        pla
        tax
        pla
        rti

; Tidy up and go back to READY, with the program still in memory. A BRK comes here
; too. The KERNAL would go to the BASIC in ROM, which isn't this one.
warm_start:
        cld
        jsr end_val
        jsr reset_vectors
        jsr take_vectors
        jsr reset_chips
        jsr reset_screen
        ldx #STKEND-256
        txs
        lda #0
        sta channl
        pha                     ; Where FNDFOR stops, as in INIT
        ldx #255
        stx curlin+1            ; No line is running
        cli
        jsr stkini
        jmp ready

take_vectors:
        ldwdi restore_pressed
        stwd nmi_vector
        ldwdi warm_start
        stwd brk_vector
        rts

; Put a program in memory for people to try. NEW has just been done.
;
;   10 PRINT CHR$(205.5+RND(1));
;   20 GOTO 10
;
; Characters 205 and 206 are slanted lines, one each way. CHR$ drops the
; fraction, so adding something from 0 to 1 picks either.
load_example:
        ldy #EXAMPLE_SIZE-1
:       lda example,y
        sta (txttab),y
        dey
        bpl :-
        lda txttab
        clc
        adc #EXAMPLE_SIZE
        sta vartab              ; Variables go after the program
        lda txttab+1
        adc #0
        sta vartab+1
        jsr lnkprg              ; Fill in where each line's next line is
        jmp clearc

; Each line is the address of the next, its number, and its text with a token for
; each word. Until the addresses are filled in, anything but zero will do.
example:
        .word $FFFF, 10
        .byte PRINTK, " ", CHRTK, "(205.5", PLUSTK, RNDTK, "(1));", 0
        .word $FFFF, 20
        .byte GOTOTK, " 10", 0
        .word 0                 ; The end of the program
EXAMPLE_SIZE = * - example

hello:  .byte 147               ; Clears the screen
        .byte "BASIC FOR THE COMMODORE 64", 13
        .byte "ADAPTED FROM MICROSOFT'S OF 1978", 13
        .byte "COPYRIGHT 1976 BY MICROSOFT", 13, 13, 0
advice: .byte 13
        .byte "TYPE RUN TO TRY THE PROGRAM IN MEMORY.", 13
        .byte "RUN/STOP STOPS IT, AND NEW CLEARS IT.", 13, 0
