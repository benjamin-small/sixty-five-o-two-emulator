; The crystal caves. Bats fly over everything.
;
; This whole file is one bank of the cartridge, and nothing in it exists for the
; processor until the bank is switched in. See `cartridge.s`.

.segment "BANK3"
.scope caves

        begin_region maps, shapes, creature_shapes, palettes, title, tune, move

title:  .byte "CRYSTAL CAVES", 0

palettes:
        .byte $0C, $01, $11, $30        ; Rock, and text
        .byte $0C, $03, $13, $24        ; Clay and glowing moss
        .byte $0C, $30, $21, $11        ; Crystals and seeds
        .byte $0C, $30, $10, $28        ; The number of seeds
        .byte $0C, $13, $25, $0F        ; Bats

; A bat flies in a straight line, slanting, and turns at the edges of the screen.
; Here `creature_way` holds bits: 1 for left and 2 for up.
move:   lda creature_way,x
        lsr a
        bcs @left
        inc creature_x,x
        lda creature_x,x
        cmp #15*16
        bcc @across
        bcs @turn
@left:  dec creature_x,x
        lda creature_x,x
        bne @across
@turn:  lda creature_way,x
        eor #1
        sta creature_way,x
@across:
        lda frame               ; It goes down or up only half as fast
        lsr a
        bcc @done
        lda creature_way,x
        and #2
        bne @up
        inc creature_y,x
        lda creature_y,x
        cmp #12*16
        bcc @done
        bcs @flip
@up:    dec creature_y,x
        lda creature_y,x
        bne @done
@flip:  lda creature_way,x
        eor #2
        sta creature_way,x
@done:  rts

; Its four screens. `region.inc` says what each letter is.
maps:
        ; Top left
        cells "############%###"
        cells "###.....%%%%.###"
        cells "##...%..%#######"
        cells "#........######."
        cells "#....%c..######."
        cells "##..&.c...######"
        cells "#######...######"
        cells "########..######"
        cells "#######,..######"
        cells "%.####.,...#####"
        cells "#####.......###."
        cells "#####.......%#,."
        cells "####......%....."
        ; Top right
        cells "#########%######"
        cells "#########.######"
        cells "#######..#######"
        cells "...###...#######"
        cells ".....c.,########"
        cells ".%,....#########"
        cells ".....#%#########"
        cells "....##%%%%.#####"
        cells "...,####...c####"
        cells "....####....####"
        cells ".%..###....S####"
        cells "...#####...#####"
        cells "..##############"
        ; Bottom left
        cells "###....,,..%...."
        cells "##...........,.."
        cells "#.....,...&....."
        cells "#&....&.&..,...%"
        cells "##.............."
        cells "##.&......&.c%.."
        cells "##%............."
        cells "##.........#...."
        cells "##........,##..,"
        cells "###.&.c..&..#..."
        cells "#####&.....###,."
        cells "######..########"
        cells "################"
        ; Bottom right
        cells "..##############"
        cells ".###############"
        cells ".###############"
        cells ".,##...##..%####"
        cells "...%.....&%&,###"
        cells ".%...........###"
        cells ",...........,###"
        cells "%..,%.......c###"
        cells "%&.##&..&...,###"
        cells "..###...##c*####"
        cells ".###############"
        cells "################"
        cells "################"

; Its shapes, in the order that `region.inc` numbers them.
shapes:
; The floor
        pixels "................"
        pixels "................"
        pixels ".....oo........."
        pixels "................"
        pixels "................"
        pixels "............o..."
        pixels "................"
        pixels "................"
        pixels "..o............."
        pixels "................"
        pixels "................"
        pixels "..........oo...."
        pixels "................"
        pixels "................"
        pixels "....o..........."
        pixels "................"
; Glowing moss
        pixels "................"
        pixels "................"
        pixels "......y........."
        pixels "..y..y#y...y...."
        pixels ".y#y..y...y#y..."
        pixels "..y........y...."
        pixels ".......y........"
        pixels "...y..y#y......."
        pixels "..y#y..y....y..."
        pixels "...y.......y#y.."
        pixels "........y...y..."
        pixels ".....y.y#y......"
        pixels "....y#y.y......."
        pixels ".....y.........."
        pixels "................"
        pixels "................"
