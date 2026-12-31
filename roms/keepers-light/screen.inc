; Showing a picture, its colors, words and sprites.
;
; The picture has 320 by 200 dots. Each is a byte with the number of its color. We make the next
; one in memory, and never draw where someone looks.
;
; The map uses 32 colors, and each is there twice: number 5 is grass at night, and 5 + 32 is
; grass in the light. That is how the beam works. To light a dot, it adds 32 to its number,
; whatever the dot is. Words have colors of their own behind those, which never change.

PUBLIC  colors, shades, waves, daylight, brightness, show_picture, draw_picture
GRAPHICS        EQU 13h         ; the BIOS's number for such a picture
SCREEN          EQU 0A000h      ; the segment where the card shows it from
ACROSS          EQU 320
MAP_ROWS        EQU 180         ; the sea and the land. What is left below shows how it goes
PICTURE_SIZE    EQU ACROSS * 200

GET_MEMORY      EQU 48h         ; what we ask of DOS
RESIZE_MEMORY   EQU 4Ah

LIT             EQU 32          ; as a bit, so that adding it twice does no harm
OBJECT_COLORS   EQU 16          ; 0 to 15 are land, rocks and boats, and the rest the sea
LAMP_COLOR      EQU 14
FIXED_COLORS    EQU 64

BLACK           EQU 64          ; behind the words
WHITE           EQU 65
GRAY            EQU 66
AMBER           EQU 67
RED             EQU 68
FRAME           EQU 69

        .DATA
; What each color looks like at night, in the light and by day. Red, green and blue go from 0
; to 63, as the card has them.
colors          DB  0,  0,  2,    4,  4,  6,    3,  3,  8      ; 0  outlines
                DB  4,  4,  7,   24, 22, 22,   19, 19, 21      ; 1  rock, its dark side
                DB  7,  7, 11,   44, 42, 40,   34, 33, 33      ; 2  rock
                DB  9, 13, 21,   60, 62, 63,   54, 59, 61      ; 3  foam
                DB  1,  5,  5,   14, 28, 10,    8, 26,  9      ; 4  grass, its dark side
                DB  2,  7,  7,   22, 38, 14,   13, 34, 12      ; 5  grass
                DB  8,  9, 11,   60, 52, 34,   54, 46, 29      ; 6  sand
                DB  5,  5,  6,   40, 26, 14,   32, 21, 12      ; 7  wood
                DB  6,  4,  8,   48, 18, 11,   42, 15,  9      ; 8  a boat's hull
                DB 17, 18, 25,   63, 63, 60,   61, 61, 59      ; 9  white walls
                DB 15,  5,  9,   58, 13, 10,   53, 11,  9      ; A  red paint
                DB 11, 12, 19,   63, 60, 50,   61, 59, 53      ; B  a sail
                DB  7,  8, 14,   52, 46, 36,   49, 45, 39      ; C  a sail, its dark side
                DB 54, 38, 10,   63, 54, 22,   58, 44, 16      ; D  a lantern, and windows
                DB 63, 60, 38,   63, 63, 54,   48, 50, 50      ; E  the lamp
                DB  8,  4,  7,   44, 20, 14,   38, 17, 12      ; F  roofs
; Then the sea, which set_shades mixes from two: the water between waves, and their tops.
                DB OBJECT_COLORS * 9 DUP (0)
deep            DB  0,  3, 10,    7, 23, 34,    4, 19, 35
top             DB  5, 13, 24,   48, 58, 62,   33, 48, 56
; How high a wave is at each of the 16 colors, from 0 to 16.
heights         DB 16, 9, 5, 3, 2, 1, 1, 0, 0, 0, 0, 0, 1, 2, 5, 11

fixed           DB  2,  2,  5,   60, 60, 58,   34, 36, 44      ; BLACK, WHITE, GRAY
                DB 60, 44, 14,   56, 16, 12,   14, 16, 24      ; AMBER, RED, FRAME
END_OF_FIXED    LABEL BYTE

waves           DW 0            ; how far the waves have come
daylight        DW 0            ; 0 at night, and 64 by day
brightness      DW 64           ; the light of the beam, up to 64
text_size       DW 1            ; how many dots wide and tall a dot of a letter is

        .DATA?
chart           DW ?            ; the segment of all that stays: sea, land, rocks and words
picture         DW ?            ; that of the next picture: the chart with boats and light
shades          DB LIT * 2 * 3 DUP (?)  ; the colors as they are now, for the card
letters         DB 128 * 8 DUP (?)      ; the shapes of letters: 8 rows, with a bit for each dot

        .CODE

