; The garden. Snails cross it from hedge to hedge.
;
; This whole file is one bank of the cartridge, and nothing in it exists for the
; processor until the bank is switched in. See `cartridge.s`.

.segment "BANK0"
.scope garden

        begin_region maps, shapes, creature_shapes, palettes, title, tune, move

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

; Its tune, in G. One voice skips along, another answers off the beat, and the triangle
; walks underneath. All of our tunes are eight bars of our own, and then start again.
; Every track has to be as long as the others, or they would drift apart.
STEP .set 14                    ; Eight of these to a bar, so each takes two seconds

tune:   .addr tune_melody, tune_answer, tune_bass, silence

tune_melody:
        tone HALF | STEADY | 5, 9       ; Fades one step every nine pictures
        bar G4,3, B4,1, Fs4,2, A4,2
        bar E4,3, G4,1, C5,3, REST,1
        bar B4,3, D5,1, A4,2, C5,2
        bar Fs4,5, REST,3
        bar G4,3, B4,1, E5,2, D5,2
        bar C5,1, E5,1, C5,1, A4,1, G4,2, E4,2
        bar Fs4,2, A4,1, C5,1, B4,2, A4,2
        bar G4,5, REST,3
        go_to tune_melody

tune_answer:
        tone QUARTER | STEADY | 3, 6
        bar REST,1, D4,1, REST,1, B3,1, REST,1, D4,1, REST,1, B3,1
        bar REST,1, E4,1, REST,1, C4,1, REST,1, E4,1, REST,1, C4,1
        bar REST,1, D4,1, REST,1, B3,1, REST,1, D4,1, REST,1, B3,1
        bar REST,1, D4,1, REST,1, A3,1, REST,1, D4,1, Fs4,1, D4,1
        bar REST,1, E4,1, REST,1, B3,1, REST,1, E4,1, REST,1, B3,1
        bar REST,1, E4,1, REST,1, C4,1, REST,1, E4,1, REST,1, C4,1
        bar REST,1, D4,1, REST,1, A3,1, REST,1, D4,1, REST,1, A3,1
        bar REST,1, D4,1, REST,1, B3,1, G3,2, REST,2
        go_to tune_answer

tune_bass:
        tone 60, 0                      ; Each note for 60 quarters of a picture
        bar G2,2, B2,2, D3,2, B2,2
        bar C3,2, E3,2, G2,2, E3,2
        bar G2,2, B2,2, D3,2, B2,2
        bar D3,2, A2,2, D3,2, C3,2
        bar E3,2, B2,2, G2,2, B2,2
        bar C3,2, G2,2, C3,2, E3,2
        bar D3,2, A2,2, Fs2,2, A2,2
        bar G2,2, D3,2, G2,2, REST,2
        go_to tune_bass

.endscope
