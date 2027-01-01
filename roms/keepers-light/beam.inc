; The light. It is a triangle: one corner is the lamp, and the other two are where the light
; ends. Everything in it gets the lit twin of its color.

PUBLIC  beam_angle, beam_spread, beam_x, beam_y, beam_reach, lamp_on, aim_beam, draw_beam
LAMP_X          EQU 160
LAMP_Y          EQU 141
NARROWEST       EQU 26          ; how wide the light gets on its way, on either side, in 256 parts
WIDEST          EQU 104

        .DATA
beam_angle      DW 0            ; from straight up. Below 0 is left
beam_spread     DW 60           ; from NARROWEST to WIDEST
lamp_on         DB 1

        .DATA?
beam_x          DW ?            ; which way it points: the cosine and sine of its angle
beam_y          DW ?
beam_reach      DW ?            ; how far the light goes, in dots
corner_x        DW 2 DUP (?)
corner_y        DW 2 DUP (?)

row_left        DW MAP_ROWS DUP (?)     ; where the triangle starts and ends in each row
row_right       DW MAP_ROWS DUP (?)
step_whole      DW ?
step_part       DW ?

        .CODE

; Work out the beam from its angle and spread. A narrow one is brighter, and goes further.
aim_beam PROC
        mov     ax, 0C000h      ; up
        add     ax, beam_angle
        push    ax
        call    sine
        mov     beam_y, ax
        pop     ax
        add     ax, 4000h       ; a cosine is the sine a quarter of a turn on
        call    sine
        mov     beam_x, ax

        mov     ax, beam_spread
        mov     bx, 64 + NARROWEST / 2
        mov     cx, ax
        shr     cx, 1
        sub     bx, cx
        mov     brightness, bx  ; from 64 down to 25
        mov     bx, 280
        shl     cx, 1
        sub     bx, cx
        shr     ax, 1
        sub     bx, ax          ; from 241 down to 124
        mov     beam_reach, bx

; Go to the end of the light, and from there to either side.
        mov     ax, beam_x
        call    times
        add     ax, LAMP_X
        mov     corner_x, ax
        mov     corner_x + 2, ax
        mov     ax, beam_y
        call    times
        add     ax, LAMP_Y
        mov     corner_y, ax
        mov     corner_y + 2, ax
        mov     ax, beam_reach
        mul     beam_spread
        mov     bl, ah          ; divide DX:AX by 256
        mov     bh, dl
        mov     ax, beam_y      ; a quarter of a turn from (x, y) is (-y, x)
        call    times
        sub     corner_x, ax
        add     corner_x + 2, ax
        mov     ax, beam_x
        call    times
        add     corner_y, ax
        sub     corner_y + 2, ax
        ret
aim_beam ENDP

; How far along the beam is the dot at AX across and BX down, and how far beside it? The answers
; are in CX and SI. SI is below 0 on the right.
look_along PROC
        push    dx
        push    di
        sub     ax, LAMP_X
        sub     bx, LAMP_Y
        mov     si, ax
        mov     di, bx
        mov     bx, beam_x      ; along = x * beam_x + y * beam_y
        call    times
        mov     cx, ax
        mov     ax, di
        mov     bx, beam_y
        call    times
        add     cx, ax
        mov     ax, si          ; beside = x * beam_y - y * beam_x
        call    times
        mov     si, ax
        mov     ax, di
        mov     bx, beam_x
        call    times
        sub     si, ax
        pop     di
        pop     dx
        ret
look_along ENDP

; Is the dot at AX across and BX down in the light? The carry flag says so.
is_lit  PROC
        push    bx
        push    cx
        push    dx
        push    si
        cmp     lamp_on, 0
        je      is_dark
        call    look_along
        or      cx, cx
        jle     is_dark         ; behind the lamp
        cmp     cx, beam_reach
        jg      is_dark
        or      si, si
        jns     beside_known
        neg     si
beside_known:
        mov     ax, cx
        mul     beam_spread
        mov     al, ah
        mov     ah, dl
        cmp     si, ax          ; how wide is the beam there?
        jg      is_dark
        stc
        jmp     SHORT lit_known
