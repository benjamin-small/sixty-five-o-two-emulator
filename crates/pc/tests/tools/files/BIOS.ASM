; BIOS: ask the BIOS for one thing after another, and write what it answers and what became of
; the screen.

        .MODEL SMALL
        .STACK 512

ASK     MACRO   number, a, b, c, d
        DB      number
        DW      a, b, c, d
        ENDM

        .DATA
INCLUDE REPORT.INC
; What to ask: an interrupt, and AX, BX, CX and DX. ES:BP leads to the text below.
requests LABEL BYTE
        ASK     10h, 0003h, 0, 0, 0             ; text
        ASK     10h, 0F00h, 0, 0, 0
        ASK     10h, 0300h, 0, 0, 0
        ASK     10h, 0200h, 0, 0, 0503h         ; move the cursor, and write
        ASK     10h, 0941h, 001Eh, 5, 0
        ASK     10h, 0A42h, 0070h, 2, 0
        ASK     10h, 0800h, 0, 0, 0
        ASK     10h, 0E43h, 0007h, 0, 0
        ASK     10h, 0E0Dh, 0, 0, 0
        ASK     10h, 0E0Ah, 0, 0, 0
        ASK     10h, 0E08h, 0, 0, 0
        ASK     10h, 0E44h, 0, 0, 0
        ASK     10h, 0E08h, 0, 0, 0
        ASK     10h, 0300h, 0, 0, 0
        ASK     10h, 1300h, 004Fh, 9, 0A02h     ; a text, in its four ways
        ASK     10h, 0300h, 0, 0, 0
        ASK     10h, 1301h, 002Fh, 9, 0B4Ch
        ASK     10h, 0300h, 0, 0, 0
        ASK     10h, 1302h, 0, 4, 0D02h
        ASK     10h, 1303h, 0, 4, 0D0Ch
        ASK     10h, 0300h, 0, 0, 0
        ASK     10h, 0601h, 1700h, 0201h, 0C20h ; scroll
        ASK     10h, 0702h, 3100h, 0305h, 0D4Fh
        ASK     10h, 0600h, 5200h, 0101h, 0305h
        ASK     10h, 0200h, 0, 0, 184Fh         ; the last place on the screen
        ASK     10h, 0E45h, 0, 0, 0
        ASK     10h, 0300h, 0, 0, 0
        ASK     10h, 0E0Ah, 0, 0, 0
        ASK     10h, 0200h, 0100h, 0, 0102h     ; another page
        ASK     10h, 0946h, 0133h, 3, 0
        ASK     10h, 0501h, 0, 0, 0
        ASK     10h, 0F00h, 0, 0, 0
        ASK     10h, 0E47h, 0, 0, 0
        ASK     10h, 0300h, 0100h, 0, 0
        ASK     10h, 0500h, 0, 0, 0
        ASK     10h, 0100h, 0, 0607h, 0         ; the cursor's shape
        ASK     10h, 0100h, 0, 0007h, 0
        ASK     10h, 0100h, 0, 2000h, 0
        ASK     10h, 0100h, 0, 0506h, 0
        ASK     10h, 0100h, 0, 0B0Ch, 0
        ASK     10h, 0100h, 0, 0304h, 0
        ASK     10h, 0100h, 0, 00107h, 0
        ASK     10h, 0100h, 0, 00307h, 0
        ASK     10h, 0100h, 0, 00407h, 0
        ASK     10h, 0100h, 0, 00507h, 0
        ASK     10h, 0100h, 0, 00707h, 0
        ASK     10h, 0100h, 0, 00003h, 0
        ASK     10h, 0100h, 0, 00004h, 0
        ASK     10h, 0100h, 0, 00002h, 0
        ASK     10h, 0100h, 0, 00305h, 0
        ASK     10h, 0100h, 0, 00306h, 0
        ASK     10h, 0100h, 0, 00206h, 0
        ASK     10h, 0100h, 0, 0080Fh, 0
        ASK     10h, 0100h, 0, 00D0Eh, 0
        ASK     10h, 0100h, 0, 0000Fh, 0
        ASK     10h, 0100h, 0, 00C0Fh, 0
        ASK     10h, 0100h, 0, 00A0Fh, 0
        ASK     10h, 0100h, 0, 00010h, 0
        ASK     10h, 0100h, 0, 00702h, 0
        ASK     10h, 0100h, 0, 00F03h, 0
        ASK     10h, 0100h, 0, 00E0Fh, 0
        ASK     10h, 0100h, 0, 00F0Fh, 0
        ASK     10h, 0100h, 0, 02607h, 0
        ASK     10h, 0100h, 0, 04607h, 0
        ASK     10h, 0100h, 0, 00008h, 0
        ASK     10h, 0100h, 0, 00109h, 0
        ASK     10h, 0100h, 0, 00607h, 0
        ASK     10h, 1A00h, 0, 0, 0             ; the card
        ASK     10h, 1200h, 0010h, 0, 0
        ASK     10h, 1130h, 0100h, 0, 0
        ASK     10h, 1112h, 0, 0, 0             ; 50 rows
        ASK     10h, 0100h, 0, 0607h, 0
        ASK     10h, 0200h, 0, 0, 314Fh
        ASK     10h, 0E48h, 0, 0, 0
        ASK     10h, 0E49h, 0, 0, 0
        ASK     10h, 0001h, 0, 0, 0             ; 40 columns
        ASK     10h, 0200h, 0, 0, 0227h
        ASK     10h, 0E4Ah, 0, 0, 0
        ASK     10h, 0E4Bh, 0, 0, 0
        ASK     10h, 0083h, 0, 0, 0             ; and back without clearing
        ASK     10h, 0F00h, 0, 0, 0
        ASK     10h, 0003h, 0, 0, 0
        ASK     10h, 1003h, 0, 0, 0             ; colors
        ASK     10h, 1000h, 3A05h, 0, 0
        ASK     10h, 1007h, 0005h, 0, 0
        ASK     10h, 1001h, 0400h, 0, 0
        ASK     10h, 1008h, 0, 0, 0
        ASK     10h, 1010h, 0007h, 1122h, 3300h
        ASK     10h, 1015h, 0007h, 0, 0
        ASK     10h, 101Ah, 0, 0, 0
        ASK     10h, 1121h, 0, 8, 0             ; our own shapes, and those of 128 and up
        ASK     0FFh, 8, 0, 0, 0
        ASK     10h, 0004h, 0, 0, 0             ; four colors
        ASK     10h, 0F00h, 0, 0, 0
        ASK     0FFh, 8, 0, 0, 0
        ASK     10h, 0200h, 0, 0, 0203h
        ASK     10h, 0941h, 0002h, 3, 0
        ASK     10h, 0991h, 0001h, 2, 0
        ASK     10h, 0A43h, 0083h, 1, 0
        ASK     10h, 0E44h, 0003h, 0, 0
        ASK     10h, 0C02h, 0, 17, 33
        ASK     10h, 0C83h, 0, 17, 33
        ASK     10h, 0D00h, 0, 17, 33
        ASK     10h, 0D00h, 0, 27, 18
        ASK     10h, 0601h, 0055h, 0, 1827h
        ASK     10h, 0702h, 5500h, 0102h, 1020h
        ASK     10h, 0B00h, 0011h, 0, 0
        ASK     10h, 0B00h, 0101h, 0, 0
        ASK     10h, 0B00h, 0100h, 0, 0
        ASK     10h, 0006h, 0, 0, 0             ; two colors
        ASK     0FFh, 8, 0, 0, 0
        ASK     10h, 0200h, 0, 0, 0305h
        ASK     10h, 0951h, 0001h, 4, 0
        ASK     10h, 0C01h, 0, 611, 151
        ASK     10h, 0D00h, 0, 611, 151
        ASK     10h, 0602h, 0, 0, 184Fh
        ASK     10h, 000Dh, 0, 0, 0             ; sixteen
        ASK     0FFh, 8, 0, 0, 0
        ASK     10h, 0200h, 0, 0, 0406h
        ASK     10h, 0961h, 000Bh, 3, 0
        ASK     10h, 0962h, 008Dh, 1, 0
        ASK     10h, 0C0Eh, 0, 200, 100
        ASK     10h, 0D00h, 0, 200, 100
        ASK     10h, 0C8Bh, 0, 200, 100
        ASK     10h, 0D00h, 0, 200, 100
        ASK     10h, 0601h, 0600h, 0002h, 1810h
        ASK     10h, 0200h, 0100h, 0, 0201h
        ASK     10h, 0963h, 0105h, 2, 0
        ASK     10h, 0C04h, 0100h, 7, 9
        ASK     10h, 0D00h, 0100h, 7, 9
        ASK     10h, 0501h, 0, 0, 0
        ASK     10h, 0F00h, 0, 0, 0
        ASK     10h, 0010h, 0, 0, 0
        ASK     0FFh, 14, 0, 0, 0
        ASK     10h, 0200h, 0, 0, 0406h
        ASK     10h, 0964h, 0009h, 3, 0
        ASK     10h, 0701h, 0300h, 0301h, 0811h
        ASK     10h, 0012h, 0, 0, 0
        ASK     0FFh, 16, 0, 0, 0
        ASK     10h, 1130h, 0100h, 0, 0
        ASK     10h, 0200h, 0, 0, 1D00h
        ASK     10h, 0E65h, 000Ch, 0, 0
        ASK     10h, 0E0Ah, 0, 0, 0
        ASK     10h, 0C07h, 0, 639, 479
        ASK     10h, 0D00h, 0, 639, 479
        ASK     10h, 0013h, 0, 0, 0             ; 256
        ASK     0FFh, 8, 0, 0, 0
        ASK     10h, 0200h, 0, 0, 0506h
        ASK     10h, 0966h, 0040h, 3, 0
        ASK     10h, 0967h, 00C5h, 1, 0
        ASK     10h, 0C99h, 0, 300, 150
        ASK     10h, 0D00h, 0, 300, 150
        ASK     10h, 0601h, 2200h, 0002h, 1810h
        ASK     10h, 0F00h, 0, 0, 0
        ASK     10h, 0003h, 0, 0, 0
        ASK     16h, 0100h, 0, 0, 0             ; keys
        ASK     16h, 0500h, 0, 1E61h, 0
        ASK     16h, 0500h, 0, 48E0h, 0
        ASK     16h, 0500h, 0, 8500h, 0
        ASK     16h, 0500h, 0, 0E00Dh, 0
        ASK     16h, 0500h, 0, 3B00h, 0
        ASK     16h, 0100h, 0, 0, 0
        ASK     16h, 1100h, 0, 0, 0
        ASK     16h, 0000h, 0, 0, 0
        ASK     16h, 0100h, 0, 0, 0
        ASK     16h, 0000h, 0, 0, 0
        ASK     16h, 1100h, 0, 0, 0
        ASK     16h, 1000h, 0, 0, 0
        ASK     16h, 0000h, 0, 0, 0
        ASK     16h, 1000h, 0, 0, 0
        ASK     16h, 1100h, 0, 0, 0
        ASK     16h, 0200h, 0, 0, 0
        ASK     16h, 1200h, 0, 0, 0
        ASK     16h, 0500h, 0, 4800h, 0         ; and through DOS
        ASK     16h, 0500h, 0, 1071h, 0
        ASK     21h, 0B00h, 0, 0, 0
        ASK     21h, 0800h, 0, 0, 0
        ASK     21h, 0B00h, 0, 0, 0
        ASK     21h, 0800h, 0, 0, 0
        ASK     21h, 0800h, 0, 0, 0
        ASK     21h, 0B00h, 0, 0, 0
        ASK     12h, 0, 0, 0, 0                 ; how much memory there is
        ASK     15h, 8800h, 0, 0, 0             ; how much memory is above 1 MB
        ASK     0, 0, 0, 0, 0

