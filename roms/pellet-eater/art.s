; All the game's pictures.
;
; Animals and scenery are in multicolor. Each pixel is one of four colors, and
; is twice as wide as it is high:
;
;   .  the floor, which shows through     o  orange
;   #  its own color                      y  yellow

; A byte holds four pixels, two bits each: 00 for `.`, 01 for `o`, 10 for `y` and
; 11 for `#`.
.macro four_pixels p1, p2, p3, p4
        .byte ((p1 = 'o') + (p1 = 'y') * 2 + (p1 = '#') * 3) << 6 | ((p2 = 'o') + (p2 = 'y') * 2 + (p2 = '#') * 3) << 4 | ((p3 = 'o') + (p3 = 'y') * 2 + (p3 = '#') * 3) << 2 | ((p4 = 'o') + (p4 = 'y') * 2 + (p4 = '#') * 3)
.endmacro

; One row of a picture, 4 or 8 pixels wide.
.macro pixels art
        .repeat .strlen(art) / 4, i
            four_pixels {.strat(art, i*4)}, {.strat(art, i*4+1)}, {.strat(art, i*4+2)}, {.strat(art, i*4+3)}
        .endrepeat
.endmacro

; The same, but facing the other way.
.macro mirrored art
        .repeat .strlen(art) / 4, i
            four_pixels {.strat(art, .strlen(art)-1-i*4)}, {.strat(art, .strlen(art)-2-i*4)}, {.strat(art, .strlen(art)-3-i*4)}, {.strat(art, .strlen(art)-4-i*4)}
        .endrepeat
.endmacro

.segment "RODATA"

; Characters. The letters and digits have the same numbers as on any C64.
characters:
        .res 8                  ; 0 is not used
        .byte $7E, $66, $66, $7E, $66, $66, $66, $00  ; A
        .byte $7C, $66, $66, $7C, $66, $66, $7C, $00  ; B
        .byte $7E, $60, $60, $60, $60, $60, $7E, $00  ; C
        .byte $7C, $66, $66, $66, $66, $66, $7C, $00  ; D
        .byte $7E, $60, $60, $7C, $60, $60, $7E, $00  ; E
        .byte $7E, $60, $60, $7C, $60, $60, $60, $00  ; F
        .byte $7E, $60, $60, $6E, $66, $66, $7E, $00  ; G
        .byte $66, $66, $66, $7E, $66, $66, $66, $00  ; H
        .byte $3C, $18, $18, $18, $18, $18, $3C, $00  ; I
        .byte $0E, $06, $06, $06, $66, $66, $7E, $00  ; J
        .byte $66, $6C, $78, $70, $78, $6C, $66, $00  ; K
        .byte $60, $60, $60, $60, $60, $60, $7E, $00  ; L
        .byte $63, $77, $7F, $6B, $63, $63, $63, $00  ; M
        .byte $66, $76, $7E, $7E, $6E, $66, $66, $00  ; N
        .byte $7E, $66, $66, $66, $66, $66, $7E, $00  ; O
        .byte $7E, $66, $66, $7E, $60, $60, $60, $00  ; P
        .byte $7E, $66, $66, $66, $66, $6C, $76, $00  ; Q
        .byte $7E, $66, $66, $7E, $78, $6C, $66, $00  ; R
        .byte $7E, $60, $60, $7E, $06, $06, $7E, $00  ; S
        .byte $7E, $18, $18, $18, $18, $18, $18, $00  ; T
        .byte $66, $66, $66, $66, $66, $66, $7E, $00  ; U
        .byte $66, $66, $66, $66, $66, $3C, $18, $00  ; V
        .byte $63, $63, $63, $6B, $7F, $77, $63, $00  ; W
        .byte $66, $66, $3C, $18, $3C, $66, $66, $00  ; X
        .byte $66, $66, $66, $7E, $18, $18, $18, $00  ; Y
        .byte $7E, $06, $0C, $18, $30, $60, $7E, $00  ; Z
        .res 5*8
        .byte $00, $00, $00, $00, $00, $00, $00, $00  ; space
        .byte $18, $18, $18, $18, $18, $00, $18, $00  ; !
        .res 11*8
        .byte $00, $00, $00, $7E, $00, $00, $00, $00  ; -
        .res 2*8
        .byte $7E, $66, $6E, $7E, $76, $66, $7E, $00  ; 0
        .byte $18, $38, $18, $18, $18, $18, $3C, $00  ; 1
        .byte $7E, $06, $06, $7E, $60, $60, $7E, $00  ; 2
        .byte $7E, $06, $06, $3E, $06, $06, $7E, $00  ; 3
        .byte $66, $66, $66, $7E, $06, $06, $06, $00  ; 4
        .byte $7E, $60, $60, $7E, $06, $06, $7E, $00  ; 5
        .byte $7E, $60, $60, $7E, $66, $66, $7E, $00  ; 6
        .byte $7E, $06, $06, $0C, $18, $18, $18, $00  ; 7
        .byte $7E, $66, $66, $7E, $66, $66, $7E, $00  ; 8
        .byte $7E, $66, $66, $7E, $06, $06, $7E, $00  ; 9
        .res 6*8

