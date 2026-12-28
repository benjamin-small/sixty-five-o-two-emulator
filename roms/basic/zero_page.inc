; ----------------------------------------------------------------------
; PAGE ZERO.
; ----------------------------------------------------------------------

; THIS IS THE "VOLATILE" STORAGE AREA AND NONE OF IT
; CAN BE KEPT IN ROM. ANY CONSTANTS IN THIS AREA CANNOT
; BE KEPT IN A ROM, BUT MUST BE LOADED IN BY THE
; PROGRAM INSTRUCTIONS IN ROM.
;
; C64: this starts at $06, as basic.cfg says, so that everything from LINNUM at
; $14 on is where C64 programs expect it. The first two bytes of memory belong to
; the processor, and $90 up to the KERNAL. USRPOK, which was here, moved out.
;
; --- GENERAL RAM ---:
charac: .res 1                  ; A DELIMITING CHARACTER.
integr = charac                 ; A ONE-BYTE INTEGER FROM "QINT".
endchr: .res 1                  ; THE OTHER DELIMITING CHARACTER.
count:  .res 1                  ; A GENERAL COUNTER.

; --- FLAGS ---:
dimflg: .res 1                  ; IN GETTING A POINTER TO A VARIABLE
                                ; IT IS IMPORTANT TO REMEMBER WHETHER IT
                                ; IS BEING DONE FOR "DIM" OR NOT.
                                ; DIMFLG AND VALTYP MUST BE
                                ; CONSECUTIVE LOCATIONS.
valtyp: .res 1                  ; THE TYPE INDICATOR.
                                ; 0=NUMERIC 1=STRING.
intflg: .res 1                  ; TELLS IF INTEGER.
dores:  .res 1                  ; WHETHER CAN OR CAN'T CRUNCH RES'D WORDS.
                                ; TURNED ON WHEN "DATA"
                                ; BEING SCANNED BY CRUNCH SO UNQUOTED
                                ; STRINGS WON'T BE CRUNCHED.
garbfl = dores                  ; WHETHER TO DO GARBAGE COLLECTION.
subflg: .res 1                  ; FLAG WHETHER SUB'D VARIABLE ALLOWED.
                                ; "FOR" AND USER-DEFINED FUNCTION
                                ; POINTER FETCHING TURN
                                ; THIS ON BEFORE CALLING "PTRGET"
                                ; SO ARRAYS WON'T BE DETECTED.
                                ; "STKINI" AND "PTRGET" CLEAR IT.
                                ; ALSO DISALLOWS INTEGERS THERE.
inpflg: .res 1                  ; FLAGS WHETHER WE ARE DOING "INPUT"
                                ; OR "READ".
tansgn: .res 1                  ; USED IN DETERMINING SIGN OF TANGENT.
cntwfl: .res 1                  ; SUPPRESS OUTPUT FLAG.
                                ; NON-ZERO MEANS SUPPRESS.
                                ; RESET BY "INPUT", READY AND ERRORS.
                                ; COMPLEMENTED BY INPUT OF ^O.

; --- RAM DEALING WITH TERMINAL HANDLING ---:
channl: .res 1                  ; HOLDS CHANNEL NUMBER.
linwid: .res 1                  ; LENGTH OF LINE (WIDTH).
ncmwid: .res 1                  ; POSITION BEYOND WHICH THERE ARE
                                ; NO MORE FIELDS.
linnum: .res 1                  ; LOCATION TO STORE LINE NUMBER BEFORE BUF
                                ; SO THAT "BLTUC" CAN STORE IT ALL AWAY AT ONCE.
        .res 1                  ; A COMMA (PRELOAD OR FROM ROM)
                                ; USED BY INPUT STATEMENT SINCE THE
                                ; DATA POINTER ALWAYS STARTS ON A
                                ; COMMA OR TERMINATOR.

; --- STORAGE FOR TEMPORARY THINGS ---:
temppt: .res 1                  ; POINTER AT FIRST FREE TEMP DESCRIPTOR.
                                ; INITIALIZED TO POINT TO TEMPST.
lastpt: .res 2                  ; POINTER TO LAST-USED STRING TEMPORARY.
tempst: .res STRSIZ*NUMTMP      ; STORAGE FOR NUMTMP TEMP DESCRIPTORS.
index1: .res 2                  ; INDEXES.
index = index1
index2: .res 2
resho:  .res 1                  ; RESULT OF MULTIPLIER AND DIVIDER.
resmoh: .res 1                  ; ONE MORE BYTE.
resmo:  .res 1
reslo:  .res 1
addend = resmo                  ; TEMPORARY USED BY "UMULT".
        .res 1                  ; OVERFLOW FOR RES.

; --- POINTERS INTO DYNAMIC DATA STRUCTURES ---;
txttab: .res 2                  ; POINTER TO BEGINNING OF TEXT.
                                ; DOESN'T CHANGE AFTER BEING
                                ; SETUP BY "INIT".
