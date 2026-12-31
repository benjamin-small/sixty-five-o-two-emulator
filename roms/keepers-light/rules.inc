; The rules: nights and mornings, oil, points, and how the game plays itself until someone
; presses a key.

NIGHT           EQU 0           ; what is going on
MORNING         EQU 1
OVER            EQU 2

NIGHT_LENGTH    EQU 3000        ; a night in turns: a minute
DAWN_LENGTH     EQU 512         ; how long before its end the sky gets lighter
LAST_BOAT       EQU 400         ; how long before its end the last boat comes
FULL_TANK       EQU 14000
MOST_LOST       EQU 3
BOAT_POINTS     EQU 100
OIL_FOR_POINT   EQU 100         ; what is left of the oil in the morning is worth points

FARTHEST        EQU 4400h       ; how far the lamp turns to either side: a little below level
FASTEST_TURN    EQU 340         ; how far it turns in one turn of the game,
TURN_CHANGES    EQU 34          ; and how fast that changes

BAR             EQU 100         ; how long the bars for oil and night are

PUBLIC  scene, scene_turns, is_demo, night_number, night_turns, oil, score, home_count
PUBLIC  lost_count, next_boat, steer, focus, turn
        .DATA
is_demo         DB 1
leaving         DB 0            ; 1 after someone pressed Escape

title_text      DB "KEEPER'S LIGHT", 0
keys_text       DB 'Left, right: turn   Up: far   Down: wide', 0
start_text      DB 'Press a key to play, or Escape to leave', 0
night_text      DB 'Night '
night_digits    DB 0, 0, 0
hint_text       DB 'Light their way home', 0
status_text     DB 'Score '
score_digits    DB '00000   Home '
home_digits     DB '00   Lost '
lost_digits     DB '0 of 3', 0
oil_text        DB 'Oil', 0
dawn_text       DB 'Dawn', 0
points_text     DB '+100', 0
morning_text    DB 'Good morning', 0
oil_left_text   DB 'The oil that is left: +'
oil_left_digits DB '000', 0
over_text       DB 'Three boats lost', 0
again_text      DB 'Press a key to try again', 0

        .DATA?
scene           DW ?            ; NIGHT, MORNING or OVER
scene_turns     DW ?            ; for how many turns
night_number    DW ?
night_turns     DW ?            ; how far the night is
oil             DW ?
score           DW ?
home_count      DW ?
lost_count      DW ?
next_boat       DW ?            ; how many turns until the next one
steer           DW ?            ; what the keeper wants: -1 to turn left, 1 to turn right
focus           DW ?            ; and 1 for a narrower beam, -1 for a wider one
turning         DW ?            ; how fast the lamp turns now

        .CODE

start_demo PROC
        mov     is_demo, 1
        mov     night_number, 4 ; with enough boats to look at
        call    start_nights
        mov     text_size, 2
        mov     si, OFFSET title_text
        mov     bx, 14
        call    write_middle
        mov     text_size, 1
        call    clear_status
        mov     si, OFFSET keys_text
        mov     bx, MAP_ROWS + 2
        call    write_middle
        mov     si, OFFSET start_text
        mov     bx, MAP_ROWS + 11
        call    write_middle
        ret
start_demo ENDP

start_game PROC
        mov     is_demo, 0
        mov     ax, scene_turns ; when someone starts isn't the same each time
        add     random, ax
        mov     night_number, 1
        call    start_nights
        ret
start_game ENDP

start_nights PROC
        xor     ax, ax
        mov     score, ax
        mov     home_count, ax
        mov     lost_count, ax
        mov     turning, ax
        mov     beam_angle, ax
        mov     beam_spread, (NARROWEST + WIDEST) / 2
        call    start_night
        ret
start_nights ENDP

; Each night has more boats and a stronger sea, up to a point, and the next of the four charts.
start_night PROC
        call    remove_boats
        mov     ax, night_number
        add     ax, 6
        cmp     ax, 14
        jbe     drift_known
        mov     ax, 14
