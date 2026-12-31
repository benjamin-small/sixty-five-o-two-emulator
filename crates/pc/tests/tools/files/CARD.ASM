; CARD: what is in the video card's registers in each of the BIOS's modes, and what happens to
; its memory when a program writes and reads with all kinds of settings.

        .MODEL SMALL
        .STACK 512
        .DATA
INCLUDE REPORT.INC
modes           DB 0, 1, 2, 3, 4, 5, 6, 0Dh, 0Eh, 10h, 11h, 12h, 13h, 0FFh
rounds          DW ?

        .CODE
; Add CX registers to the line. DX is the port that chooses one.
add_registers PROC NEAR
        xor     ah, ah
next_register:
        mov     al, ah
        out     dx, al
        inc     dx
        in      al, dx
        dec     dx
        call    add_byte
        inc     ah
        loop    next_register
        call    end_line
        ret
add_registers ENDP

; The registers and colors of mode AL.
show_mode PROC NEAR
        call    add_byte
        xor     ah, ah
        int     10h
        mov     dx, 3CCh
        in      al, dx
        call    add_byte
        call    end_line
        mov     dx, 3C4h
        mov     cx, 5
        call    add_registers
        mov     dx, 3D4h
        mov     cx, 25
        call    add_registers
        mov     dx, 3CEh
        mov     cx, 9
        call    add_registers
        xor     bx, bx
next_attribute:
        mov     dx, 3DAh        ; so that 3C0h takes a number next
        in      al, dx
        mov     dx, 3C0h
        mov     al, bl
        out     dx, al
        inc     dx
        in      al, dx
        call    add_byte
        inc     bx
        cmp     bx, 21
        jb      next_attribute
        call    end_line
        mov     dx, 3DAh
        in      al, dx
        mov     dx, 3C0h
        mov     al, 20h         ; show the picture again
        out     dx, al
        ; The colors.
        mov     dx, 3C7h
        xor     al, al
        out     dx, al
        mov     dx, 3C9h
        mov     bx, 16
next_colors:
        mov     cx, 48
next_part:
        in      al, dx
        call    add_byte
        loop    next_part
        call    end_line
        dec     bx
        jnz     next_colors
        ; What the BIOS notes.
        push    ds
        mov     ax, 40h
        mov     ds, ax
        mov     si, 49h
        mov     cx, 1Eh
        call    add_notes
        mov     si, 84h
        mov     cx, 7
        call    add_notes
        pop     ds
        call    end_line
        ret
show_mode ENDP

; Add CX bytes from DS:SI. The line is in our own data.
add_notes PROC NEAR
        lodsb
        push    ds
        mov     dx, @DATA
        mov     ds, dx
        call    add_byte
        pop     ds
        loop    add_notes
        ret
add_notes ENDP

; Set register AL of the graphics controller to AH, and add it to the line.
set_graphics PROC NEAR
        mov     dx, 3CEh
        out     dx, ax
        xchg    al, ah
        call    add_byte
        xchg    al, ah
        ret
set_graphics ENDP

; Set the mask of planes to AH.
set_planes PROC NEAR
        mov     dx, 3C4h
        mov     al, 2
        out     dx, ax
        ret
set_planes ENDP

; Four planes, with settings that change each round. BX is the bits of register 5 to keep.
use_planes PROC NEAR
        mov     rounds, 80
next_round:
        call    next_random
        mov     al, 0           ; what to set, and where
        and     ah, 15
        call    set_graphics
        call    next_random
        mov     al, 1
        and     ah, 15
        call    set_graphics
        call    next_random
        mov     al, 2           ; the color to look for
        and     ah, 15
        call    set_graphics
        call    next_random
        mov     al, 3           ; how to turn and combine
        and     ah, 1Fh
        call    set_graphics
        call    next_random
        mov     al, 4           ; the plane to read
        and     ah, 3
        call    set_graphics
        call    next_random
        mov     al, 5           ; how to write and read
        and     ah, bl
        or      ah, bh
        call    set_graphics
        call    next_random
        mov     al, 7           ; the planes to compare
        and     ah, 15
        call    set_graphics
        call    next_random
        mov     al, 8           ; the dots that may change
        call    set_graphics
        call    next_random
        and     ah, 15
        call    set_planes
        mov     al, ah
        call    add_byte
        call    end_line

        mov     cx, 6