message DB 'Pets: cat'
flags   DW ?
shapes  DB 4096 DUP (?)         ; so tall as the tallest letters

        .CODE
; Make shapes that no font has, as each PC's own differ. AX is how many lines each has.
; Letters from 128 on are where INT 1Fh says, in the oldest graphics modes.
use_shapes PROC NEAR
        push    ds
        pop     es
        mov     cx, ax
        mov     di, OFFSET shapes
        push    cx
        mov     ax, 256
        mul     cx
        mov     cx, ax
        mov     ax, 0
next_line:
        add     ax, 7363
        mov     dl, ah
        xor     dl, al
        xchg    al, dl
        stosb
        xchg    al, dl
        loop    next_line
        pop     cx
        mov     bx, 0           ; as many rows as DL says
        mov     ah, 0
        push    cx
        push    ds
        mov     ax, 40h
        mov     ds, ax
        mov     dl, ds:[84h]
        inc     dl
        pop     ds
        pop     cx
        mov     bp, OFFSET shapes
        mov     ax, 1121h
        int     10h
        mov     bp, OFFSET shapes + 1024
        mov     ax, 1120h
        int     10h
        ret
use_shapes ENDP

; Add all 64 KB of one plane, or of the text and the oldest modes' window, into BX.
sum_window PROC NEAR
        xor     si, si
