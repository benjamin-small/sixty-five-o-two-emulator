; Pictures made of text. Each pixel is one of four colors, and is twice as wide
; as it is high: `.` shows what is behind, `o` and `y` are the two colors that all
; characters share, and `#` is the character's own.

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