; From here on, characters for scenery.
SOIL_TILE = $40                 ; 16 of them: see `shape_soil`
        ; soil on no side
        pixels ".oo."
        pixels "o.o#"
        pixels "#ooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels "oooo"
        pixels "#o.o"
        pixels ".##."
        ; soil above
        pixels "oooo"
        pixels "o.o#"
        pixels "#ooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels "oooo"
        pixels "#o.o"
        pixels ".##."
        ; soil right
        pixels ".ooo"
        pixels "o.oo"
        pixels "#ooo"
        pixels "ooo#"
        pixels "oooo"
        pixels "oooo"
        pixels "#o.o"
        pixels ".###"
        ; soil above, right
        pixels "oooo"
        pixels "o.oo"
        pixels "#ooo"
        pixels "ooo#"
        pixels "oooo"
        pixels "oooo"
        pixels "#o.o"
        pixels ".###"
        ; soil below
        pixels ".oo."
        pixels "o.o#"
        pixels "#ooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels "oooo"
        pixels "#o.o"
        pixels "ooo#"
        ; soil above, below
        pixels "oooo"
        pixels "o.o#"
        pixels "#ooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels "oooo"
        pixels "#o.o"
        pixels "ooo#"
        ; soil right, below
        pixels ".ooo"
        pixels "o.oo"
        pixels "#ooo"
        pixels "ooo#"
        pixels "oooo"
        pixels "oooo"
        pixels "#o.o"
        pixels "oooo"
        ; soil above, right, below
        pixels "oooo"
        pixels "o.oo"
        pixels "#ooo"
        pixels "ooo#"
        pixels "oooo"
        pixels "oooo"
        pixels "#o.o"
        pixels "oooo"
        ; soil left
        pixels "ooo."
        pixels "o.o#"
        pixels "oooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels "#ooo"
        pixels "oo.o"
        pixels "###."
        ; soil above, left
        pixels "oooo"
        pixels "o.o#"
        pixels "oooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels "#ooo"
        pixels "oo.o"
        pixels "###."
        ; soil right, left
        pixels "oooo"
        pixels "o.oo"
        pixels "oooo"
        pixels "ooo#"
        pixels "oooo"
        pixels "#ooo"
        pixels "oo.o"
        pixels "####"
        ; soil above, right, left
        pixels "oooo"
        pixels "o.oo"
        pixels "oooo"
        pixels "ooo#"
        pixels "oooo"
        pixels "#ooo"
        pixels "oo.o"
        pixels "####"
        ; soil below, left
        pixels "ooo."
        pixels "o.o#"
        pixels "oooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels "#ooo"
        pixels "oo.o"
        pixels "ooo#"
        ; soil above, below, left
        pixels "oooo"
        pixels "o.o#"
        pixels "oooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels "#ooo"
        pixels "oo.o"
        pixels "ooo#"
        ; soil right, below, left
        pixels "oooo"
        pixels "o.oo"
        pixels "oooo"
        pixels "ooo#"
        pixels "oooo"
        pixels "#ooo"
        pixels "oo.o"
        pixels "oooo"
        ; soil above, right, below, left
        pixels "oooo"
        pixels "o.oo"
        pixels "oooo"
        pixels "ooo#"
        pixels "oooo"
        pixels "#ooo"
        pixels "oo.o"
        pixels "oooo"

PELLET_TILE = $50               ; Four of them, to make 2 by 2
        ; top left
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...y"
        pixels "..yy"
        pixels "..yy"
        ; top right
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "y..."
        pixels "#y.."
        pixels "yy.."
        ; bottom left
        pixels "..yy"
        pixels "..oy"
        pixels "...o"
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        ; bottom right
        pixels "yy.."
        pixels "yo.."
        pixels "o..."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."

