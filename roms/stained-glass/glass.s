; Which glass each tile of the window is made of: red, blue, green or violet. Each has three
; shades, which are in `palette` in `main.s`.
;
; With the chip's help, these are the colors you see. The chip also needs to know which bank
; each tile's shape is in, and wants both in one byte: two bits for the colors, and six for
; the bank.
;
; The console alone can't use this. It takes one choice for each square of four tiles, and
; `share_colors` in `draw.s` finds those by looking at the first tile of each.

.macro glass letters
        .assert .strlen(letters) = WINDOW_WIDTH, error, "a row is 20 tiles"
        .repeat .strlen(letters), at
            .if .strat(letters, at) = 'r'
                .byte RED << 6 | its_bank
            .elseif .strat(letters, at) = 'b'
                .byte BLUE << 6 | its_bank
            .elseif .strat(letters, at) = 'g'
                .byte GREEN << 6 | its_bank
            .else
                .byte VIOLET << 6 | its_bank    ; The dark around it could be any
            .endif
        .endrepeat
.endmacro

glass_map:
        its_bank .set 0
        glass ".........bb........."
        glass "......bbbbbbbb......"
        glass ".....bbbbbbbbbb....."
        glass "....bbbbbbbbbbbb...."
        glass "...bbbbbbbbbbbbbb..."
        glass "..bbbbbbrrrrbbbbbb.."
        glass "..bbbbbrrrrrrbbvvb.."
        glass ".bbbbbbrrrrrrbvvvbb."
        glass ".bbvvbbrrrrrrbbbbbb."
        glass ".bvvvvbrrrrrrbbbbbb."

        its_bank .set 1
        glass ".bbbbbbbrrrrbbbbbbb."
        glass ".bbbbbbbbbbbbbbbbbb."
        glass ".rbbbbbbbbbbbbbbbbv."
        glass ".vbbbbbbbbbbbrrrrrg."
        glass ".ggrrrggggbbbrrrrrr."
        glass ".rgrvrgggggggrrvrrv."
        glass ".vgrrrgggggggrrrrrg."
        glass ".gggggggggggggggggr."
        glass ".rggggggggggggggggv."
        glass ".vggggggggggggggggg."

        its_bank .set 2
        glass ".gbbbbbbbbrbbbbbbbr."
        glass ".rbbbbbbvvvvbbbbbbv."
        glass ".vbbbbrrrrrrrrbbbbg."
        glass ".gbbbbbrrrrrrbbbbbr."
        glass ".rbbbbbbbbbbbbbbbbv."
        glass ".vbbbbbbbbbbbbbbbbg."
        glass ".gvbrvgrgvbrvgrgvbr."
        glass ".rvgrgvbrvgrgvbrvgv."

        ; Below the window is a line of text, and nothing
        its_bank .set LETTERS
        glass "...................."
        glass "...................."
