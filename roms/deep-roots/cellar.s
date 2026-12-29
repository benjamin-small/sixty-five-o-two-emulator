; The cellar of the house. Its mice can see along a row of tiles.
;
; This whole file is one bank of the cartridge, and nothing in it exists for the
; processor until the bank is switched in. See `cartridge.s`.

.segment "BANK2"
.scope cellar

        begin_region maps, shapes, creature_shapes, palettes, title, tune, move

title:  .byte "THE CELLAR", 0

palettes:
        .byte $0F, $00, $10, $30        ; Bricks, and text
        .byte $0F, $08, $18, $28        ; Broken bricks and straw
        .byte $0F, $30, $27, $07        ; Barrels and seeds
        .byte $0F, $30, $10, $28        ; The number of seeds
        .byte $0F, $10, $35, $00        ; Mice

; A mouse wanders, but if the mole is in the same row or column it comes to have a
; look. It is too short-sighted to notice what is in between.
move:   lda creature_left,x
        bne @walk
        lda creature_x,x
        eor mole_x
        and #$F0
        beq @same_column
        lda creature_y,x
        eor mole_y
        and #$F0
        bne @wander
        lda mole_x              ; In the same row, so right is 0 and left is 1
        cmp creature_x,x
        lda #RIGHT
        bcs @go
        lda #LEFT
        bne @go
@same_column:
        lda mole_y
        cmp creature_y,x
        lda #DOWN
        bcs @go
        lda #UP
        bne @go
@wander:
        jsr random
        and #3
@go:    sta creature_way,x
        jsr look_ahead
        bcs @wait
        lda #16
        sta creature_left,x
@walk:  jmp walk_creature
@wait:  rts

; Its four screens. `region.inc` says what each letter is.
maps:
        ; Top left
        cells "#####%##########"
        cells "#.......#......."
        cells "#.......#......&"
        cells "#.&.....#......."
        cells "#.......%......."
        cells "#..c....#......."
        cells "#######%#####%##"
        cells "#.......#,.,...."
        cells "#.......#......."
        cells "#.......%...c..&"
        cells "#.......#......,"
        cells "#.......#.%....."
        cells "#.......#......."
        ; Top right
        cells "################"
        cells "#.....&........#"
        cells "#.......#.&....#"
        cells "#.......#......#"
        cells ".,...,..#......#"
        cells "#....&..#..c..,#"
        cells "####.#####.#####"
        cells "#.......#......#"
        cells "#.......#.c....#"
        cells "#......%#......%"
        cells "..............%#"
        cells "#......&#......#"
        cells "#.......#......#"
        ; Bottom left
        cells "#%#########.####"
        cells "#.......#......."
        cells "#.......#......."
        cells "#..%,...#,.,...."
        cells "#.......%......,"
        cells "#..c....#,..&.,."
        cells "######%####%####"
        cells "#.......#......."
        cells "#..............."
        cells "#.......#c...&.."
        cells "#.*....%#......."
        cells "#.....&.#......."
        cells "################"
        ; Bottom right
        cells "###&#########%##"
        cells "#..............#"
        cells "#.......#......#"
        cells "#.....,.#.....&#"
        cells "#.....,.#.....,#"
        cells "%.......#..c...#"
        cells "##%#######%#####"
        cells "#..,..%.#......#"
        cells "#...........,..#"
        cells ".......c#....&.#"
        cells "#.......#....S.#"
        cells "#.......#......#"
        cells "################"

; Its shapes, in the order that `region.inc` numbers them.
shapes:
; The floor
        pixels "................"
        pixels "................"
        pixels "....o..........."
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "............o..."
        pixels "................"
        pixels "................"
        pixels "..o............."
        pixels "................"
        pixels "................"
        pixels ".........o......"
        pixels "................"
        pixels "................"
        pixels "................"
; Straw
        pixels "................"
        pixels "...y.......y...."
        pixels "....y.....#....."
        pixels "..#..y...y......"
        pixels "...##.y.#...yy.."
        pixels ".....#.y..yy...."
        pixels "......y#yy......"
        pixels "...yyyy.y#......"
        pixels "..#...y...##...."
        pixels ".....y..#...yy.."
        pixels "....y...y......."
        pixels "...#.....y......"
        pixels "..........#....."
        pixels "................"
        pixels "................"
        pixels "................"
; Bricks
        pixels "ooooooo.oooooooo"
        pixels "oyyyyyo.oyyyyyyo"
        pixels "oyooooo.oyoooooo"
        pixels "ooooooo.oooooooo"
        pixels "................"
        pixels "ooo.oooooooo.ooo"
        pixels "yyo.oyyyyyyo.oyy"
        pixels "ooo.oyoooooo.oyo"
        pixels "ooo.oooooooo.ooo"
        pixels "................"
        pixels "ooooooo.oooooooo"
        pixels "oyyyyyo.oyyyyyyo"
        pixels "oyooooo.oyoooooo"
        pixels "ooooooo.oooooooo"
        pixels "................"
        pixels "................"
