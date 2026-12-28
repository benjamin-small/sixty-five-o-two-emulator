; The machine's own software: routines it offers, and what it keeps in memory.

RAMLOC = $0800                  ; Where programs are kept
ROMLOC = $7D9D                  ; Where BASIC is

cqopen = $FFC0
cqclos = $FFC3
cqoin = $FFC6                   ; OPEN CHANNEL FOR INPUT
cqoout = $FFC9
cqcchn = $FFCC
cqinch = $FFCF                  ; INCHR'S CALL TO GET A CHARACTER
outch = $FFD2
cqload = $FFD5
cqsave = $FFD8
cqverf = $FFDB
cqsys = $FFDE
iscntc = $FFE1
czgetl = $FFE4                  ; CALL POINT FOR "GET"
cqcall = $FFE7                  ; CLOSE ALL CHANNELS

cqtimr = $8D
cqstat = $96
trmpos = $C6
cqhtim = $E844