NEST_TILE = $54
        ; top left
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "y..."
        pixels "yy.."
        pixels "yyo."
        ; top right
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...y"
        pixels "..oy"
        pixels ".oyy"
        ; bottom left
        pixels "oyyo"
        pixels "yoyy"
        pixels "yyoy"
        pixels "oyyo"
        pixels ".yoy"
        pixels ".oyo"
        pixels "..yy"
        pixels "...."
        ; bottom right
        pixels "oyyo"
        pixels "yyoy"
        pixels "yoyy"
        pixels "oyyo"
        pixels "yoy."
        pixels "oyo."
        pixels "yy.."
        pixels "...."

STONES_TILE = $58
        ; top left
        pixels "oooo"
        pixels "o.oo"
        pixels "ooo#"
        pixels "oo#y"
        pixels "o#yy"
        pixels "o#yo"
        pixels "oo##"
        pixels "oooo"
        ; top right
        pixels "oooo"
        pixels "oo#o"
        pixels "#ooo"
        pixels "y#oo"
        pixels "oo#o"
        pixels "oo#o"
        pixels "##oo"
        pixels "oo.o"
        ; bottom left
        pixels "o.oo"
        pixels "oooo"
        pixels "oooo"
        pixels "ooo#"
        pixels "ooo#"
        pixels ".ooo"
        pixels "oooo"
        pixels "oo#o"
        ; bottom right
        pixels "oooo"
        pixels "o##o"
        pixels "#yy#"
        pixels "yyo#"
        pixels "yoo#"
        pixels "###o"
        pixels "oooo"
        pixels "o.oo"

FULL_TILE = $5C                 ; For the status line: a pellet in the cheeks
        pixels "...."
        pixels ".yy."
        pixels ".y#."
        pixels ".yy."
        pixels ".yy."
        pixels ".oo."
        pixels "...."
        pixels "...."

EMPTY_TILE = $5D                ; and room for one
        pixels "...."
        pixels "...."
        pixels "...."
        pixels ".oo."
        pixels ".oo."
        pixels "...."
        pixels "...."
        pixels "...."

LIFE_TILE = $5E
        pixels "...."
        pixels "o.o."
        pixels "###."
        pixels "#.#."
        pixels "###."
        pixels ".#.."
        pixels "...."
        pixels "...."

FLOOR_TILE = $5F
        .res 8

; What color each piece of scenery uses for "its own color", from $40 to $5F.
object_colors:
        .res 16, BLACK + MULTI          ; Soil
        .res 4, WHITE + MULTI           ; Pellet
        .res 4, WHITE + MULTI           ; Nest
        .res 4, BLACK + MULTI           ; Stones
        .res 2, WHITE + MULTI           ; Cheeks
        .res 1, WHITE + MULTI           ; Life
        .res 1, WHITE + MULTI           ; Floor

; The animals, 8 pixels by 16. Each is written as a macro, so that the same
; drawing can be used both ways round: `draw` is `pixels` or `mirrored`.

.macro hamster_side draw
        draw "........"
        draw "........"
        draw "........"
        draw "...oo..."
        draw "..oo##.."
        draw ".oo####."
        draw "ooo#.##."
        draw "ooo###o."
        draw "oo#####."
        draw "oo####.."
        draw "y#####.."
        draw ".#####.."
        draw ".#..#..."
        draw ".yy.yy.."
        draw "........"
        draw "........"
.endmacro
.macro hamster_side_step draw
        draw "........"
        draw "........"
        draw "........"
        draw "...oo..."
        draw "..oo##.."
        draw ".oo####."
        draw "ooo#.##."
        draw "ooo###o."
        draw "oo#####."
        draw "oo####.."
        draw "y#####.."
        draw ".#####.."
        draw "..##...."
        draw "..yy...."
        draw "........"
        draw "........"
.endmacro
.macro hamster_up draw
        draw "........"
        draw ".o....o."
        draw ".oo##oo."
        draw ".######."
        draw ".######."
        draw ".##oo##."
        draw "..oooo.."
        draw ".oooooo."
        draw "oooooooo"
        draw "oooooooo"
        draw "oooooooo"
        draw "#oooooo#"
        draw ".##yy##."
        draw ".yy....."
        draw "........"
        draw "........"