vartab: .res 2                  ; POINTER TO START OF SIMPLE
                                ; VARIABLE SPACE.
                                ; UPDATED WHENEVER THE SIZE OF THE
                                ; PROGRAM CHANGES, SET TO [TXTTAB]
                                ; BY "SCRATCH" ("NEW").
arytab: .res 2                  ; POINTER TO BEGINNING OF ARRAY
                                ; TABLE.
                                ; INCREMENTED BY 6 WHENEVER
                                ; A NEW SIMPLE VARIABLE IS FOUND, AND
                                ; SET TO [VARTAB] BY "CLEARC".
strend: .res 2                  ; END OF STORAGE IN USE.
                                ; INCREASED WHENEVER A NEW ARRAY
                                ; OR SIMPLE VARIABLE IS ENCOUNTERED.
                                ; SET TO [VARTAB] BY "CLEARC".
fretop: .res 2                  ; TOP OF STRING FREE SPACE.
frespc: .res 2                  ; POINTER TO NEW STRING.
memsiz: .res 2                  ; HIGHEST LOCATION IN MEMORY.

; --- LINE NUMBERS AND TEXTUAL POINTERS ---:
curlin: .res 2                  ; CURRENT LINE #.
                                ; SET TO 0,255 FOR DIRECT STATEMENTS.
oldlin: .res 2                  ; OLD LINE NUMBER (SETUP BY ^C,"STOP"
                                ; OR "END" IN A PROGRAM).
poker = linnum                  ; SET UP LOCATION USED BY POKE.
                                ; TEMPORARY FOR INPUT AND READ CODE
oldtxt: .res 2                  ; OLD TEXT POINTER.
                                ; POINTS AT STATEMENT TO BE EXEC'D NEXT.
datlin: .res 2                  ; DATA LINE # -- REMEMBER FOR ERRORS.
datptr: .res 2                  ; POINTER TO DATA. INITIALIZED TO POINT
                                ; AT THE ZERO IN FRONT OF [TXTTAB]
                                ; BY "RESTORE" WHICH IS CALLED BY "CLEARC".
                                ; UPDATED BY EXECUTION OF A "READ".
inpptr: .res 2                  ; THIS REMEMBERS WHERE INPUT IS COMING FROM.

; --- STUFF USED IN EVALUATIONS ---:
varnam: .res 2                  ; VARIABLE'S NAME IS STORED HERE.
varpnt: .res 2                  ; POINTER TO VARIABLE IN MEMORY.
fdecpt = varpnt                 ; POINTER INTO POWER OF TENS OF "FOUT".
forpnt: .res 2                  ; A VARIABLE'S POINTER FOR "FOR" LOOPS
                                ; AND "LET" STATEMENTS.
lstpnt = forpnt                 ; PNTR TO LIST STRING.
andmsk = forpnt                 ; THE MASK USED BY WAIT FOR ANDING.
eormsk = forpnt+1               ; THE MASK FOR EORING IN WAIT.
opptr:  .res 2                  ; POINTER TO CURRENT OP'S ENTRY IN "OPTAB".
vartxt = opptr                  ; POINTER INTO LIST OF VARIABLES.
opmask: .res 1                  ; MASK CREATED BY CURRENT OPERATOR.
domask = tansgn                 ; MASK IN USE BY RELATION OPERATIONS.
defpnt: .res 2                  ; POINTER USED IN FUNCTION DEFINITION.
grbpnt = defpnt                 ; ANOTHER USED IN GARBAGE COLLECTION.
dscpnt: .res 2                  ; POINTER TO A STRING DESCRIPTOR.
        .res 1                  ; FOR TEMPF3.
four6:  .res 1                  ; VARIABLE CONSTANT USED BY GARB COLLECT.

; --- ET CETERA ---:
jmper:  .res 3                  ; jmp 60000
size = jmper+1
oldov = jmper+2                 ; THE OLD OVERFLOW.
tempf3 = defpnt                 ; A THIRD FAC TEMPORARY (4 BYTES).
tempf1: .res 1                  ; FOR TEMPF1S EXTRA BYTE.
highds: .res 2                  ; DESINATION OF HIGHEST ELEMENT IN BLT.
hightr: .res 2                  ; SOURCE OF HIGHEST ELEMENT TO MOVE.
tempf2: .res 1                  ; FOR TEMPF2S EXTRA BYTE.
lowds:  .res 2                  ; LOCATION OF LAST BYTE TRANSFERRED INTO.
lowtr:  .res 2                  ; LAST THING TO MOVE IN BLT.
arypnt = highds                 ; A POINTER USED IN ARRAY BUILDING.
grbtop = lowtr                  ; A POINTER USED IN GARBAGE COLLECTION.
deccnt = lowds                  ; NUMBER OF PLACES BEFORE DECIMAL POINT.
tenexp = lowds+1                ; HAS A DPT BEEN INPUT?
dptflg = lowtr                  ; BASE TEN EXPONENT.
expsgn = lowtr+1                ; SIGN OF BASE TEN EXPONENT.

