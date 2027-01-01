; The timer and the keyboard. Each interrupts the processor, which then runs the routine
; whose address is in a table at the very start of memory. The BIOS has one for each. We put
; our own there, and have to put the BIOS's back before we leave, or the PC would jump into
; whatever program comes next.

PUBLIC  turns_due, held, pressed, old_timer, old_keyboard, on_timer, on_key
SET_ENTRY       EQU 25h         ; asks DOS to change where an interrupt leads
GET_ENTRY       EQU 35h         ; or where it leads now
TIMER_ENTRY     EQU 08h
KEYBOARD_ENTRY  EQU 09h
FINISHED        EQU 20h         ; tells the interrupt chip, at port 20h, to let more come

; The timer chip counts down from a number, 1,193,182 times a second, and interrupts at 0.
TIMER_FROM      EQU 23864       ; 50 times a second
MOST_TURNS      EQU 8           ; how many to catch up with after one picture

ESCAPE          EQU 1           ; the numbers of keys, as the keyboard sends them
UP              EQU 48h
LEFT            EQU 4Bh
RIGHT           EQU 4Dh
DOWN            EQU 50h

        .DATA
turns_due       DW 0            ; the timer counts these up, and the game down
bios_part       DW 0            ; how far the BIOS's own clock is behind, in counts
held            DB 128 DUP (0)  ; for each key: 1 while it is down
pressed         DB 0            ; the last key that went down. The game sets it back to 0

        .CODE
; In the segment of code, where a routine finds them whatever DS is.
old_timer       DD ?
old_keyboard    DD ?

take_machine PROC
        mov     ax, GET_ENTRY * 256 + TIMER_ENTRY
        int     21h             ; ES:BX = where it leads now
        mov     WORD PTR cs:old_timer, bx
        mov     WORD PTR cs:old_timer + 2, es
        mov     ax, GET_ENTRY * 256 + KEYBOARD_ENTRY
        int     21h
        mov     WORD PTR cs:old_keyboard, bx
        mov     WORD PTR cs:old_keyboard + 2, es
        push    ds
        push    cs
        pop     ds              ; DOS wants the new address in DS:DX
        mov     dx, OFFSET on_timer
        mov     ax, SET_ENTRY * 256 + TIMER_ENTRY
        int     21h
        mov     dx, OFFSET on_key
        mov     ax, SET_ENTRY * 256 + KEYBOARD_ENTRY
        int     21h
        pop     ds
        mov     bx, TIMER_FROM
        call    set_timer
        ret
take_machine ENDP

give_back_machine PROC
        xor     bx, bx          ; 0 stands for 65,536, which gives the usual 18.2 a second
        call    set_timer
        push    ds
        lds     dx, cs:old_timer
        mov     ax, SET_ENTRY * 256 + TIMER_ENTRY
        int     21h
        lds     dx, cs:old_keyboard
        mov     ax, SET_ENTRY * 256 + KEYBOARD_ENTRY
        int     21h
        pop     ds
        ret
give_back_machine ENDP

; Have the timer count from BX.
set_timer PROC
        mov     al, 36h         ; channel 0, both halves of a number, again and again
        out     43h, al
        mov     al, bl
        out     40h, al
        mov     al, bh
        out     40h, al
        ret
set_timer ENDP

; This runs 50 times a second, in the middle of whatever the game is doing. So it has to
; leave every register as it was, and be quick.
on_timer PROC FAR
        push    ax
        push    ds
        mov     ax, @DATA
        mov     ds, ax
        inc     turns_due
; The BIOS keeps the time of day by counting its interrupts, and it expects one for every
; 65,536 counts. A sum of our counts goes past 65,535 just as often.
        add     bios_part, TIMER_FROM
        pop     ds
        jc      for_bios_too
        mov     al, FINISHED
        out     20h, al
        pop     ax
        iret
for_bios_too:
        pop     ax
        jmp     cs:old_timer    ; it says FINISHED, and returns for us
on_timer ENDP

; This runs when a key goes down or comes up. Port 60h has the key's number, with 80h added if
; it came up. Arrow keys send E0h first, which looks like a key 60h coming up. There is none,
; so that does no harm.
on_key  PROC FAR
        push    ax
        push    bx
        push    ds
        mov     ax, @DATA
        mov     ds, ax
        in      al, 60h
        mov     bl, al
        and     bx, 7Fh
        test    al, 80h
        jnz     came_up
        cmp     held[bx], 0
        jne     key_done        ; a key that is held repeats
        mov     held[bx], 1
        mov     pressed, al
        jmp     SHORT key_done
came_up:
        mov     held[bx], 0
key_done:
        mov     al, FINISHED
        out     20h, al
        pop     ds
        pop     bx
        pop     ax
        iret
on_key  ENDP