drift_known:
        mov     drift, ax
        mov     ax, night_number
        dec     ax
        and     ax, 3
        imul    ax, ax, CHART_SIZE
        add     ax, OFFSET charts
        mov     rocks_now, ax
        call    draw_chart
        call    draw_status
        xor     ax, ax
        mov     scene, ax       ; NIGHT is 0
        mov     scene_turns, ax
        mov     night_turns, ax
        mov     daylight, ax
        mov     oil, FULL_TANK
        mov     lamp_on, 1
        mov     next_boat, 50
        call    aim_beam
        mov     turns_due, 0    ; all this took a while
        ret
start_night ENDP

; One turn: a 50th of a second.
turn    PROC
        inc     scene_turns
        test    scene_turns, 7
        jnz     same_waves
        inc     waves
same_waves:
        xor     al, al
        xchg    al, pressed     ; look and set it back at once, so that no key gets lost
        cmp     al, ESCAPE
        jne     no_escape
        mov     leaving, 1
        ret
no_escape:
        cmp     is_demo, 0
        je      keeper_plays
        or      al, al
        jz      demo_plays
        call    start_game
        ret
demo_plays:
        call    play_itself
        jmp     SHORT take_turn
keeper_plays:
        push    ax
        call    read_keys
        pop     ax
take_turn:
        cmp     scene, MORNING
        je      in_morning
        ja      is_over

        call    turn_lamp
        call    burn_oil
        call    aim_beam
        call    send_boats
        call    move_boats
        call    pass_night
        ret

; By day the boats that are still out come home by themselves.
in_morning:
        call    move_boats
        cmp     scene_turns, 200
        jb      morning_goes_on
        cmp     scene_turns, 1500
        ja      next_night
        call    count_boats
        or      ax, ax
        jnz     morning_goes_on
next_night:
        cmp     is_demo, 0
        jne     demo_again
        inc     night_number
        call    start_night
morning_goes_on:
        ret

is_over:
        push    ax              ; AL is still the key
        call    move_boats      ; the last wreck, and whoever is still out there
        pop     ax
        cmp     scene_turns, 50
        jb      over_goes_on    ; whoever held a key didn't mean this
        cmp     is_demo, 0
        jne     demo_again
        or      al, al
        jnz     play_again
        cmp     scene_turns, 1000
        jb      over_goes_on
demo_again:
        call    start_demo
over_goes_on:
        ret
play_again:
        call    start_game
        ret
turn    ENDP

; What the arrow keys say. Both at once are as good as none.
read_keys PROC
        mov     al, held + RIGHT
        sub     al, held + LEFT
        cbw
        mov     steer, ax
        mov     al, held + UP
        sub     al, held + DOWN
        cbw
        mov     focus, ax
        ret
read_keys ENDP

turn_lamp PROC
        mov     ax, steer
        imul    ax, ax, FASTEST_TURN    ; how fast it should turn
        mov     bx, turning
        cmp     bx, ax
        je      speed_known
        jl      turn_faster
        sub     bx, TURN_CHANGES
        jmp     SHORT speed_known
turn_faster:
        add     bx, TURN_CHANGES
speed_known:
        mov     turning, bx
        add     bx, beam_angle
        cmp     bx, FARTHEST
        jle     not_too_right
        mov     bx, FARTHEST
        mov     turning, 0
not_too_right:
        cmp     bx, -FARTHEST
        jge     not_too_left
        mov     bx, -FARTHEST
        mov     turning, 0
not_too_left:
        mov     beam_angle, bx

        mov     ax, beam_spread
        sub     ax, focus
        cmp     ax, NARROWEST
        jl      spread_known
        cmp     ax, WIDEST
        jg      spread_known
        mov     beam_spread, ax
spread_known:
        ret
turn_lamp ENDP

; A narrow beam is brighter, and takes up to six times as much oil.
burn_oil PROC
        mov     ax, WIDEST
        sub     ax, beam_spread
        shr     ax, 3
        add     ax, 2
        sub     oil, ax
        ja      oil_left
        mov     oil, 0
        mov     lamp_on, 0      ; dark until morning
oil_left:
        ret
burn_oil ENDP

; Let a new boat come when it is time, if there aren't too many for this night.
send_boats PROC
        dec     next_boat
        jnz     boats_sent
        mov     next_boat, 25   ; look again soon
        cmp     night_turns, NIGHT_LENGTH - LAST_BOAT
        ja      boats_sent
        call    count_boats
        mov     bx, night_number
        add     bx, 2
        cmp     bx, MOST_BOATS
        jbe     most_known
        mov     bx, MOST_BOATS