; --- THE FLOATING ACCUMULATOR ---:
fac:
facexp: .res 1
facho:  .res 1                  ; MOST SIGNIFICANT BYTE OF MANTISSA.
facmoh: .res 1                  ; ONE MORE.
facmo:  .res 1                  ; MIDDLE ORDER OF MANTISSA.
faclo:  .res 1                  ; LEAST SIG BYTE OF MANTISSA.
facsgn: .res 1                  ; SIGN OF FAC (0 OR -1) WHEN UNPACKED.
sgnflg: .res 1                  ; SIGN OF FAC IS PRESERVED BERE BY "FIN".
degree = sgnflg                 ; A COUNT USED BY POLYNOMIALS.
dsctmp = fac                    ; THIS IS WHERE TEMP DESCS ARE BUILT.
indice = facmo                  ; INDICE IS SET UP HERE BY "QINT".
bits:   .res 1                  ; SOMETHING FOR "SHIFTR" TO USE.

; --- THE FLOATING ARGUMENT (UNPACKED) ---:
argexp: .res 1
argho:  .res 1
argmoh: .res 1
argmo:  .res 1
arglo:  .res 1
argsgn: .res 1

arisgn: .res 1                  ; A SIGN REFLECTING THE RESULT.
facov:  .res 1                  ; OVERFLOW BYTE OF THE FAC.
strng1 = arisgn                 ; POINTER TO A STRING OR DESCRIPTOR.

fbufpt: .res 2                  ; POINTER INTO FBUFFR USED BY FOUT.
bufptr = fbufpt                 ; POINTER TO BUF USED BY "CRUNCH".
strng2 = fbufpt                 ; POINTER TO STRING OR DESC.
polypt = fbufpt                 ; POINTER INTO POLYNOMIAL COEFFICIENTS.
curtol = fbufpt                 ; ABSOLUTE LINEAR INDEX IS FORMED HERE.

; ----------------------------------------------------------------------
; RAM CODE.
; ----------------------------------------------------------------------

; THIS CODE GETS CHANGED THROUGHOUT EXECUTION.
; IT IS MADE TO BE FAST THIS WAY.
; ALSO, [X] AND [Y] ARE NOT DISTURBED
;
; "CHRGET" USING [TXTPTR] AS THE CURRENT TEXT PNTR
; FETCHES A NEW CHARACTER INTO ACCA AFTER INCREMENTING [TXTPTR]
; AND SETS CONDITION CODES ACCORDING TO WHAT'S IN ACCA.
; NOT C= NUMERIC   ("0" THRU "9")
; Z= ":" OR END-OF-LINE (A NULL)
;
; [ACCA] = NEW CHAR.
; [TXTPTR]=[TXTPTR]+1
;
; THE FOLLOWING EXISTS IN ROM IF ROM EXISTS AND IS LOADED
; DOWN HERE BY INIT. OTHERWISE IT IS JUST LOADED INTO THIS
; RAM LIKE ALL THE REST OF RAM IS LOADED.
;
chrget: .res 2                  ; inc chrget+7, INCREMENT THE WHOLE TXTPTR.
        .res 2                  ; bne chrgot
        .res 2                  ; inc chrget+8
chrgot: .res 3                  ; lda 60000, A LOAD WITH AN EXT ADDR.
txtptr = chrgot+1
        .res 2                  ; cmp #' ', SKIP SPACES.
        .res 2                  ; beq chrget
qnum:   .res 2                  ; cmp #':', IS IT A ":"?
        .res 2                  ; bcs chrrts, IT IS .GE. ":"
        .res 1                  ; sec
        .res 2                  ; sbc #'0', ALL CHARS .GT. "9" HAVE RET'D SO
        .res 1                  ; sec
        .res 2                  ; sbc #256-'0', SEE IF NUMERIC.
                                ; TURN CARRY ON IF NUMERIC.
                                ; ALSO, SETZ IF NULL.
chrrts: .res 1                  ; rts, RETURN TO CALLER.

rndx:   .res 1                  ; LOADED OR FROM ROM.
        .res 1                  ; THE INITIAL RANDOM NUMBER.
        .res 1
        .res 1
        .res 1                  ; ONE MORE BYTE.

lofbuf = $FF                    ; THE LOW FAC BUFFER. COPYABLE.
; ---  PAGE ZERO/ONE BOUNDARY ---.
                                ; MUST HAVE 13 CONTIGUOUS BYTES.
fbuffr = $0100                  ; BUFFER FOR "FOUT".
                                ; ON PAGE 1 SO THAT STRING IS NOT COPIED.

; STACK IS LOCATED HERE. IE FROM THE END OF FBUFFR TO STKEND.
