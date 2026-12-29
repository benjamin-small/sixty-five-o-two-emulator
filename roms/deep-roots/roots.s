; The old roots. Beetles run about in the tunnels between them.
;
; This whole file is one bank of the cartridge, and nothing in it exists for the
; processor until the bank is switched in. See `cartridge.s`.

.segment "BANK1"
.scope roots

        begin_region maps, shapes, creature_shapes, palettes, title, tune, move

title:  .byte "THE OLD ROOTS", 0

palettes:
        .byte $07, $17, $27, $30        ; Roots, and text
        .byte $07, $18, $08, $28        ; Soil and toadstools
        .byte $07, $30, $10, $16        ; Stones and seeds
        .byte $07, $30, $10, $28        ; The number of seeds
        .byte $07, $2C, $3C, $0F        ; Beetles

; A beetle runs until something stops it, then picks any way at random. Now and
; then it changes its mind.
move:   lda creature_left,x
        bne @walk
        jsr random
        and #%00000111
        beq @turn
        jsr look_ahead
        bcc @set_off
@turn:  jsr random
        and #3
        sta creature_way,x
        jsr look_ahead
        bcs @wait               ; Something is there too. Try again next frame
@set_off:
        lda #16
        sta creature_left,x
@walk:  jmp walk_creature
@wait:  rts

; Its four screens. `region.inc` says what each letter is.
maps:
        ; Top left
        cells "################"
        cells "#%....%...#....."
        cells "##%##.#.#.###.##"
        cells "#..,#,..#.#c%.#."
        cells "#,###.###.#%###."
        cells "#.#...,.#.#.%.#."
        cells "%.#,#.###%%.#.#."
        cells "#...#.#...#,#,.."
        cells "#.#%#,#.#######."
        cells "#..c%.#.#,.%.,.."
        cells "###.#.#.#.#&%##."
        cells "#%#.#.#...#...#."
        cells "#.#.#.####%##,#."
        ; Top right
        cells "################"
        cells "....#...,.....##"
        cells "###.#.#######.##"
        cells "..#.#.#.,....,##"
        cells "#.#.#.##########"
        cells "%.#.,%#.c.,....#"
        cells "#..####.#####.##"
        cells "%.#...#c#*...%%#"
        cells "#.#.#.#.#.###.##"
        cells "#.#.#...#%.,#.##"
        cells "#.#.#######,%.##"
        cells "#.#...#.....#.##"
        cells "#.###.#.#####.##"
        ; Bottom left
        cells "#...#,%.....#.#."
        cells "#%#&#.#####.#.#."
        cells "#.#.#...#..,#.#."
        cells "#.#.###.#.#%#.#."
        cells "#...#c.%#,.,#.#."
        cells "#.#,#.#&&##...#."
        cells "%..,#...#,.,,.#."
        cells "#.#####.##%#####"
        cells "#.#.....%......%"
        cells "#.#c##&&#.###.%#"
        cells "#.#...%.....#..."
        cells "####.%&%#%&#.%#."
        cells "############%###"
        ; Bottom right
        cells "#.#%,.#..%..#.%#"
        cells "#.#.#######.#.##"
        cells "#.&.,.#.#...#S##"
        cells "#.##%c#.#.######"
        cells "%,..,...#...,.##"
        cells "###.####%##.#.##"
        cells "..#.#.....#.#.##"
        cells "#.###.##%.#.#.%#"
        cells "#.......c.#.#.##"
        cells "#%#####.#####.##"
        cells "....,.........##"
        cells "#########.%#####"
        cells "#########%######"

; Its shapes, in the order that `region.inc` numbers them.
shapes:
; Bare earth
        pixels "................"
        pixels "..o............."
        pixels "................"
        pixels "................"
        pixels ".........o......"
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "...o............"
        pixels "................"
        pixels "................"
        pixels "............o..."
        pixels "................"
        pixels "................"
        pixels ".....o.........."
        pixels "................"
; A toadstool
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "................"
        pixels ".......##......."
        pixels ".....######....."
        pixels "....##y###y#...."
        pixels "....#######y...."
        pixels "...y##y######..."
        pixels "......oooo......"
        pixels ".......oo......."
        pixels ".......oo......."
        pixels "......oooo......"
        pixels "................"
        pixels "................"
        pixels "................"
; Roots
        pixels "ooyooo.ooyo.ooyo"
        pixels "oooyo.oooyooooyo"
        pixels ".oooyoooooyoooy."
        pixels "..ooyoooooyoooy."
        pixels ".oooyo.oooyooyoo"
        pixels "oooyoo..ooyoyooo"
        pixels "ooyooo..oooyoooo"
        pixels "oyooooooooyoooo."
        pixels "oyoooooooyoooo.."
        pixels "ooyo..oooyoooo.."
        pixels "oooyo..oyoooooo."
        pixels ".ooyoo.oyooooooo"
        pixels ".ooyoooooyo.oooo"
        pixels "oooyoooooyo..ooo"
        pixels "ooyoooooyoo..ooy"
        pixels "oyooo..oyooo.ooy"