; Get memory for two pictures from DOS. A segment has 64 KB, and a picture nearly fills one, so
; each gets its own. The carry flag says if there isn't enough. Call this first: ES still has to
; lead to DOS's notes about the program, which are in front of it.
;
; DOS gave us all the memory there is. So first keep only what we use, from those notes to the
; end of the stack. DOS counts in 16 bytes.
get_pictures PROC
        mov     bx, ss
        mov     ax, es
        sub     bx, ax
        mov     ax, sp
        shr     ax, 4
        add     bx, ax
        inc     bx
        mov     ah, RESIZE_MEMORY
        int     21h
        mov     bx, PICTURE_SIZE / 16
        mov     ah, GET_MEMORY
        int     21h
        jc      no_pictures     ; DOS sets the carry flag if it can't
        mov     chart, ax
        mov     ah, GET_MEMORY
        int     21h
        jc      no_pictures
        mov     picture, ax
no_pictures:
        ret
get_pictures ENDP

; The colors for words. Their lit twins look the same, so words don't care about the beam.
set_fixed_colors PROC
        mov     al, FIXED_COLORS
        call    set_words
        mov     al, FIXED_COLORS + LIT
        call    set_words
        ret
set_fixed_colors ENDP

; The same from color AL on.
set_words PROC
        mov     dx, 3C8h        ; the first color to change
        out     dx, al
        inc     dx              ; and then red, green and blue of each
        mov     si, OFFSET fixed
        mov     cx, OFFSET END_OF_FIXED - OFFSET fixed
next_fixed:
        lodsb
        out     dx, al
        loop    next_fixed
        ret
set_words ENDP

; The sea moves only by changing colors. Its dots are drawn once, in 16 colors that repeat
; along each wave. Here each color takes over from its neighbor, so that the waves seem to roll.
; Then day and light are mixed in.
set_shades PROC
        cld
        push    ds
        pop     es
        mov     di, OFFSET colors + OBJECT_COLORS * 9
        xor     cx, cx          ; which of the 16
next_wave:
        mov     bx, cx
        sub     bx, waves
        and     bx, 15
        mov     bl, heights[bx]
        xor     si, si          ; red, green and blue, three times
next_part:
        mov     al, top[si]
        sub     al, deep[si]
        mul     bl
        shr     ax, 4
        add     al, deep[si]
        stosb
        inc     si
        cmp     si, 9
        jb      next_part
        inc     cx
        cmp     cx, 16
        jb      next_wave

        mov     si, OFFSET colors
        mov     di, OFFSET shades
        mov     bh, BYTE PTR daylight
        mov     bl, BYTE PTR brightness
        mov     cx, LIT
next_color:
        push    cx
        mov     cx, 3
next_mix:
        mov     dl, [si]        ; by night
        mov     al, [si + 6]    ; by day
        sub     al, dl
        imul    bh
        sar     ax, 6           ; divide by 64
        add     dl, al
        mov     [di], dl
        mov     al, [si + 3]    ; in the light
        sub     al, dl
        jns     is_brighter
        xor     al, al          ; the lamp makes nothing darker
is_brighter:
        mul     bl
        shr     ax, 6
        add     al, dl
        mov     [di + LIT * 3], al
        inc     si
        inc     di
        loop    next_mix
        add     si, 6
        pop     cx
        loop    next_color

        cmp     lamp_on, 0
        jne     lamp_shines
        mov     si, OFFSET shades       ; the lamp looks as dark as an outline
        mov     di, OFFSET shades + LAMP_COLOR * 3
        movsw
        movsb
lamp_shines:
        ret
set_shades ENDP

; The card draws the picture 70 times a second, from top to bottom. We wait for the gap between
; two, or someone could see the old picture above and the new one below.
show_picture PROC
        mov     dx, 3DAh        ; bit 3 is set in the gap
still:  in      al, dx
        test    al, 8
        jnz     still           ; this one may be nearly over
not_yet:
        in      al, dx
        test    al, 8
        jz      not_yet

        mov     dx, 3C8h        ; colors first, as there is little time
        xor     al, al
        out     dx, al
        inc     dx
        mov     si, OFFSET shades
        mov     cx, LIT * 2 * 3
next_shade:
        lodsb
        out     dx, al
        loop    next_shade

        push    ds
        mov     ds, picture
        mov     ax, SCREEN
        mov     es, ax
        xor     si, si
        xor     di, di
        mov     cx, PICTURE_SIZE / 2
        rep     movsw           ; from DS:SI to ES:DI, two bytes at a time
        pop     ds
        ret
show_picture ENDP

