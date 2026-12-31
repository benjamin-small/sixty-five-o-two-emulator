; Angles, directions and chance, with whole numbers only.
;
; Two kinds of number are used for parts of something. A sine goes from -1 to 1, and is kept as
; -4000h to 4000h. An angle is a word, and once around is 10000h, so it wraps by itself:
; 0 is right, 4000h down, 8000h left and 0C000h up.

PUBLIC  sine, times, distance, aim, random
        .DATA
; The sine of a quarter of a turn, in 64 steps. The other three quarters look the same, turned
; around or upside down. The last one is there twice, so that there is always a next one.
sines           DW 0, 402, 804, 1205, 1606, 2006, 2404, 2801
                DW 3196, 3590, 3981, 4370, 4756, 5139, 5520, 5897
                DW 6270, 6639, 7005, 7366, 7723, 8076, 8423, 8765
                DW 9102, 9434, 9760, 10080, 10394, 10702, 11003, 11297
                DW 11585, 11866, 12140, 12406, 12665, 12916, 13160, 13395
                DW 13623, 13842, 14053, 14256, 14449, 14635, 14811, 14978
                DW 15137, 15286, 15426, 15557, 15679, 15791, 15893, 15986
                DW 16069, 16143, 16207, 16261, 16305, 16340, 16364, 16379
                DW 16384, 16384
random          DW 1

        .CODE

; AX = the sine of the angle in AX. Between two steps it is on a straight line.
sine    PROC
        push    bx
        push    dx
        push    ax              ; its highest bit is set in the half where a sine is below 0
        test    ax, 4000h
        jz      going_up
        neg     ax              ; the second quarter is the first one backwards
going_up:
        and     ax, 7FFFh
        mov     bl, ah          ; the step
        xor     bh, bh
        shl     bx, 1           ; each takes two bytes
        xor     ah, ah          ; how far to the next one, in parts of 256
        mov     dx, sines[bx + 2]
        sub     dx, sines[bx]
        mul     dx
        mov     al, ah          ; divide DX:AX by 256
        mov     ah, dl
        add     ax, sines[bx]
        pop     dx
        or      dx, dx
        jns     sine_done
        neg     ax
sine_done:
        pop     dx
        pop     bx
        ret
sine    ENDP

; AX = AX * BX / 4000h. So BX is a sine, or some other part of 1. Changes DX.
times   PROC
        imul    bx              ; 32 bits, in DX:AX
        shl     ax, 1           ; twice that, and twice again,
        rcl     dx, 1
        shl     ax, 1
        rcl     dx, 1
        mov     ax, dx          ; is in DX what we want
        ret
times   ENDP

; AX = how far it is over AX and down BX, which may be below 0. It should be the root of the sum
; of two squares. The longer way, and 3/8 of the shorter, is never more than 7% off.
distance PROC
        push    bx
        or      ax, ax
        jns     over_known
        neg     ax
over_known:
        or      bx, bx
        jns     down_known
        neg     bx
down_known:
        cmp     ax, bx
        jae     longer_first
        xchg    ax, bx
longer_first:
        shr     bx, 2
        add     ax, bx
        shr     bx, 1
        add     ax, bx
        pop     bx
        ret
distance ENDP

; Which way to go to get over AX and down BX, at speed CX. The answer is in AX and BX.
aim     PROC
        push    dx
        push    di
        push    ax
        call    distance
        mov     di, ax
        pop     ax
        or      di, di
        jz      aimed           ; already there: both are 0
        imul    cx
        idiv    di
        xchg    ax, bx
        imul    cx
        idiv    di
        xchg    ax, bx
aimed:  pop     di
        pop     dx
        ret
aim     ENDP

; AX = a number from 0 to AX - 1 that is hard to guess. Each comes from the one before, so the
; same start always gives the same row of numbers.
chance  PROC
        push    dx
        push    ax
        mov     ax, 25173
        mul     random
        add     ax, 13849
        mov     random, ax
        pop     dx
        mul     dx              ; the high half of the product is what we want
        mov     ax, dx
        pop     dx
        ret
chance  ENDP