most_known:
        cmp     ax, bx
        jae     boats_sent
        call    launch_boat
        imul    ax, night_number, 40
        neg     ax
        add     ax, 400
        cmp     ax, 120
        jge     gap_known
        mov     ax, 120
gap_known:
        mov     next_boat, ax
boats_sent:
        ret
send_boats ENDP

; A boat reached the harbor.
boat_is_home PROC
        inc     home_count
        add     score, BOAT_POINTS
        call    draw_status
        ret
boat_is_home ENDP

; A boat ran onto a rock. Three of those end the game.
boat_is_lost PROC
        cmp     scene, OVER
        je      already_over
        inc     lost_count
        call    draw_status
        cmp     lost_count, MOST_LOST
        jb      already_over
        mov     scene, OVER
        mov     scene_turns, 0
        mov     lamp_on, 0
        cmp     is_demo, 0
        jne     already_over
        push    si
        mov     text_size, 2
        mov     si, OFFSET over_text
        mov     bx, 50
        call    write_middle
        mov     text_size, 1
        mov     si, OFFSET again_text
        mov     bx, 76
        call    write_middle
        pop     si
already_over:
        ret
boat_is_lost ENDP

pass_night PROC
        cmp     scene, NIGHT
        jne     night_goes_on   ; the last boat was lost in this turn
        inc     night_turns
        mov     ax, night_turns
        sub     ax, NIGHT_LENGTH - DAWN_LENGTH
        jle     night_goes_on
        shr     ax, 3           ; 512 turns, and 64 steps
        mov     daylight, ax
        cmp     night_turns, NIGHT_LENGTH
        jb      night_goes_on

        mov     scene, MORNING
        mov     scene_turns, 0
        mov     lamp_on, 0
        cmp     is_demo, 0
        jne     night_goes_on
        mov     ax, oil
        xor     dx, dx
        mov     bx, OIL_FOR_POINT
        div     bx
        add     score, ax
        mov     di, OFFSET oil_left_digits + 3
        mov     cx, 3
        call    write_number
        call    draw_status
        mov     text_size, 2
        mov     si, OFFSET morning_text
        mov     bx, 50
        call    write_middle
        mov     text_size, 1
        mov     si, OFFSET oil_left_text
        mov     bx, 76
        call    write_middle
night_goes_on:
        ret
pass_night ENDP

; Play without anyone. It decides what the keys would say, and all the rest is as in a real
; game. It looks after the boat that is in the most danger: the one closest to a rock that
; doesn't know the way.
play_itself PROC
        xor     ax, ax
        mov     steer, ax
        mov     focus, ax
        xor     di, di          ; the boat it has found
        mov     dx, 7FFFh       ; and its danger
        mov     si, OFFSET boats
        mov     cx, MOST_BOATS
look_at_boat:
        cmp     [si].boat_kind, AFLOAT
        jne     not_worse
        mov     ax, [si].boat_knows
        shl     ax, 3           ; one that knows the way can wait
        add     ax, [si].boat_danger
        cmp     ax, dx
        jae     not_worse
        mov     dx, ax
        mov     di, si
not_worse:
        add     si, SIZE boat
        loop    look_at_boat
        or      di, di
        jz      nothing_to_do
        mov     ax, [di].boat_x
        sar     ax, 6
        mov     bx, [di].boat_y
        sar     bx, 6
        call    look_along
        or      cx, cx
        jle     turn_there      ; behind the lamp
        mov     ax, cx          ; far to the side of the beam?
        shr     ax, 4
        mov     bx, si
        or      bx, bx
        jns     side_is_known
        neg     bx
side_is_known:
        cmp     bx, ax
        jl      set_focus
turn_there:
        mov     steer, 1
        or      si, si
        js      set_focus
        mov     steer, -1
set_focus:
        mov     focus, 1
        add     cx, 10
        cmp     cx, beam_reach
        jg      nothing_to_do   ; it has to go further
        mov     focus, -1
        add     cx, 30
        cmp     cx, beam_reach
        jl      nothing_to_do   ; it goes too far, which takes oil
        mov     focus, 0
nothing_to_do:
        ret
play_itself ENDP

; The line of words below the map, which is part of the chart.
draw_status PROC
        cmp     is_demo, 0
        je      not_in_demo
        ret                     ; the demo shows the keys there