; The next picture, made in memory. The order is all there is to it: what comes later is on top.
draw_picture PROC
        call    set_shades
        push    ds
        mov     es, picture
        mov     ds, chart
        xor     si, si
        xor     di, di
        mov     cx, PICTURE_SIZE / 2
        rep     movsw
        pop     ds
        call    draw_boats
        call    draw_beam       ; over the boats, so it lights those too
        call    draw_words
        ret
draw_picture ENDP

; The BIOS knows shapes for letters. Copy them, to have them at hand.
copy_letters PROC
        mov     ax, 1130h
        mov     bh, 3           ; 8 by 8 dots, the first 128
        push    bp
        int     10h             ; ES:BP = where they are
        mov     si, bp
        pop     bp
        push    ds
        push    es
        push    ds
        pop     es
        pop     ds
        mov     di, OFFSET letters
        mov     cx, 128 * 4
        cld
        rep     movsw
        pop     ds
        ret
copy_letters ENDP

; Draw the text at SI, up to a 0, in color AL. The top left is at DI in the segment ES. SI is
; behind the text after that, and DI to the right of it.
draw_text PROC
        mov     dl, al
next_letter:
        lodsb
        xor     ah, ah
        or      al, al
        jz      text_done
        push    si
        push    di
        shl     ax, 3           ; 8 bytes for each letter
        mov     si, ax
        add     si, OFFSET letters
        mov     dh, 8
next_row:
        lodsb
        mov     ah, al
        push    di
next_dot:
        shl     ah, 1           ; the next bit goes to the carry flag
        jnc     no_dot
        call    draw_block
no_dot: add     di, text_size
        or      ah, ah          ; any bits left?
        jnz     next_dot
        pop     di
        mov     cx, text_size
next_line:
        add     di, ACROSS
        loop    next_line
        dec     dh
        jnz     next_row
        pop     di
        mov     ax, text_size
        shl     ax, 3
        add     di, ax
        pop     si
        jmp     next_letter
text_done:
        ret
draw_text ENDP

; A dot of a letter: text_size dots wide and tall, at ES:DI in color DL.
draw_block PROC
        push    di
        mov     al, dl
        mov     bx, text_size
next_block_row:
        mov     cx, text_size
        rep     stosb
        sub     di, text_size
        add     di, ACROSS
        dec     bx
        jnz     next_block_row
        pop     di
        ret
draw_block ENDP

; Fill CX by DX dots at ES:DI with color AL.
draw_bar PROC
next_bar_row:
        push    cx
        push    di
        rep     stosb
        pop     di
        pop     cx
        add     di, ACROSS
        dec     dx
        jnz     next_bar_row
        ret
draw_bar ENDP

; Draw the sprite at SI with its middle at AX across and BX down, in the segment ES. Sprites are
; text, so that you can see them in pictures.inc: a dot is nothing, and the rest are digits for
; the first 16 colors. In front is how wide it is, and how tall. With DX = -1 it faces left.
; Parts outside of the map are left out.
sprite_step     EQU <WORD PTR [bp - 2]> ; 1, or -1 to face left
sprite_left     EQU <WORD PTR [bp - 4]>
sprite_wide     EQU <WORD PTR [bp - 6]>
sprite_rows     EQU <WORD PTR [bp - 8]>

draw_sprite PROC
        push    bp
        mov     bp, sp
        sub     sp, 8
        mov     sprite_step, dx
        mov     cx, ax
        lodsb
        xor     ah, ah
        mov     sprite_wide, ax
        shr     ax, 1
        imul    dx              ; start at the other side to face left
        sub     cx, ax
        mov     sprite_left, cx
        lodsb
        xor     ah, ah
        mov     sprite_rows, ax
        shr     ax, 1
        sub     bx, ax          ; BX = the row
sprite_row:
        mov     cx, sprite_wide
        cmp     bx, MAP_ROWS    ; above the map is a number below 0. Without its sign, that is
        jae     skip_sprite_row ; a very large one, so this catches both
        imul    di, bx, ACROSS
        mov     dx, sprite_left
sprite_dot:
        lodsb
        cmp     al, '.'
        je      no_sprite_dot
        cmp     dx, ACROSS
        jae     no_sprite_dot
        sub     al, '0'
        cmp     al, 9
        jbe     is_color
        sub     al, 'A' - '9' - 1
is_color:
        push    di
        add     di, dx
        stosb
        pop     di
no_sprite_dot:
        add     dx, sprite_step
        loop    sprite_dot
        jmp     SHORT sprite_row_done
skip_sprite_row:
        add     si, cx
sprite_row_done:
        inc     bx
        dec     sprite_rows
        jnz     sprite_row
        mov     sp, bp
        pop     bp
        ret
draw_sprite ENDP
