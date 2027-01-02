; LINE20: switch address line 20 in the two ways that a PC has, and write what becomes of it.
; For each: bit 1 of port 92h, bit 1 of what the keyboard's chip answers, and whether a write at
; 1 MB arrives at 0.

        .MODEL SMALL
        .STACK 512

        .DATA
INCLUDE REPORT.INC

        .CODE

; Wait until the keyboard's chip has room for a command.
wait_for_room PROC NEAR
        in      al, 64h
        test    al, 2
        jnz     wait_for_room
        ret
wait_for_room ENDP

; Switch the line by way of the keyboard's chip, with the number in AH.
switch_by_chip PROC NEAR
        cli
        call    wait_for_room
        mov     al, 0D1h
        out     64h, al
        call    wait_for_room
        mov     al, ah
        out     60h, al
        call    wait_for_room
        sti
        ret
switch_by_chip ENDP

look    PROC NEAR
        in      al, 92h
        and     al, 2
        call    add_byte
        cli
        call    wait_for_room
        mov     al, 0D0h
        out     64h, al
no_answer:
        in      al, 64h
        test    al, 1
        jz      no_answer
        in      al, 60h
        sti
        and     al, 2
        call    add_byte
        xor     ax, ax
        mov     es, ax
        mov     bx, es:[0]
        mov     ax, 0FFFFh
        mov     es, ax
        mov     WORD PTR es:[10h], 1234h
        xor     ax, ax
        mov     es, ax
        cmp     WORD PTR es:[0], 1234h
        mov     es:[0], bx
        mov     al, 0
        jne     is_apart
        inc     al
is_apart:
        call    add_byte
        call    end_line
        ret
look    ENDP

start:  mov     ax, @DATA
        mov     ds, ax
        call    look
        in      al, 92h
        or      al, 2
        out     92h, al
        call    look
        in      al, 92h
        and     al, 0FDh
        out     92h, al
        call    look
        mov     ah, 0DFh
        call    switch_by_chip
        call    look
        mov     ah, 0DDh
        call    switch_by_chip
        call    look
        mov     ax, 4C00h
        int     21h
        END     start