.endmacro
.macro hamster_down draw
        draw "........"
        draw ".o....o."
        draw ".oo##oo."
        draw ".######."
        draw ".#.##.#."
        draw ".######."
        draw ".##yy##."
        draw "..####.."
        draw ".o####o."
        draw "oo####oo"
        draw "oo####oo"
        draw "oo####oo"
        draw ".o####o."
        draw ".yy....."
        draw "........"
        draw "........"
.endmacro

; With its cheeks stuffed.
.macro stuffed_side draw
        draw "........"
        draw "........"
        draw "...oo..."
        draw "..oo##.."
        draw ".oo####."
        draw "ooo#.##."
        draw "ooo####o"
        draw "oo#o####"
        draw "oo#o####"
        draw "oo##o###"
        draw "y######."
        draw ".#####.."
        draw ".#..#..."
        draw ".yy.yy.."
        draw "........"
        draw "........"
.endmacro
.macro stuffed_side_step draw
        draw "........"
        draw "........"
        draw "...oo..."
        draw "..oo##.."
        draw ".oo####."
        draw "ooo#.##."
        draw "ooo####o"
        draw "oo#o####"
        draw "oo#o####"
        draw "oo##o###"
        draw "y######."
        draw ".#####.."
        draw "..##...."
        draw "..yy...."
        draw "........"
        draw "........"
.endmacro
.macro stuffed_up draw
        draw "........"
        draw ".o....o."
        draw ".oo##oo."
        draw ".######."
        draw "########"
        draw "########"
        draw "##oooo##"
        draw ".oooooo."
        draw "oooooooo"
        draw "oooooooo"
        draw "oooooooo"
        draw "#oooooo#"
        draw ".##yy##."
        draw ".yy....."
        draw "........"
        draw "........"
.endmacro
.macro stuffed_down draw
        draw "........"
        draw ".o....o."
        draw ".oo##oo."
        draw ".######."
        draw ".#.##.#."
        draw "########"
        draw "###yy###"
        draw "########"
        draw ".######."
        draw "oo####oo"
        draw "oo####oo"
        draw "oo####oo"
        draw ".o####o."
        draw ".yy....."
        draw "........"
        draw "........"
.endmacro

.macro hamster_curled draw
        draw "........"
        draw "........"
        draw "........"
        draw "........"
        draw "..oooo.."
        draw ".oooooo."
        draw "oooo##oo"
        draw "ooo####o"
        draw "oo#..##o"
        draw "oo######"
        draw "o###yy##"
        draw "oo######"
        draw ".oo####."
        draw "..oooo.."
        draw "........"
        draw "........"
.endmacro

.macro owl_wings_in draw
        draw "........"
        draw "#......#"
        draw "##.##.##"
        draw "########"
        draw "#yy##yy#"
        draw "#y.##.y#"
        draw "#yy##yy#"
        draw "###oo###"
        draw "o##oo##o"
        draw "oo####oo"
        draw "oo#yy#oo"
        draw "oo####oo"
        draw "oo#yy#oo"
        draw ".o####o."
        draw "..o..o.."
        draw "........"
.endmacro
.macro owl_wings_out draw
        draw "........"
        draw "#......#"
        draw "##.##.##"
        draw "########"
        draw "#yy##yy#"
        draw "#y.##.y#"
        draw "#yy##yy#"
        draw "o##oo##o"
        draw "o##oo##o"
        draw "o.####.o"
        draw "o.#yy#.o"
        draw "..####.."
        draw "..#yy#.."
        draw "...##..."
        draw "..o..o.."
        draw "........"
.endmacro

; Two pictures for each way, in the order up, right, down, left.
pictures:
        hamster_up pixels
        hamster_up mirrored
        hamster_side pixels
        hamster_side_step pixels
        hamster_down pixels
        hamster_down mirrored
        hamster_side mirrored
        hamster_side_step mirrored
STUFFED_IMAGE = 8
        stuffed_up pixels
        stuffed_up mirrored
        stuffed_side pixels
        stuffed_side_step pixels
        stuffed_down pixels
        stuffed_down mirrored
        stuffed_side mirrored
        stuffed_side_step mirrored
CURLED_IMAGE = 16
        hamster_curled pixels
OWL_IMAGE = 17
        owl_wings_in pixels
        owl_wings_out pixels
.segment "CODE"
