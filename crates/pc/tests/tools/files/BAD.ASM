; Four mistakes, for the assembler to find.
        .MODEL SMALL
        .CODE
start:  mov     ax, nowhere
        mvo     bx, 1
        mov     al, 300
        jmp     start
start:  nop
        END     start
