; What everything looks like.
;
; `o` is white. `y` is gray in the sky, and orange in the soil. `#` is the color
; of the row it is on, which is green for most of the sky.

.include "pictures.inc"

.segment "RODATA"

characters:
.include "letters.s"

; From here on, characters for scenery. Where one picture takes four, they go
; down the left side and then down the right.
.assert * = characters + FLEET_TILE*8, error, "the letters have moved"
        .res 4*6*8              ; The fleet: see `show_shapes`

; A puff, where an alien was.
        ; left
        pixels "...."
        pixels "..o."
        pixels ".#.."
        pixels "...o"
        pixels "#..o"
        pixels "...o"
        pixels ".#.."
        pixels "..o."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        ; right
        pixels "...."
        pixels ".o.."
        pixels "..#."
        pixels "o..."
        pixels "o..#"
        pixels "o..."
        pixels "..#."
        pixels ".o.."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."

; A turnip in the patch. Its leaves and its root are in different rows, so `#`
; is green at the top and purple at the bottom.
        ; left
        pixels "...#"
        pixels ".#.#"
        pixels ".###"
        pixels "..##"
        pixels "...#"
        pixels "...#"
        pixels "...#"
        pixels "..##"
        pixels ".###"
        pixels ".###"
        pixels ".ooo"
        pixels ".ooo"
        pixels "..oo"
        pixels "...o"
        pixels "...o"
        pixels "...."
        ; right
        pixels "...."
        pixels ".#.."
        pixels "###."
        pixels "##.."
        pixels "#..."
        pixels "#..."
        pixels "#..."
        pixels "##.."
        pixels "###."
        pixels "###."
        pixels "ooo."
        pixels "ooo."
        pixels "oo.."
        pixels "o..."
        pixels "...."
        pixels "...."

; The hole where a turnip was.
        ; left
        pixels "...."
        pixels "...."
        pixels "..yy"
        pixels ".y.."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        ; right
        pixels "...."
        pixels "...."
        pixels "yy.."
        pixels "..y."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."

; Soil. Four of them, so that it doesn't look too regular.
        pixels "...."
        pixels "...."
        pixels ".y.."
        pixels "...."
        pixels "...."
        pixels "...y"
        pixels "...."
        pixels "...."

        pixels "...."
        pixels "y..."
        pixels "...."
        pixels "...."
        pixels "..y."
        pixels "...."
        pixels "...."
        pixels "...."

        pixels "...."
        pixels "...."
        pixels "...."
        pixels ".yy."
        pixels "...."
        pixels "...."
        pixels "y..."
        pixels "...."

        pixels "..y."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels ".y.."
        pixels "...."
        pixels "...."

        .res (FIRST_SPARE - SOIL_TILE - 4) * 8

; Small things that fly about, one tile each. `thing_shape` in draw.s says where
; each kind starts.
small_shapes:
        ; peas, 0 to 3 pixels along
        pixels "#..."
        pixels "o..."
        pixels "#..."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."

        pixels ".#.."
        pixels ".o.."
        pixels ".#.."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."

        pixels "..#."
        pixels "..o."
        pixels "..#."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."

        pixels "...#"
        pixels "...o"
        pixels "...#"
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."

        ; slime
        pixels ".#.."
        pixels ".#.."
        pixels "##.."
        pixels "#o#."
        pixels "###."
        pixels ".#.."
        pixels "...."
        pixels "...."
        ; a turnip's left side, 0 to 3 pixels along
        pixels "#..#"
        pixels ".##."
        pixels "oooo"
        pixels "oooo"
        pixels "oooo"
        pixels ".oo."
        pixels ".oo."
        pixels ".o.."

        pixels ".#.."
        pixels "..##"
        pixels ".ooo"
        pixels ".ooo"
        pixels ".ooo"
        pixels "..oo"
        pixels "..oo"
        pixels "..o."

        pixels "..#."
        pixels "...#"
        pixels "..oo"
        pixels "..oo"
        pixels "..oo"
        pixels "...o"
        pixels "...o"
        pixels "...o"

        pixels "...#"
        pixels "...."
        pixels "...o"
        pixels "...o"
        pixels "...o"
        pixels "...."
        pixels "...."
        pixels "...."

        ; and its right side
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."

        pixels "#..."
        pixels "...."
        pixels "o..."
        pixels "o..."
        pixels "o..."
        pixels "...."
        pixels "...."
        pixels "...."

        pixels ".#.."
        pixels "#..."
        pixels "oo.."
        pixels "oo.."
        pixels "oo.."
        pixels "o..."
        pixels "o..."
        pixels "...."

        pixels "..#."
        pixels "##.."
        pixels "ooo."
        pixels "ooo."
        pixels "ooo."
        pixels "oo.."
        pixels "oo.."
        pixels "o..."
        ; splat
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "...."
        pixels "..#."
        pixels "#..#"
        pixels "o.oo"
        pixels "oooo"
