; COUNT: how many lines, words and bytes a file has.
;
;     COUNT NOTES.TXT
;
; For DOS on any PC from 1983 on. README.md, next to this file, is a guide to it.

        .MODEL SMALL            ; one segment of code, and one of data
        .STACK 256

; What we ask of DOS, by the number that goes in AH before INT 21h.
PRINT_CHARACTER EQU 02h
PRINT_TEXT      EQU 09h
OPEN_FILE       EQU 3Dh
CLOSE_FILE      EQU 3Eh
READ_FILE       EQU 3Fh
END_PROGRAM     EQU 4Ch

; DOS keeps notes about a program in the 256 bytes in front of it. What was typed
; after the program's name is there: first how long it is, then the text.
TAIL_LENGTH     EQU 80h
TAIL            EQU 81h

SPACE           EQU 20h
NEW_LINE        EQU 0Ah
BUFFER_SIZE     EQU 512

        .DATA
file_name       DB 128 DUP (0)
buffer          DB BUFFER_SIZE DUP (?)
handle          DW ?
in_word         DB 0            ; 1 while we are inside a word

; Each of these has 32 bits: the low half first, and then the high half.
lines           DW 0, 0
words           DW 0, 0
bytes           DW 0, 0

lines_text      DB ' lines, $'
words_text      DB ' words, $'
bytes_text      DB ' bytes', 13, 10, '$'
usage_text      DB 'Which file? Such as: COUNT NOTES.TXT', 13, 10, '$'
problem_text    DB 'That file cannot be read.', 13, 10, '$'

        .CODE

; DS leads to DOS's notes when a program starts. Our own data is somewhere else.
start:  mov     ax, @DATA
        mov     es, ax          ; ES leads to our data for now
        call    copy_name       ; from DS, the notes, to ES
        mov     ax, @DATA
        mov     ds, ax          ; and from here on, so does DS
        cmp     file_name, 0
        je      no_name

        mov     dx, OFFSET file_name
        mov     ax, OPEN_FILE * 256     ; AH says what to do. AL = 0: only to read
        int     21h
        jc      problem         ; DOS sets the carry flag if it can't
        mov     handle, ax

next:   mov     bx, handle
        mov     cx, BUFFER_SIZE
        mov     dx, OFFSET buffer
        mov     ah, READ_FILE
        int     21h
        jc      problem
        or      ax, ax          ; how many bytes it read. None: that was the end
        jz      finish
        call    count_buffer
        jmp     next

finish: mov     bx, handle
        mov     ah, CLOSE_FILE
        int     21h
        call    print_result
        mov     ax, END_PROGRAM * 256   ; AL = 0: all went well
        int     21h

no_name:
        mov     dx, OFFSET usage_text
        jmp     SHORT give_up
problem:
        mov     dx, OFFSET problem_text
give_up:
        mov     ah, PRINT_TEXT
        int     21h
        mov     ax, END_PROGRAM * 256 + 1
        int     21h

; Copy the file's name, without the spaces around it.
; In: DS = DOS's notes, ES = our data. Changes AL, CX, SI and DI.
copy_name PROC
        cld                     ; LODSB and STOSB go upwards
        mov     si, TAIL
        mov     di, OFFSET file_name
        mov     cl, ds:[TAIL_LENGTH]
        xor     ch, ch
        jcxz    copied          ; nothing was typed
skip:   lodsb                   ; AL = the next letter
        cmp     al, SPACE
        jne     copy
        loop    skip
        ret
copy:   stosb
        dec     cx
        jz      copied
        lodsb
        cmp     al, SPACE
        ja      copy            ; anything up to a space ends the name
copied: ret                     ; file_name was all zeros, so there is one behind it
copy_name ENDP

; Count what is in the buffer.
; In: AX = how many bytes, not 0. Changes AL, CX and SI.
count_buffer PROC
        add     bytes, ax
        adc     bytes + 2, 0    ; the carry goes on into the high half
        mov     cx, ax
        mov     si, OFFSET buffer
each:   lodsb
        cmp     al, NEW_LINE
        jne     not_line
        add     lines, 1        ; ADD and not INC, which leaves the carry as it was
        adc     lines + 2, 0
not_line:
        cmp     al, SPACE       ; spaces, tabs and ends of lines are all up to here
        ja      letter
        mov     in_word, 0
        jmp     SHORT counted
letter: cmp     in_word, 0
        jne     counted         ; in the middle of a word
        mov     in_word, 1
        add     words, 1
        adc     words + 2, 0
counted:
        loop    each
        ret
count_buffer ENDP

print_result PROC
        mov     ax, lines
        mov     dx, lines + 2
        call    print_number
        mov     dx, OFFSET lines_text
        call    print
        mov     ax, words
        mov     dx, words + 2
        call    print_number
        mov     dx, OFFSET words_text
        call    print
        mov     ax, bytes
        mov     dx, bytes + 2
        call    print_number
        mov     dx, OFFSET bytes_text
        call    print
        ret
print_result ENDP

; Print the text at DX, up to a $.
print   PROC
        mov     ah, PRINT_TEXT
        int     21h
        ret
print   ENDP

; Print a number with 32 bits.
; In: DX = the high half, AX = the low half. Changes AX, BX, CX, DX and DI.
;
; Dividing by 10 leaves the last digit. So the digits come out backwards, and wait
; on the stack until there are no more. DIV can only give 16 bits, so it takes two:
; first the high half, and then what is left of that with the low half.
print_number PROC
        mov     bx, 10
        xor     cx, cx          ; how many digits wait
digit:  mov     di, ax          ; keep the low half
        mov     ax, dx
        xor     dx, dx
        div     bx              ; AX = high half / 10, DX = the rest
        xchg    ax, di          ; keep that, and take the low half
        div     bx              ; AX = low half / 10, DX = the digit
        push    dx
        inc     cx
        mov     dx, di
        or      di, ax          ; anything left?
        jnz     digit
print_digits:
        pop     dx
        add     dl, '0'
        mov     ah, PRINT_CHARACTER
        int     21h
        loop    print_digits
        ret
print_number ENDP

        END     start