next_word:
        lods    WORD PTR es:[si]
        rol     bx, 1
        add     bx, ax
        loop    next_word
        ret
sum_window ENDP

; Add a number that stands for the whole picture to the line.
add_picture PROC NEAR
        push    es
        xor     bx, bx
        mov     ax, 40h
        mov     es, ax
        mov     al, es:[49h]
        cmp     al, 7
        jae     has_planes
        mov     ax, 0B800h
        mov     es, ax
        mov     cx, 2000h       ; two pages, or a picture
        call    sum_window
        jmp     summed
has_planes:
        push    ax
        mov     ax, 0A000h
        mov     es, ax
        pop     ax
        cmp     al, 13h
        jne     four
        mov     cx, 32000
        call    sum_window
        jmp     summed
four:   mov     dx, 3CEh
        mov     ax, 0005h
        out     dx, ax
        mov     ax, 0004h
next_plane:
        out     dx, ax
        push    ax
        mov     cx, 8000h
        call    sum_window
        pop     ax
        inc     ah
        cmp     ah, 4
        jb      next_plane
        mov     ax, 0004h
        out     dx, ax
summed: mov     ax, bx
        call    add_word
        pop     es
        ret
add_picture ENDP

; Add what the card says about the picture's start, the cursor, and the letters.
add_registers PROC NEAR
        mov     dx, 3D4h
        mov     ah, 9
