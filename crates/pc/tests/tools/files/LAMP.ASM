; LAMP: plays Keeper's Light without its timer, and writes down how it goes. It is made from the
; game's own files. So a PC on which this writes the same follows the same rules and draws the
; same pictures.
;
; The shapes of letters are up to each PC, so all words are left empty here.

        DOSSEG
        .MODEL SMALL
        .286
        .STACK 512

INCLUDE MACHINE.INC
INCLUDE NUMBERS.INC
INCLUDE SCREEN.INC
INCLUDE CHART.INC
INCLUDE BEAM.INC
INCLUDE BOATS.INC
INCLUDE RULES.INC
INCLUDE PICTURES.INC

        .DATA
INCLUDE REPORT.INC
rounds          DW 40           ; a night, a morning, and the start of the next night

        .CODE

; Add up the picture, so that a dot in the wrong place makes a difference too.
add_picture PROC NEAR
        mov     es, picture
        xor     si, si
        xor     bx, bx
        mov     cx, PICTURE_SIZE / 2
next_word:
        rol     bx, 1
        add     bx, es:[si]
        add     si, 2
        loop    next_word
        mov     ax, bx
        call    add_word
        ret
add_picture ENDP

start:  mov     ax, @DATA
        mov     ds, ax
        call    get_pictures
        push    ds
        pop     es
        mov     di, OFFSET letters
        mov     cx, 128 * 4
        xor     ax, ax
        cld
        rep     stosw
        call    start_demo

next_round:
        mov     cx, 100
next_turn:
        push    cx
        call    turn
        pop     cx
        loop    next_turn
        call    draw_picture
        call    add_picture
        mov     ax, scene
        call    add_word
        mov     ax, night_turns
        call    add_word
        mov     ax, home_count
        call    add_word
        mov     ax, lost_count
        call    add_word
        mov     ax, oil
        call    add_word
        mov     ax, beam_angle
        call    add_word
        mov     ax, beam_spread
        call    add_word
        mov     ax, random
        call    add_word
        mov     si, OFFSET boats
        mov     cx, MOST_BOATS
next_boat_word:
        mov     ax, [si].boat_x
        add     ax, [si].boat_y
        add     ax, [si].boat_kind
        call    add_word
        add     si, SIZE boat
        loop    next_boat_word
        call    end_line
        dec     rounds
        jnz     next_round
        mov     ax, 4C00h
        int     21h

        END     start
