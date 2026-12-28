; ----------------------------------------------------------------------
; DISPATCH TABLES, RESERVED WORDS, AND ERROR TEXTS.
; ----------------------------------------------------------------------

stmdsp: .addr end-1
        .addr for-1
        .addr next-1
        .addr data-1
        .addr inputn-1
        .addr input-1
        .addr dim-1
        .addr read-1
        .addr let-1
        .addr goto-1
        .addr run-1
        .addr if-1
        .addr restor-1
        .addr gosub-1
        .addr return-1
        .addr rem-1
        .addr stop-1
        .addr ongoto-1
        .addr fnwait-1
        .addr no_drives-1       ; C64: LOAD, SAVE and VERIFY
        .addr no_drives-1
        .addr no_drives-1
        .addr def-1
        .addr poke-1
        .addr printn-1
        .addr print-1
        .addr cont-1
        .addr list-1
        .addr clear-1
        .addr cmd-1
        .addr sys-1             ; C64: it was in the PET's ROMs
        .addr no_drives-1       ; C64: OPEN and CLOSE
        .addr no_drives-1
        .addr get-1
        .addr scrath-1

fundsp: .addr sgn
        .addr int
        .addr abs
usrloc: .addr usrpok
        .addr fre
        .addr pos
        .addr sqr
        .addr rnd
        .addr log
        .addr exp
cosfix: .addr cos
sinfix: .addr sin
tanfix: .addr tan
atnfix: .addr atn
        .addr peek
        .addr len
        .addr str
        .addr val
        .addr asc
        .addr chr
        .addr left
        .addr right
        .addr mid
optab:  .byte 121
        .addr faddt-1
        .byte 121
        .addr fsubt-1
        .byte 123
        .addr fmultt-1
        .byte 123
        .addr fdivt-1
        .byte 127
        .addr fpwrt-1
        .byte 80
        .addr andop-1
        .byte 70
        .addr orop-1
negtab: .byte 125
        .addr negop-1
nottab: .byte 90
        .addr notop-1
ptdorl: .byte 100               ; PRECEDENCE.
        .addr dorel-1           ; OPERATOR ADDRESS.
;
; TOKENS FOR RESERVED WORDS ALWAYS HAVE THE MOST
; SIGNIFICANT BIT ON.
; THE LIST OF RESERVED WORDS:
;
Q .set 128-1
reslst: dci "END"
ENDTK = Q
        dci "FOR"
FORTK = Q
        dci "NEXT"
        dci "DATA"
DATATK = Q
        dci "INPUT#"
        dci "INPUT"
        dci "DIM"
        dci "READ"
        dci "LET"
        dci "GOTO"
GOTOTK = Q
        dci "RUN"
        dci "IF"
        dci "RESTORE"
        dci "GOSUB"
GOSUTK = Q
        dci "RETURN"
        dci "REM"
REMTK = Q
        dci "STOP"
        dci "ON"
        dci "WAIT"
        dci "LOAD"
        dci "SAVE"
        dci "VERIFY"
        dci "DEF"
        dci "POKE"
        dci "PRINT#"
        dci "PRINT"
PRINTK = Q
        dci "CONT"
        dci "LIST"
        dci "CLR"
        dci "CMD"
        dci "SYS"
        dci "OPEN"
        dci "CLOSE"
        dci "GET"
        dci "NEW"
SCRATK = Q
; END OF COMMAND LIST.
        .byte 'T', 'A', 'B', '('+128
Q .set Q+1
TABTK = Q
        dci "TO"
TOTK = Q
        dci "FN"
