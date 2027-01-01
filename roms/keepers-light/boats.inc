; How boats sail and drift. In the light a boat's crew sees where the harbor is, and the rocks.
; In the dark it only sees water, and the sea takes it to the rocks.
;
; Places and speeds are in 64ths of a dot, so that a boat can go slower than a dot each turn.

MOST_BOATS      EQU 8           ; the most there can be
SAILS           EQU 26          ; how fast a boat goes when it knows the way
KNOWS           EQU 75          ; how many turns it still knows the way after the light has gone
NEAR_ROCK       EQU 28          ; closer than this, it goes around
WRECKED         EQU 9           ; and closer than this, it is too late
IN_HARBOR       EQU 10
GONE_AFTER      EQU 100         ; how long a wreck stays, or the points for a boat that is home

EMPTY           EQU 0           ; what is in one of the places for boats
AFLOAT          EQU 1
WRECK           EQU 2
HOME            EQU 3

boat    STRUC                   ; what we remember about each
boat_kind       DW ?
boat_x          DW ?
boat_y          DW ?
boat_dx         DW ?            ; how far it goes each turn
boat_dy         DW ?
boat_knows      DW ?            ; for how many turns it still knows the way
boat_danger     DW ?            ; how many dots it is from the closest rock
boat_age        DW ?            ; how many turns it has been a wreck, or home
boat    ENDS

PUBLIC  boats, drift, move_boats, move_boat, launch_boat, draw_boats
        .DATA?
boats           DB MOST_BOATS * SIZE boat DUP (?)
drift           DW ?            ; how fast the sea takes boats to the rocks tonight
here_x          DW ?            ; where the boat is that we are looking at, in dots
here_y          DW ?
rock_over       DW ?            ; how far it is from the closest rock to the boat
rock_down       DW ?
home_over       DW ?            ; and from the boat to the harbor
home_down       DW ?

        .CODE

remove_boats PROC
        push    ds
        pop     es
        cld
        mov     di, OFFSET boats
        mov     cx, MOST_BOATS * SIZE boat
        xor     al, al          ; EMPTY is 0
        rep     stosb
        ret
remove_boats ENDP

; AX = how many are afloat. Changes CX and SI.
count_boats PROC
        xor     ax, ax
        mov     si, OFFSET boats
        mov     cx, MOST_BOATS
count_next:
        cmp     [si].boat_kind, AFLOAT
        jne     not_afloat
        inc     ax
not_afloat:
        add     si, SIZE boat
        loop    count_next
        ret
count_boats ENDP

; A new boat comes over the edge, from the left, the right or the top. If there is no empty place
; for it, nothing happens.
launch_boat PROC
        mov     si, OFFSET boats
        mov     cx, MOST_BOATS
find_empty:
        cmp     [si].boat_kind, EMPTY
        je      is_empty
        add     si, SIZE boat
        loop    find_empty
        ret
is_empty:
        mov     [si].boat_kind, AFLOAT
        mov     [si].boat_knows, 0
        mov     [si].boat_age, 0
        mov     [si].boat_dx, 0
        mov     [si].boat_dy, 0
        mov     ax, 3
        call    chance
        or      ax, ax
        jz      from_left
        dec     ax
        jz      from_right
        mov     ax, 220         ; from the top
        call    chance
        add     ax, 30
        mov     bx, -5
        mov     [si].boat_dy, SAILS
        jmp     SHORT launch_it
from_left:
        mov     ax, 80
        call    chance
        add     ax, 15
        mov     bx, ax
        mov     ax, -5
        mov     [si].boat_dx, SAILS
        jmp     SHORT launch_it
from_right:
        mov     ax, 50
        call    chance
        add     ax, 15
        mov     bx, ax
        mov     ax, ACROSS + 5
        mov     [si].boat_dx, -SAILS
launch_it:
        shl     ax, 6           ; from dots to 64ths
        shl     bx, 6
        mov     [si].boat_x, ax
        mov     [si].boat_y, bx
        ret
launch_boat ENDP

move_boats PROC
        mov     si, OFFSET boats
        mov     cx, MOST_BOATS
move_next:
        push    cx
        cmp     [si].boat_kind, AFLOAT
        jb      boat_moved      ; EMPTY
        je      move_this
        inc     [si].boat_age   ; a wreck, or home
        cmp     [si].boat_age, GONE_AFTER
        jb      boat_moved
        mov     [si].boat_kind, EMPTY
        jmp     SHORT boat_moved
move_this:
        call    move_boat
boat_moved:
        pop     cx
        add     si, SIZE boat
        loop    move_next
        ret
move_boats ENDP

; One turn of the boat at SI.
move_boat PROC
        call    find_boat
        cmp     scene, MORNING
        je      no_wreck        ; by day nobody runs onto a rock
        cmp     [si].boat_danger, WRECKED
        jae     no_wreck
        mov     [si].boat_kind, WRECK
        call    boat_is_lost
        ret