.assert * = small_shapes + SMALL_SHAPES*8, error, "SMALL_SHAPES is wrong"

; Animals are 8 pixels wide and 16 lines high. Aliens are 9, which leaves room for
; a turnip.
.macro turnip_below
        pixels "..#..#.."
        pixels "..#..#.."
        pixels "...##..."
        pixels "..oooo.."
        pixels "..oooo.."
        pixels "...oo..."
        pixels "...o...."
.endmacro
.macro nothing_below
        .res 7*2, 0
.endmacro

; A saucer, with someone looking out.
.macro saucer
        pixels "...oo..."
        pixels "..o##o.."
        pixels ".o#yy#o."
        pixels ".######."
        pixels "########"
        pixels "#yy##yy#"
        pixels ".######."
        pixels "..y..y.."
        pixels ".y....y."
.endmacro
.macro saucer_flap
        pixels "...oo..."
        pixels "..o##o.."
        pixels ".o#yy#o."
        pixels ".######."
        pixels "########"
        pixels "##yyyy##"
        pixels ".######."
        pixels "..y..y.."
        pixels "..y..y.."
.endmacro

; A jelly with one big eye.
.macro jelly
        pixels "..####.."
        pixels ".######."
        pixels "##oooo##"
        pixels "##oyyo##"
        pixels "##oooo##"
        pixels "########"
        pixels "########"
        pixels "#.##.##."
        pixels "#..#..#."
.endmacro
.macro jelly_flap
        pixels "..####.."
        pixels ".######."
        pixels "##oooo##"
        pixels "##oyyo##"
        pixels "##oooo##"
        pixels "########"
        pixels "########"
        pixels ".##.##.#"
        pixels ".#..#..#"
.endmacro

; Something with wings.
.macro flapper
        pixels "#......#"
        pixels "##....##"
        pixels "##.##.##"
        pixels "########"
        pixels ".#o##o#."
        pixels ".######."
        pixels "..#yy#.."
        pixels "...yy..."
        pixels "........"
.endmacro
.macro flapper_flap
        pixels "........"
        pixels "...##..."
        pixels "..####.."
        pixels ".#o##o#."
        pixels "########"
        pixels "##.yy.##"
        pixels "##.yy.##"
        pixels "#......#"
        pixels "........"
.endmacro

; A grump with horns.
.macro grump
        pixels ".o....o."
        pixels ".##..##."
        pixels ".######."
        pixels "#oy##yo#"
        pixels "#oo##oo#"
        pixels "##yyyy##"
        pixels "#yy##yy#"
        pixels ".######."
        pixels ".##..##."
.endmacro
.macro grump_flap
        pixels ".o....o."
        pixels ".##..##."
        pixels ".######."
        pixels "#oy##yo#"
        pixels "#oo##oo#"
        pixels "#yy##yy#"
        pixels "##yyyy##"
        pixels ".######."
        pixels "..#..#.."
.endmacro