not_in_demo:
        push    si
        call    clear_status
        mov     ax, score
        mov     di, OFFSET score_digits + 5
        mov     cx, 5
        call    write_number
        mov     ax, home_count
        mov     di, OFFSET home_digits + 2
        mov     cx, 2
        call    write_number
        mov     ax, lost_count
        mov     di, OFFSET lost_digits + 1
        mov     cx, 1
        call    write_number
        mov     si, OFFSET status_text
        mov     bx, MAP_ROWS + 2
        call    write_middle
        mov     al, GRAY
        mov     si, OFFSET oil_text
        mov     di, (MAP_ROWS + 11) * ACROSS + 16
        call    draw_text
        mov     al, GRAY
        mov     si, OFFSET dawn_text
        mov     di, (MAP_ROWS + 11) * ACROSS + 164
        call    draw_text
        pop     si
        ret
draw_status ENDP

clear_status PROC
        mov     es, chart
        mov     di, MAP_ROWS * ACROSS
        mov     cx, ACROSS
        mov     dx, 200 - MAP_ROWS
        mov     al, BLACK
        call    draw_bar
        ret
clear_status ENDP

; Write the text at SI in the middle of row BX of the chart, with a shadow.
write_middle PROC
        mov     es, chart
        mov     di, si
        mov     cx, ACROSS      ; what is left beside it
        mov     ax, text_size
        shl     ax, 3
measure_letter:
        cmp     BYTE PTR [di], 0
        je      is_measured
        sub     cx, ax
        inc     di
        jmp     measure_letter
is_measured:
        shr     cx, 1
        imul    di, bx, ACROSS
        add     di, cx
        push    si
        push    di
        add     di, text_size   ; to the right,
        imul    ax, text_size, ACROSS
        add     di, ax          ; and down
        mov     al, BLACK
        call    draw_text
        pop     di
        pop     si
        mov     al, WHITE
        call    draw_text
        ret
write_middle ENDP

; Write the number in AX as CX digits, the last of them in front of DI.
write_number PROC
        mov     bx, 10
next_digit:
        xor     dx, dx
        div     bx              ; the rest is the last digit
        add     dl, '0'
        dec     di
        mov     [di], dl
        loop    next_digit
        ret
write_number ENDP

; What changes too often to be on the chart. This goes into each picture, at ES.
draw_words PROC
        cmp     is_demo, 0
        jne     words_drawn
        mov     ax, oil
        xor     dx, dx
        mov     bx, FULL_TANK / BAR
        div     bx
        mov     bl, AMBER
        cmp     ax, BAR / 5
        ja      oil_color_known
        mov     bl, RED
oil_color_known:
        mov     di, (MAP_ROWS + 12) * ACROSS + 48
        call    draw_gauge
        mov     ax, night_turns
        xor     dx, dx
        mov     cx, NIGHT_LENGTH / BAR
        div     cx
        mov     bl, WHITE
        mov     di, (MAP_ROWS + 12) * ACROSS + 204
        call    draw_gauge

        cmp     scene, NIGHT
        jne     words_drawn
        cmp     scene_turns, 125
        ja      words_drawn
        mov     ax, night_number
        mov     cx, 1           ; digit
        cmp     ax, 10
        jb      digits_known
        inc     cx
digits_known:
        mov     di, OFFSET night_digits
        add     di, cx
        call    write_number
        mov     text_size, 2
        mov     si, OFFSET night_text
        mov     di, 50 * ACROSS + 104
        mov     al, WHITE
        call    draw_text
        mov     text_size, 1
        cmp     night_number, 1
        jne     words_drawn
        mov     si, OFFSET hint_text
        mov     di, 74 * ACROSS + 80
        mov     al, WHITE
        call    draw_text
words_drawn:
        ret
draw_words ENDP

; A bar at DI that is filled up to AX, in color BL.
draw_gauge PROC
        push    ax
        push    di
        mov     cx, BAR
        mov     dx, 5
        mov     al, FRAME
        call    draw_bar
        pop     di
        pop     cx
        jcxz    gauge_drawn     ; nothing to fill
        mov     dx, 5
        mov     al, bl
        call    draw_bar
gauge_drawn:
        ret
draw_gauge ENDP