no_wreck:
        mov     ax, home_over
        mov     bx, home_down
        call    distance
        cmp     ax, IN_HARBOR
        ja      still_out
        mov     [si].boat_kind, HOME
        call    boat_is_home
        ret
still_out:
        cmp     scene, MORNING
        je      sees_way        ; by day everyone sees the way
        mov     ax, here_x
        mov     bx, here_y
        call    is_lit
        jnc     in_dark
sees_way:
        mov     [si].boat_knows, KNOWS
in_dark:
        cmp     [si].boat_knows, 0
        jne     knows_way

        mov     ax, rock_over   ; the way to the rock is the way from it, backwards
        neg     ax
        mov     bx, rock_down
        neg     bx
        mov     cx, drift
        jmp     SHORT set_course

knows_way:
        dec     [si].boat_knows
        cmp     [si].boat_danger, NEAR_ROCK
        ja      go_home
; Is the rock in the way? If the way home leads away from it, it isn't. Multiply how far across
; both go, and how far down both go. The sum is above 0 if they point the same way.
        mov     ax, rock_over
        imul    home_over
        mov     bx, ax
        mov     ax, rock_down
        imul    home_down
        add     ax, bx
        jns     go_home
; Go around it: a quarter of a turn from (x, y) is (-y, x). If that leads away from the harbor, go
; around the other side.
        mov     ax, rock_down
        neg     ax
        imul    home_over
        mov     bx, ax
        mov     ax, rock_over
        imul    home_down
        add     bx, ax          ; its sign says which side
        mov     ax, rock_down
        mov     cx, rock_over
        jns     other_side      ; MOV leaves the flags alone
        neg     cx
        jmp     SHORT side_known
other_side:
        neg     ax
side_known:
        mov     bx, rock_over   ; and a little away from it
        sar     bx, 1
        add     ax, bx
        mov     bx, rock_down
        sar     bx, 1
        add     bx, cx
        mov     cx, SAILS
        jmp     SHORT set_course
go_home:
        mov     ax, home_over
        mov     bx, home_down
        mov     cx, SAILS

; A boat is heavy, so its speed only changes a little each turn.
set_course:
        call    aim
        mov     dx, [si].boat_dx
        call    closer
        mov     [si].boat_dx, dx
        add     [si].boat_x, dx
        mov     ax, bx
        mov     dx, [si].boat_dy
        call    closer
        mov     [si].boat_dy, dx
        add     [si].boat_y, dx
        ret
move_boat ENDP

; DX comes closer to AX by 1.
closer  PROC
        cmp     dx, ax
        je      is_there
        jl      go_up
        dec     dx
        ret
go_up:  inc     dx
is_there:
        ret
closer  ENDP

; Where is the boat at SI, and how far from the harbor and the closest rock?
find_boat PROC
        mov     ax, [si].boat_x
        sar     ax, 6
        mov     here_x, ax
        neg     ax
        add     ax, HARBOR_X
        mov     home_over, ax
        mov     ax, [si].boat_y
        sar     ax, 6
        mov     here_y, ax
        neg     ax
        add     ax, HARBOR_Y
        mov     home_down, ax

        mov     [si].boat_danger, 7FFFh
        mov     di, rocks_now
        mov     cx, ROCKS
measure_rock:
        mov     ax, here_x
        sub     ax, [di]
        mov     bx, here_y
        sub     bx, [di + 2]
        mov     dx, ax
        call    distance
        cmp     ax, [si].boat_danger
        jae     not_closer
        mov     [si].boat_danger, ax
        mov     rock_over, dx
        mov     rock_down, bx
not_closer:
        add     di, 4
        loop    measure_rock
        ret
find_boat ENDP

; Draw them into the picture at ES. They are drawn in the colors of the night, and the beam does
; the rest.
draw_boats PROC
        mov     si, OFFSET boats
        mov     cx, MOST_BOATS
draw_next:
        push    cx
        push    si
        cmp     [si].boat_kind, EMPTY
        je      boat_drawn
        mov     ax, [si].boat_x
        sar     ax, 6
        mov     bx, [si].boat_y
        sar     bx, 6
        cmp     [si].boat_kind, HOME
        je      draw_points
        mov     dx, [si].boat_dx
        sar     dx, 15          ; every bit is now the sign: 0, or -1 to face left
        or      dx, 1           ; so 1 or -1
        cmp     [si].boat_kind, WRECK
        mov     si, OFFSET boat_sprite
        jne     draw_boat
        mov     si, OFFSET wreck_sprite
draw_boat:
        call    draw_sprite
        jmp     SHORT boat_drawn
draw_points:
        mov     dx, [si].boat_age       ; the points rise slowly
        shr     dx, 2
        sub     bx, dx
        imul    di, bx, ACROSS
        add     di, ax
        sub     di, 12
        mov     si, OFFSET points_text
        mov     al, WHITE
        call    draw_text
boat_drawn:
        pop     si
        pop     cx
        add     si, SIZE boat
        loop    draw_next
        ret
draw_boats ENDP
