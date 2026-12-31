; The chart: all that stays where it is for a whole night. It is drawn once, before the night
; starts, and every picture begins as a copy of it.

PUBLIC  rocks_now, charts, draw_chart
HARBOR_X        EQU 284         ; where boats want to be
HARBOR_Y        EQU 148
ROCKS           EQU 7           ; how many each chart has

        .DATA
; Where the rocks are, on four charts: across and down for each.
charts          DW  48, 52,  104, 96,  138, 34,  196, 70,  232, 28,  250, 104,  40, 116
                DW  70, 84,  92, 28,  150, 70,  206, 104, 222, 48,  282, 74,  28, 40
                DW  60, 40,  84, 110, 126, 62,  180, 30,  212, 86,  258, 56,  24, 90
                DW  36, 72,  88, 64,  112, 106, 160, 52,  200, 30,  214, 98,  268, 90
CHART_SIZE      EQU ROCKS * 4
rocks_now       DW charts       ; the ones for this night

        .DATA?
ripple          DB 256 DUP (?)  ; a sine from -5 to 5
coast           DW ACROSS DUP (?)       ; the first row of land in each column

        .CODE

; Draw the chart for the rocks at rocks_now.
draw_chart PROC
        cld
        mov     es, chart
        call    make_ripple
        call    draw_sea
        call    draw_land
        mov     si, rocks_now
        mov     cx, ROCKS
next_rock:
        push    cx
        lodsw
        mov     bx, ax
        lodsw
        xchg    ax, bx
        push    si
        mov     dx, 1
        test    cl, 1           ; every other one the other way around
        jz      rock_faces
        neg     dx
rock_faces:
        mov     si, OFFSET rock_sprite
        call    draw_sprite
        pop     si
        pop     cx
        loop    next_rock

        mov     si, OFFSET pier_sprite
        mov     ax, HARBOR_X + 12
        mov     bx, HARBOR_Y + 12
        mov     dx, 1
        call    draw_sprite
        mov     si, OFFSET house_sprite
        mov     ax, HARBOR_X + 24
        mov     bx, HARBOR_Y + 14
        call    draw_house
        mov     ax, HARBOR_X - 14
        mov     bx, HARBOR_Y + 20
        call    draw_house
        mov     ax, HARBOR_X + 8
        mov     bx, HARBOR_Y + 23
        call    draw_house
        mov     si, OFFSET lighthouse_sprite
        mov     ax, LAMP_X
        mov     bx, LAMP_Y + 14
        mov     dx, 1
        call    draw_sprite

        mov     di, MAP_ROWS * ACROSS   ; and room for words below
        mov     cx, ACROSS
        mov     dx, 200 - MAP_ROWS
        mov     al, BLACK
        call    draw_bar
        ret
draw_chart ENDP

draw_house PROC
        mov     si, OFFSET house_sprite
        mov     dx, 1
        call    draw_sprite
        ret
draw_house ENDP

make_ripple PROC
        xor     di, di
next_ripple:
        mov     ax, di
        xchg    al, ah          ; 256 steps make a whole turn
        call    sine
        mov     bx, 5
        call    times
        mov     ripple[di], al
        inc     di
        cmp     di, 256
        jb      next_ripple
        ret
make_ripple ENDP

; Waves come down the picture, one every 16 rows. Which of the 16 colors of the sea a dot gets
; is how far down its wave it is, so without more they would be straight lines. Two ripples
; bend them: a wide one, and a narrow one across it.
draw_sea PROC
        xor     di, di
        xor     dx, dx          ; the row
sea_row:
        xor     cx, cx          ; the column
sea_dot:
        mov     bx, cx
        shl     bx, 1
        add     bx, dx
        xor     bh, bh
        mov     al, ripple[bx]
        mov     bx, cx
        shl     bx, 2
        add     bx, cx
        sub     bx, dx
        sub     bx, dx
        sub     bx, dx
        xor     bh, bh
        mov     ah, ripple[bx]
        sar     ah, 1
        add     al, ah
        add     al, dl
        and     al, 15
        add     al, OBJECT_COLORS
        stosb
        inc     cx
        cmp     cx, ACROSS
        jb      sea_dot
        inc     dx
        cmp     dx, MAP_ROWS
        jb      sea_row
        ret
draw_sea ENDP

; The coast is along the bottom, with a hill in the middle for the lighthouse.
draw_land PROC
        xor     cx, cx          ; the column
land_column:
        mov     bx, cx
        shl     bx, 1
        add     bx, cx
        xor     bh, bh
        mov     al, ripple[bx]
        cbw
        sar     ax, 1
        add     ax, 168
        mov     bx, cx
        sub     bx, LAMP_X
        jns     hill_side
        neg     bx
hill_side:
        neg     bx              ; the closer to the middle, the higher
        add     bx, 64
        jle     no_hill
        shr     bx, 2
        sub     ax, bx
no_hill:
        mov     bx, cx
        shl     bx, 1
        mov     coast[bx], ax
        mov     bx, ax          ; BX = the row
        dec     bx
        imul    di, bx, ACROSS
        add     di, cx
        mov     BYTE PTR es:[di], 3     ; foam, then three rows of sand
        add     di, ACROSS
        inc     bx
        mov     dx, 3
sand:   mov     BYTE PTR es:[di], 6
        add     di, ACROSS
        inc     bx
        dec     dx
        jnz     sand
grass:  mov     ax, 5
        call    chance
        cmp     al, 1           ; a fifth of it is dark
        mov     al, 5
        jae     is_grass
        dec     al
is_grass:
        mov     es:[di], al
        add     di, ACROSS
        inc     bx
        cmp     bx, MAP_ROWS
        jb      grass
        inc     cx
        cmp     cx, ACROSS
        jb      land_column
        ret
draw_land ENDP
