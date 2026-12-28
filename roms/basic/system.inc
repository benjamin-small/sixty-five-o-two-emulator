; The C64's own software, the KERNAL: routines it offers, and what it keeps in
; memory.
;
; C64: Microsoft's names, with the C64's addresses. The routines from $FFC0 are
; where the PET had them, but it had four more, for LOAD, SAVE, VERIFY and SYS.

RAMLOC = $0800                  ; Where programs are kept
SCREEN = $0400                  ; What the screen shows, 40 characters to a row

cqoin = $FFC6                   ; OPEN CHANNEL FOR INPUT
cqoout = $FFC9                  ; The same for output
cqcchn = $FFCC                  ; Back to the keyboard and screen
cqinch = $FFCF                  ; INCHR'S CALL TO GET A CHARACTER
outch = $FFD2                   ; Print a character
cqstop = $FFE1                  ; Is the STOP key down?
czgetl = $FFE4                  ; CALL POINT FOR "GET"
cqcall = $FFE7                  ; CLOSE ALL CHANNELS

cqtimr = $A0                    ; The clock, in sixtieths of a second
cqstat = $90                    ; How the last input or output went
trmpos = $D3                    ; The cursor's column
cqhtim = $DC04                  ; A chip's two timers, each a word counting down

; C64: these are ours.
sys_a = $030C                   ; SYS puts these in the registers, and then puts
sys_x = $030D                   ; the registers here
sys_y = $030E
sys_flags = $030F
usrpok = $0310                  ; A JMP to USR's routine. It was in page zero
brk_vector = $0316              ; Where the KERNAL goes at a BRK
nmi_vector = $0318              ; and when RESTORE is pressed
reset_screen = $FF81
reset_chips = $FF84
reset_vectors = $FF8A
