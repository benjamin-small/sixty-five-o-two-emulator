; How hard each fleet is, and what shape. Everything that sets the difficulty is
; here, so this is the place to change it.

; One column for each fleet. From the last on, they stay as they are.
LEVELS = 8

level_fleet_speed:              ; 256ths of a row to move each turn
        .byte  90, 110, 130, 150, 170, 190, 210, 230
level_raid_wait:                ; Turns between raids, 50 to a second
        .byte 100,  90,  80,  75,  70,  65,  60,  55
level_slime_wait:               ; and between drops of slime
        .byte 110,  95,  85,  75,  65,  55,  50,  45
level_raider_speed:             ; 256ths of a line each turn, climbing. They
        .byte 130, 150, 170, 190, 205, 220, 235, 250 ; dive 2 lines faster

; The fleets, used in turn. Each is 4 rows of 8.
FLEETS = 6

fleet_shapes:
        .byte "XXX..XXX"        ; Geese
        .byte ".XXXXXX."
        .byte "..XXXX.."
        .byte "...XX..."

        .byte "...XX..."        ; Arrowhead
        .byte "..XXXX.."
        .byte ".XXXXXX."
        .byte "XX.XX.XX"

        .byte ".XXXXXX."        ; Ring
        .byte "XX....XX"
        .byte "XX....XX"
        .byte ".XXXXXX."

        .byte "X.X.X.X."        ; Checkers
        .byte ".X.X.X.X"
        .byte "X.X.X.X."
        .byte ".X.X.X.X"

        .byte "X..XX..X"        ; Wings
        .byte "XX.XX.XX"
        .byte "XXXXXXXX"
        .byte ".X....X."

        .byte ".XX..XX."        ; A heart, though they don't mean it
        .byte "XXXXXXXX"
        .byte ".XXXXXX."
        .byte "...XX..."

fleet_shape_place_low:
.repeat FLEETS, i
        .byte <(fleet_shapes + i*ALIENS)
.endrepeat
fleet_shape_place_high:
.repeat FLEETS, i
        .byte >(fleet_shapes + i*ALIENS)
.endrepeat