next_access:
        call    next_random
        mov     di, ax
        and     di, 7
        mov     al, es:[di]     ; which fills the latches
        call    add_byte
        call    next_random
        mov     di, ax
        and     di, 7
        call    next_random
        mov     es:[di], al
        call    next_random
        mov     di, ax
        and     di, 6
        call    next_random
        mov     es:[di], ax
        call    next_random
        mov     di, ax
        and     di, 7
        call    next_random
        xchg    al, es:[di]
        call    add_byte
        loop    next_access
        ; Copy some of it.
        push    ds
        mov     ax, es
        mov     ds, ax
        mov     si, 1
        mov     di, 4
        mov     cx, 3
        rep     movsb
        pop     ds
        call    show_planes
        dec     rounds
        jz      planes_done
        jmp     next_round
planes_done:
        ret
use_planes ENDP

; Add what the planes have at the first eight offsets.
show_planes PROC NEAR
        push    bx
        mov     ax, bx
        xchg    al, ah
        mov     ah, al
        and     ah, 50h         ; read bytes as they are
        mov     al, 5
        mov     dx, 3CEh
        out     dx, ax
        xor     bx, bx
next_plane:
        mov     ah, bl
        mov     al, 4
        out     dx, ax
        xor     di, di
next_offset:
        mov     al, es:[di]
        call    add_byte
        inc     di
        cmp     di, 8
        jb      next_offset
        inc     bx
        cmp     bx, 4
        jb      next_plane
        call    end_line
        pop     bx
        ret
show_planes ENDP

start:  mov     ax, @DATA
        mov     ds, ax
        cld
        mov     si, OFFSET modes
next_mode:
        lodsb
        cmp     al, 0FFh
        je      modes_done
        push    si
        call    show_mode
        pop     si
        jmp     next_mode
modes_done:
        mov     ax, 0A000h
        mov     es, ax

        ; 16 colors in four planes.
        mov     ax, 12h
        int     10h
        mov     bx, 000Bh
        call    use_planes

        ; 256 colors, a byte after the other.
        mov     ax, 13h
        int     10h
        xor     di, di
        mov     cx, 40
next_dot:
        call    next_random
        stosb
        loop    next_dot
        mov     cx, 10
next_dots:
        call    next_random
        stosw
        loop    next_dots
        push    ds
        push    es
        pop     ds
        mov     si, 3
        mov     di, 21
        mov     cx, 13
        rep     movsb
        pop     ds
        xor     di, di
        mov     cx, 60
next_read:
        mov     al, es:[di]
        inc     di
        call    add_byte
        loop    next_read
        call    end_line
        ; The same memory by its planes, as games with more colors and pages use it.
        mov     dx, 3C4h
        mov     ax, 0604h
        out     dx, ax
        mov     dx, 3D4h
        mov     ax, 0014h
        out     dx, ax
        mov     ax, 0E317h
        out     dx, ax
        mov     bx, 4000h
        call    show_planes
        mov     bx, 400Bh
        call    use_planes

        ; Text, and the letters' shapes in the third plane.
        mov     ax, 3
        int     10h
        mov     dx, 3C4h
        mov     ax, 0402h
        out     dx, ax
        mov     ax, 0704h
        out     dx, ax
        mov     dx, 3CEh
        mov     ax, 0204h
        out     dx, ax
        mov     ax, 0005h
        out     dx, ax
        mov     ax, 0006h
        out     dx, ax
        mov     cx, 32
        xor     di, di
next_shape:
        call    next_random
        stosb
        loop    next_shape
        xor     di, di
        mov     cx, 32
next_line:
        mov     al, es:[di]
        inc     di
        call    add_byte
        loop    next_line
        call    end_line

        mov     ax, 3
        int     10h
        mov     ax, 4C00h
        int     21h
        END     start