; The mole, with its pea shooter. `way` is `pixels` or `mirrored`.
.macro mole way
        way "....#..."
        way "....##.."
        way "....#..."
        way "...yyy.."
        way "..yyoyy."
        way "..yyyyyo"
        way "..yyyyy."
        way ".yyyyy.."
        way ".yyyyyoo"
        way "yyyyyy.."
        way "yyyyyy.."
        way "yyyyyy.."
        way "yyyyyy.."
        way ".yyyy..."
        way ".y..y..."
        way "oo..oo.."
.endmacro
.macro mole_step way
        way "....#..."
        way "....##.."
        way "....#..."
        way "...yyy.."
        way "..yyoyy."
        way "..yyyyyo"
        way "..yyyyy."
        way ".yyyyy.."
        way ".yyyyyoo"
        way "yyyyyy.."
        way "yyyyyy.."
        way "yyyyyy.."
        way "yyyyyy.."
        way ".yyyy..."
        way "..yy...."
        way "..ooo..."
.endmacro

; In its burrow, looking up.
.macro mole_ducking
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "..yyyy.."
        pixels ".yoyyoy."
        pixels ".yyyyyy."
        pixels ".yyooyy."
        pixels "oyyyyyyo"
        pixels "oyyyyyyo"
.endmacro

; Seeing stars.
.macro mole_dizzy
        pixels "..o...#."
        pixels "#......."
        pixels "......o."
        pixels "..yyyy.."
        pixels ".yyyyyy."
        pixels ".oyyyyo."
        pixels ".yyooyy."
        pixels "..yyyy.."
        pixels "..yyyy.."
        pixels ".yyyyyy."
        pixels "oyyyyyyo"
        pixels "oyyyyyyo"
        pixels ".yyyyyy."
        pixels ".yyyyyy."
        pixels "..y..y.."
        pixels ".oo..oo."
.endmacro
.macro mole_dizzy_spin
        pixels "#...o..."
        pixels "......#."
        pixels ".o......"
        pixels "..yyyy.."
        pixels ".yyyyyy."
        pixels ".oyyyyo."
        pixels ".yyooyy."
        pixels "..yyyy.."
        pixels "..yyyy.."
        pixels ".yyyyyy."
        pixels "oyyyyyyo"
        pixels "oyyyyyyo"
        pixels ".yyyyyy."
        pixels ".yyyyyy."
        pixels "..y..y.."
        pixels ".oo..oo."
.endmacro

; A raider that was shot.
.macro raider_popped
        pixels "#..o...#"
        pixels ".#.o..#."
        pixels "..o..o.."
        pixels "........"
        pixels "oo....oo"
        pixels "........"
        pixels "..o..o.."
        pixels ".#..o.#."
        pixels "#...o..#"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
.endmacro

; A raider flying off home.
.macro raider_leaving
        pixels "...oo..."
        pixels "..o..o.."
        pixels "...oo..."
        pixels "........"
        pixels "...##..."
        pixels "..#..#.."
        pixels "...##..."
        pixels "........"
        pixels "...##..."
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
        pixels "........"
.endmacro

; The pictures, in the order that variables.inc numbers them.
pictures:
        saucer
        nothing_below
        saucer_flap
        nothing_below
        saucer
        turnip_below
        saucer_flap
        turnip_below
        jelly
        nothing_below
        jelly_flap
        nothing_below
        jelly
        turnip_below
        jelly_flap
        turnip_below
        flapper
        nothing_below
        flapper_flap
        nothing_below
        flapper
        turnip_below
        flapper_flap
        turnip_below
        grump
        nothing_below
        grump_flap
        nothing_below
        grump
        turnip_below
        grump_flap
        turnip_below
.assert * = pictures + MOLE_IMAGE*32, error, "the mole's pictures have moved"
        mole pixels
        mole_step pixels
        mole mirrored
        mole_step mirrored
        mole_ducking
        mole_dizzy
        mole_dizzy_spin
        raider_popped
        raider_leaving
.assert * = pictures + IMAGE_COUNT*32, error, "IMAGE_COUNT is wrong"
.segment "CODE"