FNTK = Q
        .byte 'S', 'P', 'C'
        .byte '('+128           ; MACRO DOESNT LIKE ('S IN ARGUMENTS.
Q .set Q+1
SPCTK = Q
        dci "THEN"
THENTK = Q
        dci "NOT"
NOTTK = Q
        dci "STEP"
STEPTK = Q
        dci "+"
PLUSTK = Q
        dci "-"
MINUTK = Q
        dci "*"
        dci "/"
        dci "^"
        dci "AND"
        dci "OR"
        .byte 190               ; A GREATER THAN SIGN
Q .set Q+1
GREATK = Q
        dci "="
EQULTK = Q
        .byte 188
Q .set Q+1
LESSTK = Q
;
; NOTE DANGER OF ONE RESERVED WORD BEING A PART
; OF ANOTHER:
; IE . . IF 2 GREATER THAN F OR T=5 THEN...
; WILL NOT WORK!!! SINCE "FOR" WILL BE CRUNCHED!!
; IN ANY CASE MAKE SURE THE SMALLER WORD APPEARS
; SECOND IN THE RESERVED WORD TABLE ("INP" AND "INPUT")
; ANOTHER EXAMPLE: IF T OR Q THEN ... "TO" IS CRUNCHED
;
        dci "SGN"
ONEFUN = Q
        dci "INT"
        dci "ABS"
        dci "USR"
        dci "FRE"
        dci "POS"
        dci "SQR"
        dci "RND"
RNDTK = Q                       ; C64: for the program in c64.s
        dci "LOG"
        dci "EXP"
        dci "COS"
        dci "SIN"
        dci "TAN"
        dci "ATN"
        dci "PEEK"
        dci "LEN"
        dci "STR$"
        dci "VAL"
        dci "ASC"
        dci "CHR$"
CHRTK = Q                       ; C64: for the program in c64.s
LASNUM = Q                      ; NUMBER OF LAST FUNCTION
                                ; THAT TAKES ONE ARG
        dci "LEFT$"
        dci "RIGHT$"
        dci "MID$"
        dci "GO"
GOTK = Q
        .byte 0                 ; MARKS END OF RESERVED WORD LIST

Q .set 0
; NOTE: THIS ERROR COUNT TECHNIQUE WILL NOT WORK IF THERE ARE MORE
; THAN 256 CHARACTERS OF ERROR MESSAGES
errtab: dc "NEXT WITHOUT FOR"
ERRNF = Q
Q .set Q+16
        dc "SYNTAX"
ERRSN = Q
Q .set Q+6
        dc "RETURN WITHOUT GOSUB"
ERRRG = Q
Q .set Q+20
        dc "OUT OF DATA"
ERROD = Q
Q .set Q+11
        dc "ILLEGAL QUANTITY"
ERRFC = Q
Q .set Q+16
        dc "OVERFLOW"
ERROV = Q
Q .set Q+8
        dc "OUT OF MEMORY"
ERROM = Q
Q .set Q+13
        dc "UNDEF'D STATEMENT"
ERRUS = Q
Q .set Q+17
        dc "BAD SUBSCRIPT"
ERRBS = Q
Q .set Q+13
        dc "REDIM'D ARRAY"
ERRDD = Q
Q .set Q+13
        dc "DIVISION BY ZERO"
ERRDV0 = Q
Q .set Q+16
        dc "ILLEGAL DIRECT"
ERRID = Q
Q .set Q+14
        dc "TYPE MISMATCH"
ERRTM = Q
Q .set Q+13
        dc "STRING TOO LONG"
ERRLS = Q
Q .set Q+15
        dc "FILE DATA"
ERRBD = Q
Q .set Q+9
        dc "FORMULA TOO COMPLEX"
ERRST = Q
Q .set Q+19
        dc "CAN'T CONTINUE"
ERRCN = Q
Q .set Q+14
        dc "UNDEF'D FUNCTION"
ERRUF = Q

;
; NEEDED FOR MESSAGES IN ALL VERSIONS.
;
err:    .byte " ERROR"
        .byte 0
intxt:  .byte " IN "
        .byte 0
reddy:  .byte 13, 10
        .byte "READY."
        .byte 13, 10
        .byte 0
brktxt: .byte 13, 10
        .byte "BREAK"
        .byte 0
