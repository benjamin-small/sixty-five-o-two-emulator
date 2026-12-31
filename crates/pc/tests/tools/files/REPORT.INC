; Writing what a program finds, as numbers with two or four digits, a line at a time.

line_end        DW OFFSET line_text
line_text       DB 512 DUP (?)
report_random   DW 1234h

        .CODE

; Add the character in AL to the line. Keeps every register.
add_letter PROC NEAR
        push    bx
        mov     bx, line_end
        mov     [bx], al
        inc     line_end
        pop     bx
        ret
add_letter ENDP

; Add the byte in AL, and a space.
add_byte PROC NEAR
        call    add_digits
        push    ax
        mov     al, ' '
        call    add_letter
        pop     ax
        ret
add_byte ENDP

; Add the word in AX, and a space.
add_word PROC NEAR
        xchg    al, ah
        call    add_digits
        xchg    al, ah
        jmp     add_byte
add_word ENDP

add_digits PROC NEAR
        push    ax
        push    cx
        mov     cl, 4
        shr     al, cl
        call    add_digit
        pop     cx
        pop     ax
        push    ax
        and     al, 15
        call    add_digit
        pop     ax
        ret
add_digits ENDP

add_digit PROC NEAR
        add     al, '0'
        cmp     al, '9'
        jbe     is_digit
        add     al, 7
is_digit:
        jmp     add_letter
add_digit ENDP

; Write the line to the program's output, and start the next. Keeps every register.
end_line PROC NEAR
        push    ax
        push    bx
        push    cx
        push    dx
        mov     al, 13
        call    add_letter
        mov     al, 10
        call    add_letter
        mov     dx, OFFSET line_text
        mov     cx, line_end
        sub     cx, dx
        mov     line_end, dx
        mov     bx, 1
        mov     ah, 40h
        int     21h
        pop     dx
        pop     cx
        pop     bx
        pop     ax
        ret
end_line ENDP

; The next of a row of numbers that look random, in AX.
next_random PROC NEAR
        push    dx
        mov     ax, 25173
        mul     report_random
        add     ax, 13849
        mov     report_random, ax
        pop     dx
        xchg    al, ah          ; the lower half repeats sooner
        ret
next_random ENDP

        .DATA
