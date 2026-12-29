; The crystal caves. Bats fly over everything.
;
; This whole file is one bank of the cartridge, and nothing in it exists for the
; processor until the bank is switched in. See `cartridge.s`.

.segment "BANK3"
.scope caves

        begin_region maps, shapes, creature_shapes, palettes, title, move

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

.endscope
