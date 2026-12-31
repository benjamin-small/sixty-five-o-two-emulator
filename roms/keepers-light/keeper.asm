; KEEPER'S LIGHT: a lighthouse, a dark sea, and boats that want to come home.
;
; For DOS on a PC with a 286 or better and a VGA card. README.md, next to this file, is a
; guide to it. This file starts the game, runs it, and puts everything back at the end.

        DOSSEG                  ; code first, then data, and the stack last
        .MODEL SMALL            ; one segment of code, and one of data
        .286
        .STACK 512

INCLUDE MACHINE.INC             ; the timer and the keyboard
INCLUDE NUMBERS.INC             ; angles, directions and chance
INCLUDE SCREEN.INC              ; showing a picture, its colors, words and sprites
INCLUDE CHART.INC               ; the sea, the land and the rocks
INCLUDE BEAM.INC                ; the light
INCLUDE BOATS.INC               ; how boats sail and drift
INCLUDE RULES.INC               ; nights, oil, points, and the demo
INCLUDE PICTURES.INC            ; what things look like

; What we ask of DOS, by the number that goes in AH before INT 21h.
PRINT_TEXT      EQU 09h
END_PROGRAM     EQU 4Ch

        .DATA
no_memory_text  DB 'This needs 160 KB of memory.', 13, 10, '$'
no_card_text    DB 'This needs a VGA card.', 13, 10, '$'

        .DATA?
old_mode        DB ?            ; what the screen was like before

        .CODE

start:  mov     ax, @DATA       ; ES keeps leading to DOS's notes in front of the program
        mov     ds, ax
        call    get_pictures
        mov     dx, OFFSET no_memory_text
        jc      give_up

        mov     ax, 1A00h       ; ask the BIOS which card it is
        int     10h
        mov     dx, OFFSET no_card_text
        cmp     al, 1Ah         ; a BIOS from before VGA doesn't know this question
        jne     give_up
        cmp     bl, 7           ; 7 and 8 are VGA, and more is newer
        jb      give_up

        call    copy_letters
        mov     ah, 0Fh         ; which mode is it now?
        int     10h
        mov     old_mode, al
        mov     ax, GRAPHICS    ; AH = 0: choose a mode
        int     10h
        call    set_fixed_colors
        call    take_machine
        call    start_demo

; The whole game. The timer says how many turns are due, 50 a second on any PC. A fast PC
; draws more pictures, and a slow one takes several turns for each.
main:   cmp     leaving, 0
        jne     leave_game
        cmp     turns_due, 0
        je      draw
        dec     turns_due       ; one instruction, so the timer can't come in between
        call    turn
        jmp     main
draw:   call    draw_picture
        call    show_picture
        cmp     turns_due, MOST_TURNS
        jbe     main
        mov     turns_due, MOST_TURNS   ; too slow a PC: let the game be slow too
        jmp     main

leave_game:
        call    give_back_machine
        mov     al, old_mode
        xor     ah, ah
        int     10h
        mov     ax, END_PROGRAM * 256   ; AL = 0: all went well
        int     21h

give_up:
        mov     ah, PRINT_TEXT
        int     21h
        mov     ax, END_PROGRAM * 256 + 1
        int     21h

        END     start
