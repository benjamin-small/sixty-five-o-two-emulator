; Sizes and limits. Microsoft's source could build BASIC for six machines, with
; switches to choose the parts each needed. Only Commodore's parts are here.

ADDPRC = 1                      ; ADDITIONAL PRECISION: numbers have an extra byte
NUMLEV = 23                     ; NUMBER OF STACK LEVELS RESERVED
                                ; BY AN EXPLICIT CALL TO "GETSTK".
STRSIZ = 3                      ; # OF LOCS PER STRING DESCRIPTOR.
NUMTMP = 3                      ; NUMBER OF STRING TEMPORARIES.
CONTW = 15                      ; CHARACTER TO SUPPRESS OUTPUT.
LINLEN = 40                     ; TERMINAL LINE LENGTH.
BUFLEN = 81                     ; INPUT BUFFER SIZE.
CLMWID = 10                     ; How far apart PRINT's commas put things
PI = 255                        ; VALUE OF PI CHARACTER FOR COMMODORE.

BUFPAG = 2                      ; The page BUF is in
buf = 256*BUFPAG                ; Where lines are typed
STKEND = 507                    ; The top of BASIC's stack