; Rock
        pixels "ooooooooooooooo."
        pixels "oyyyyoooooyyooo."
        pixels "oyyyoooooyyoooo."
        pixels "oyyooooooooooooo"
        pixels "oyoooo.ooooooooo"
        pixels "ooooo...oooooooo"
        pixels "oooo..oo.ooooooo"
        pixels ".....oyyo......."
        pixels "ooo.oyyyoo..ooo."
        pixels "yyoooyyooooooyyo"
        pixels "yoooooooooooyyoo"
        pixels "oooooooooooyyooo"
        pixels "oooooooooooyoooo"
        pixels "ooo.oooooooooooo"
        pixels "oo...ooooooooooo"
        pixels "....oo.........."
; Clay
        pixels "oooooooooooooooo"
        pixels "ooooyooooooooooo"
        pixels "oooooooooooyoooo"
        pixels "oyoooooooooooooo"
        pixels "ooooooo#oooooooo"
        pixels "oooooooooooooyoo"
        pixels "ooo#oooooooooooo"
        pixels "ooooooooyooooooo"
        pixels "oooooooooooo#ooo"
        pixels "oyoooooooooooooo"
        pixels "ooooo#ooooooooyo"
        pixels "oooooooooooooooo"
        pixels "ooooooooooyooooo"
        pixels "ooyooooooooooooo"
        pixels "oooooooo#oooooyo"
        pixels "oooooooooooooooo"
; A crystal
        pixels "................"
        pixels ".......o........"
        pixels "......ooy......."
        pixels "......ooy......."
        pixels "..o...ooy...o..."
        pixels ".ooy..ooy#.ooy.."
        pixels ".ooy..ooy#.ooy.."
        pixels ".ooy#.ooy#.ooy#."
        pixels "..ooy.ooy#ooy#.."
        pixels "..ooy#ooy#ooy#.."
        pixels "...ooyooyooy#..."
        pixels "...ooyooyooy#..."
        pixels "....oyoyyoy#...."
        pixels ".....#yyyy#....."
        pixels "......####......"
        pixels "................"

; A bat, twice, so that it can move.
creature_shapes:
; One step
        pixels "................"
        pixels "................"
        pixels ".o............o."
        pixels ".oo..........oo."
        pixels ".ooo..o..o..ooo."
        pixels ".oooo.oooo.oooo."
        pixels ".oooooy##yooooo."
        pixels ".oooooooooooooo."
        pixels ".ooooooyyoooooo."
        pixels "..oo.oooooo.oo.."
        pixels "..o...oooo...o.."
        pixels ".......oo......."
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "................"
; The next
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "......o..o......"
        pixels "......oooo......"
        pixels "....ooy##yoo...."
        pixels "..oooooooooooo.."
        pixels ".oooooooyoooooo."
        pixels ".ooo.oooooo.ooo."
        pixels ".oo...oooo...oo."
        pixels ".oo....oo....oo."
        pixels ".o............o."
        pixels "................"
        pixels "................"
        pixels "................"

; Its tune, in D, high and slow, and it echoes. The echo is the same notes: the second
; voice waits for three steps, then follows the first one through the same list, more
; quietly. It costs five bytes.
STEP .set 13

tune:   .addr tune_melody, tune_echo, tune_bass, silence

tune_melody:
        tone HALF | STEADY | 5, 7
        go_to tune_notes
tune_echo:
        tone HALF | STEADY | 2, 14
        bar REST,3
tune_notes:                             ; It never goes back to a `tone`, so each voice
        bar D5,1, Fs5,1, A5,2, E5,1, Fs5,1, D5,2        ; keeps its own
        bar B4,1, D5,1, Fs5,2, Cs5,1, D5,1, B4,2
        bar G4,1, B4,1, D5,2, A5,2, G5,2
        bar E5,1, Cs5,1, A4,4, REST,2
        bar Fs5,1, A5,1, D6,2, Cs6,1, A5,1, Fs5,2
        bar Cs5,1, Fs5,1, A5,2, G5,1, Fs5,1, Cs5,2
        bar B4,1, D5,1, G5,2, Fs5,1, D5,1, B4,2
        bar Cs5,2, E5,2, A4,3, REST,1
        go_to tune_notes

tune_bass:
        tone HOLD, 0                    ; Until something else happens
        bar D3,6, REST,2
        bar B2,6, REST,2
        bar G2,6, REST,2
        bar A2,6, REST,2
        bar D3,6, REST,2
        bar Fs2,6, REST,2
        bar G2,6, REST,2
        bar A2,4, E2,2, REST,2
        go_to tune_bass

.endscope