is_dark:
        clc
lit_known:
        pop     si
        pop     dx
        pop     cx
        pop     bx
        ret
is_lit  ENDP

; Light up what is in the triangle, in the picture at ES. First find where it starts and ends in
; each row, by walking along its three edges, and then go through the rows.
draw_beam PROC
        cmp     lamp_on, 0
        jne     lamp_burns
        ret
lamp_burns:
        push    es
        push    ds
        pop     es
        cld
        mov     di, OFFSET row_left
        mov     ax, ACROSS      ; nothing yet: the start is behind the end
        mov     cx, MAP_ROWS
        rep     stosw
        mov     ax, -1          ; row_right comes right after
        mov     cx, MAP_ROWS
        rep     stosw
        pop     es
        mov     ax, LAMP_X
        mov     bx, LAMP_Y
        mov     cx, corner_x
        mov     dx, corner_y
        call    walk_edge
        mov     ax, corner_x
        mov     bx, corner_y
        mov     cx, corner_x + 2
        mov     dx, corner_y + 2
        call    walk_edge
        mov     ax, corner_x + 2
        mov     bx, corner_y + 2
        mov     cx, LAMP_X
        mov     dx, LAMP_Y
        call    walk_edge

        xor     si, si          ; two for each row, as the tables have words
        xor     bx, bx          ; where the row starts in the picture
light_row:
        mov     di, row_left[si]
        or      di, di
        jns     left_known
        xor     di, di
left_known:
        mov     cx, row_right[si]
        cmp     cx, ACROSS
        jl      right_known
        mov     cx, ACROSS - 1
right_known:
        sub     cx, di
        jl      no_light        ; nothing in this row
        inc     cx
        add     di, bx
        test    di, 1
        jz      light_words
        or      BYTE PTR es:[di], LIT
        inc     di
        dec     cx
light_words:
        shr     cx, 1           ; two dots at a time. If there was an odd one, that is now in
        pushf                   ; the carry flag
        jcxz    last_dot
light_word:
        or      WORD PTR es:[di], LIT * 101h
        add     di, 2
        loop    light_word
last_dot:
        popf
        jnc     no_light
        or      BYTE PTR es:[di], LIT
no_light:
        add     bx, ACROSS
        add     si, 2
        cmp     si, MAP_ROWS * 2
        jb      light_row
        ret
draw_beam ENDP

; Go along the edge from AX across and BX down to CX across and DX down. Each row that it goes
; through gets to know if this is further left or right than what it has.
walk_edge PROC
        cmp     bx, dx
        jle     downwards
        xchg    ax, cx
        xchg    bx, dx
downwards:
        sub     cx, ax          ; how far to go across,
        sub     dx, bx          ; and how many rows
        jnz     is_steep
        call    reach_row       ; all in one row
        add     ax, cx
        call    reach_row
        ret
is_steep:
; How far across for each row: a whole number, and a part of 65,536.
        push    ax
        mov     di, dx
        mov     ax, cx
        cwd                     ; DX:AX = AX
        idiv    di
        or      dx, dx          ; the rest has the sign of what was divided
        jns     rest_known
        add     dx, di
        dec     ax
rest_known:
        mov     step_whole, ax
        xor     ax, ax
        div     di              ; the rest * 65,536, divided by the rows
        mov     step_part, ax
        pop     ax
        mov     cx, di
        inc     cx
        mov     dx, 8000h       ; start in the middle of a dot
next_edge_row:
        call    reach_row
        add     dx, step_part
        adc     ax, step_whole  ; with the carry from the parts
        inc     bx
        loop    next_edge_row
        ret
walk_edge ENDP

; Row BX has an edge at AX.
reach_row PROC
        cmp     bx, MAP_ROWS
        jae     reached         ; outside of the map
        mov     si, bx
        shl     si, 1
        cmp     ax, row_left[si]
        jge     not_first
        mov     row_left[si], ax
not_first:
        cmp     ax, row_right[si]
        jle     reached
        mov     row_right[si], ax
reached:
        ret
reach_row ENDP