; Loose earth
        pixels ".ooooo.oooooooo."
        pixels "ooyooooooooooyoo"
        pixels "ooooooooyooooooo"
        pixels "ooooooooooooo#oo"
        pixels ".oo#ooooooooooo."
        pixels "ooooooooooyoooo."
        pixels "oyooooooooooooyo"
        pixels "ooooooyooooooooo"
        pixels "oooooooooo#ooooo"
        pixels "ooo#ooooooooooo."
        pixels ".oooooooooooyooo"
        pixels "oooooyoooooooooo"
        pixels "oyoooooooyoooooo"
        pixels "oooooooooooooooo"
        pixels "ooooo#oooooo#oo."
        pixels ".oooo.ooooo.oo.."
; A barrel
        pixels ".....yyyyyy....."
        pixels "...yy######yy..."
        pixels "..y##########y.."
        pixels "..yy########yy.."
        pixels "..y#yyyyyyyy#y.."
        pixels ".oooooooooooooo."
        pixels ".y#yy#yyyy#yy#y."
        pixels ".y#yy#yyyy#yy#y."
        pixels ".y#yy#yyyy#yy#y."
        pixels ".y#yy#yyyy#yy#y."
        pixels ".oooooooooooooo."
        pixels "..y#y#yyyy#y#y.."
        pixels "..y#y#yyyy#y#y.."
        pixels "...y##yyyy##y..."
        pixels "....yyyyyyyy...."
        pixels "................"

; A mouse, twice, so that it can move.
creature_shapes:
; One step
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "................"
        pixels ".........oo....."
        pixels "......oo.oyo...."
        pixels "....oooooooo...."
        pixels "...oooooooo#oo.."
        pixels "..oooooooooooooy"
        pixels "..ooooooooooooo."
        pixels "..oooooooooooo.."
        pixels ".#.ooooooooo...."
        pixels "#...yy...yy....."
        pixels "#..............."
        pixels ".###............"
        pixels "................"
; The next
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "................"
        pixels ".........oo....."
        pixels "......oo.oyo...."
        pixels "....oooooooo...."
        pixels "...oooooooo#oo.."
        pixels "..oooooooooooooy"
        pixels "..ooooooooooooo."
        pixels "..oooooooooooo.."
        pixels ".#.ooooooooo...."
        pixels "#.yy.......yy..."
        pixels ".#.............."
        pixels "..##............"
        pixels "................"

; Its tune, in E minor, three beats to a bar. Short notes with holes between them, for
; someone on tiptoe. The noise has a part too: water drips. So when the mole digs here,
; it borrows a voice that the tune was using.
STEP .set 16                    ; Six of these to a bar

tune:   .addr tune_melody, tune_mice, tune_bass, tune_drips

tune_melody:
        tone EIGHTH | STEADY | 6, 3
        bar E4,1, REST,1, G4,1, REST,1, B4,1, REST,1
        bar A4,1, G4,1, Fs4,2, REST,2
        bar A4,1, REST,1, C5,1, REST,1, E5,1, REST,1
        bar D5,1, C5,1, B4,2, REST,2
        bar G4,1, REST,1, C5,1, REST,1, E5,1, REST,1
        bar D5,1, C5,1, A4,2, REST,2
        bar Fs4,2, B4,1, A4,1, Fs4,2
        bar G4,1, Fs4,1, E4,2, REST,2
        go_to tune_melody

tune_mice:                              ; They only answer when the melody stops
        tone EIGHTH | STEADY | 3, 3
        bar REST,6
        bar REST,4, D5,1, B4,1
        bar REST,6
        bar REST,4, Fs5,1, D5,1
        bar REST,6
        bar REST,4, E5,1, C5,1
        bar REST,6
        bar REST,4, B4,1, G4,1
        go_to tune_mice

tune_bass:
        tone 30, 0
        bar E2,2, REST,2, B2,2
        bar E2,2, REST,4
        bar A2,2, REST,2, E3,2
        bar B2,2, REST,4
        bar C3,2, REST,2, G2,2
        bar A2,2, REST,4
        bar B2,2, REST,2, Fs2,2
        bar E2,2, REST,4
        go_to tune_bass

tune_drips:
        tone STEADY | 3, 2
        bar REST,3, HISS+3,1, REST,2
        bar REST,5, HISS+4,1
        go_to tune_drips

.endscope
