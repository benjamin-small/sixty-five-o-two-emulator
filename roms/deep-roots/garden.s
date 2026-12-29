; The garden. Snails cross it from hedge to hedge.
;
; This whole file is one bank of the cartridge, and nothing in it exists for the
; processor until the bank is switched in. See `cartridge.s`.

.segment "BANK0"
.scope garden

        begin_region maps, shapes, creature_shapes, palettes, title, move

title:  .byte "THE GARDEN", 0

palettes:
        .byte $0A, $1A, $2A, $30        ; Grass and hedges, and text
        .byte $0A, $17, $07, $27        ; Soil and flowers
        .byte $0A, $30, $10, $00        ; Stones and seeds
        .byte $0A, $30, $10, $28        ; The number of seeds
        .byte $0A, $27, $37, $07        ; Snails

; A snail goes to the end of its lawn and turns round. It takes four frames to go
; one pixel.
move:   lda frame
        and #3
        bne @wait
        lda creature_left,x
        bne @walk               ; Not at the middle of a cell yet
        jsr look_ahead
        bcc @set_off
        lda creature_way,x
        eor #1                  ; Right to left, or left to right
        sta creature_way,x
@wait:  rts
@set_off:
        lda #16
        sta creature_left,x
@walk:  jmp walk_creature

; Its four screens. `region.inc` says what each letter is.
maps:
        ; Top left
        cells "################"
        cells "#.,.......,....."
        cells "#.......&&&&&..."
        cells "#.....##........"
        cells "#,...#####,....."
        cells "#...c.....###..."
        cells "#.........&&...."
        cells "#.........&##..."
        cells "#,.........##..."
        cells "#..........##.,."
        cells "#...,..........."
        cells "#..............."
        cells "#..............."
        ; Top right
        cells "################"
        cells "..,..,.........."
        cells "..&&&&..&&...*.."
        cells "...##...&&##...."
        cells "...##..,&&##...."
        cells ".,.##.....##...."
        cells "........c......%"
        cells "....######......"
        cells "....##.........."
        cells "....##......c..."
        cells ".......,...,..,."
        cells "................"
        cells "................"
        ; Bottom left
        cells "#..............."
        cells "#...,..........."
        cells "#...########...."
        cells "#.......&&&&&..."
        cells "#,...c.........."
        cells "#.....##....c..."
        cells "#....,##........"
        cells "#.....##,...,..."
        cells "#.....####......"
        cells "#......###......"
        cells "#..............."
        cells "#,..,.....,....."
        cells "#....%.........."
        ; Bottom right
        cells "................"
        cells "................"
        cells ".,....%%###....."
        cells "......%%###....."
        cells "....,,%%.,......"
        cells ".....####..#...."
        cells "...........#...%"
        cells "..,.##&&&.c#...."
        cells "....##.....#c..."
        cells "....##.........."
        cells "........,....S,."
        cells "...,............"
        cells "................"

; Its shapes, in the order that `region.inc` numbers them.
shapes:
; Grass
        pixels "................"
        pixels "................"
        pixels "...o............"
        pixels "..o............."
        pixels "................"
        pixels "..........o....."
        pixels "...........o...."
        pixels "................"
        pixels "................"
        pixels ".....o.........."
        pixels "....o..........."
        pixels "................"
        pixels "................"
        pixels ".............o.."
        pixels "............o..."
        pixels "................"
; A flower
        pixels "................"
        pixels ".....##........."
        pixels "...##yy##......."
        pixels "...##yy##......."
        pixels ".....##........."
        pixels "......o........."
        pixels "......o........."
        pixels "................"
        pixels "................"
        pixels "..........##...."
        pixels "........##yy##.."
        pixels "........##yy##.."
        pixels "..........##...."
        pixels "...........o...."
        pixels "...........o...."
        pixels "................"
; A hedge
        pixels ".ooo.oooo..oooo."
        pixels "oyooyoooooyooooo"
        pixels "ooooooyoooooooyo"
        pixels "oooyoooooooyoooo"
        pixels "ooooooooyooooooo"
        pixels "oyoooyooooooyooo"
        pixels "oooooooooyooooo."
        pixels ".oooooooooooooyo"
        pixels "oooyooooyoooooyo"
        pixels "ooooooooooooooo."
        pixels "oyoooooooyooooyo"
        pixels "ooooyooooooyoooo"
        pixels "oooooooyooooooo."
        pixels "ooyooooooooyoooo"
        pixels ".oooo.oooo.oooo."
        pixels "..oo...oo...oo.."
; Soft soil
        pixels "oooooooooooooooo"
        pixels "oyooooooooooyooo"
        pixels "ooooyooooooooooo"
        pixels "oooooooooyoooooo"
        pixels "oo#ooooooooooooo"
        pixels "oooooooyooooo#oo"
        pixels "oooyoooooooooooo"
        pixels "ooooooooooyooooo"
        pixels "ooooo#oooooooooo"
        pixels "oyooooooooooooyo"
        pixels "oooooooooooooooo"
        pixels "oooooyooooo#oooo"
        pixels "oooooooooooooooo"
        pixels "oo#ooooooyoooooo"
        pixels "ooooooooooooooyo"
        pixels "oooooooooooooooo"
; A stone
        pixels "................"
        pixels "......oooo......"
        pixels "....ooooooyy...."
        pixels "...oooooooyyy..."
        pixels "..ooooooooyyyy.."
        pixels "..oooooooyyyyy.."
        pixels ".oooooooyyyyyy#."
        pixels ".ooooooyyyyyyy#."
        pixels ".ooooyyyyyyyyy#."
        pixels ".oyyyyyyyyyyy##."
        pixels "..yyyyyyyyyyy##."
        pixels "..yyyyyyyyyy##.."
        pixels "...##yyyyy###..."
        pixels "....########...."
        pixels "................"
        pixels "................"

; A snail, twice, so that it can move.
creature_shapes:
; One step
        pixels "................"
        pixels "................"
        pixels "................"
        pixels ".....####......."
        pixels "...##yyyy##....."
        pixels "..#yy####yy#..o."
        pixels "..#y#yyyy#y#.oo."
        pixels "..#y#y##y#y#.oo."
        pixels "..#y#yy#y#y#ooo."
        pixels "..#yy#yyy#yoooo."
        pixels "..o#yy###yooooo."
        pixels ".oo##yyyyoooooo."
        pixels "ooooooooooooooo."
        pixels "oooooooooooooo.."
        pixels "................"
        pixels "................"
; The next
        pixels "................"
        pixels "................"
        pixels "................"
        pixels "................"
        pixels ".....####......."
        pixels "...##yyyy##....."
        pixels "..#yy####yy#..o."
        pixels "..#y#yyyy#y#.oo."
        pixels "..#y#y##y#y#.oo."
        pixels "..#y#yy#y#y#ooo."
        pixels "..#yy#yyy#yooooo"
        pixels "...#yy###yoooooo"
        pixels "..o##yyyyoooooo."
        pixels ".ooooooooooooooo"
        pixels ".ooooooooooooooo"
        pixels "................"

.endscope