; Packed soil
        pixels "oooooooooooooooo"
        pixels "ooyoooooooyooooo"
        pixels "oooooooooooooooo"
        pixels "oooooo#ooooooooo"
        pixels "ooooooooooooooyo"
        pixels "oyoooooooooooooo"
        pixels "ooooooooyoooo#oo"
        pixels "oooooooooooooooo"
        pixels "oooo#ooooooooooo"
        pixels "oooooooooooyoooo"
        pixels "ooooooyooooooooo"
        pixels "oyoooooooooooooo"
        pixels "ooooooooo#ooooyo"
        pixels "oooooooooooooooo"
        pixels "oooyooooooooyooo"
        pixels "oooooooooooooooo"
; An old bone
        pixels "................"
        pixels "................"
        pixels "..oo........oo.."
        pixels ".oooo......oooo."
        pixels ".ooooo....ooooo."
        pixels "..ooooooooooooy."
        pixels "...oooooooooyy.."
        pixels "....oooooooyy..."
        pixels "...oooooooooy..."
        pixels "..ooooyyyyoooo.."
        pixels ".ooooy....yoooo."
        pixels ".oooo......oooo."
        pixels "..oo........oo.."
        pixels "................"
        pixels "................"
        pixels "................"

; A beetle, twice, so that it can move.
creature_shapes:
; One step
        pixels "................"
        pixels "................"
        pixels "............#..."
        pixels "...#####...#...."
        pixels "..#oooooo##....."
        pixels ".#oyyoooooo##..."
        pixels ".#yyooo#oooooo.."
        pixels ".#ooooo#oooo#o.."
        pixels ".######ooooooo.."
        pixels ".#ooooo#oooo#o.."
        pixels ".#yyooo#oooooo.."
        pixels ".#ooooooooo##..."
        pixels "..#oooooo##....."
        pixels "...#####...#...."
        pixels "............#..."
        pixels "................"
; The next
        pixels "................"
        pixels "................"
        pixels "...........#...."
        pixels "....####..#....."
        pixels "..#oooooo##....."
        pixels ".#oyyoooooo##..."
        pixels ".#yyooo#oooooo.."
        pixels ".#ooooo#oooo#o.."
        pixels ".######ooooooo.."
        pixels ".#ooooo#oooo#o.."
        pixels ".#yyooo#oooooo.."
        pixels ".#ooooooooo##..."
        pixels "..#oooooo##....."
        pixels "....####..#....."
        pixels "...........#...."
        pixels "................"

; Its tune, in D minor. The bass never stands still, like the beetles, and the melody
; feels its way along above it.
STEP .set 12

tune:   .addr tune_melody, tune_far_off, tune_bass, silence

tune_melody:
        tone QUARTER | STEADY | 5, 10
        bar REST,2, D4,1, F4,1, A4,3, G4,1
        bar F4,2, E4,1, F4,1, D4,3, REST,1
        bar REST,2, D4,1, F4,1, Bb4,3, A4,1
        bar G4,2, E4,1, G4,1, C4,3, REST,1
        bar REST,2, A4,1, C5,1, D5,3, C5,1
        bar Bb4,2, A4,1, G4,1, D4,3, REST,1
        bar E4,3, C4,1, E4,2, G4,2
        bar F4,1, G4,1, E4,2, D4,3, REST,1
        go_to tune_melody

tune_far_off:                           ; One long note to a bar, hardly there
        tone EIGHTH | STEADY | 2, 0
        bar A3,7, REST,1
        bar F3,7, REST,1
        bar F3,7, REST,1
        bar E3,7, REST,1
        bar A3,7, REST,1
        bar G3,7, REST,1
        bar A3,7, REST,1
        bar F3,7, REST,1
        go_to tune_far_off

tune_bass:
        tone 34, 0
        bar D3,1, F3,1, A3,1, F3,1, D3,1, F3,1, E3,1, C3,1
        bar D3,1, F3,1, A3,1, F3,1, D3,1, C3,1, A2,1, C3,1
        bar Bb2,1, D3,1, F3,1, D3,1, Bb2,1, D3,1, F3,1, D3,1
        bar C3,1, E3,1, G3,1, E3,1, C3,1, E3,1, G3,1, E3,1
        bar D3,1, F3,1, A3,1, F3,1, D3,1, F3,1, A3,1, F3,1
        bar G2,1, Bb2,1, D3,1, Bb2,1, G2,1, Bb2,1, D3,1, F3,1
        bar A2,1, C3,1, E3,1, C3,1, A2,1, C3,1, E3,1, G3,1
        bar D3,1, A2,1, D3,1, E3,1, D3,2, REST,2
        go_to tune_bass

.endscope