next_register:
        mov     al, ah
        out     dx, al
        inc     dx
        in      al, dx
        dec     dx
        call    add_byte
        inc     ah
        cmp     ah, 16
        jb      next_register
        ret
add_registers ENDP

start:  mov     ax, @DATA
        mov     ds, ax
        mov     es, ax
        cld
        mov     si, OFFSET requests
next_request:
        lodsb
        or      al, al
        jnz     do_ask
        jmp     finish
do_ask: mov     BYTE PTR cs:asks + 1, al
        call    add_byte
        lodsw
        call    add_word
        push    ax
        lodsw
        mov     bx, ax
        lodsw
        mov     cx, ax
        lodsw
        mov     dx, ax
        pop     ax
        push    si
        cmp     BYTE PTR cs:asks + 1, 0FFh
        jne     do_int
        call    use_shapes
        call    end_line
        jmp     asked
do_int: mov     bp, OFFSET message
        jmp     SHORT asks      ; so that no processor has the old number
asks:   int     10h
        pushf
        pop     flags
        cld
        push    ax
        mov     al, '='
        call    add_letter
        pop     ax
        call    add_word
        mov     ax, bx
        call    add_word
        mov     ax, cx
        call    add_word
        mov     ax, dx
        call    add_word
        mov     ax, flags
        and     al, 41h         ; the zero flag and the carry flag
        call    add_byte
        cmp     BYTE PTR cs:asks + 1, 10h
        jne     no_picture
        call    add_registers
        call    add_picture
no_picture:
        call    end_line
        push    ds
        pop     es
asked:  pop     si
        jmp     next_request

finish: mov     ax, 4C00h
        int     21h
        END     start
