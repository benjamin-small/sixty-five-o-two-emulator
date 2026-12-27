; Runs a bundled game, unchanged, and stops it after a number of turns so that
; VICE takes its picture then. make-references.sh copies the game to "game.prg"
; and supplies TURNS, how many turns; TURN, where the main loop is; and SHOW,
; the routine it calls once it has waited for the frame.

debug_cartridge = $D7FF                 ; Writing here ends VICE

.segment "CODE"
        .word $0801
        .org $0801
        .word @end_of_basic, 10
        .byte $9E, " 12032", 0         ; $2F00
@end_of_basic:
        .word 0
        .res $0810 - *, 0
        .incbin "game.prg", 2 + $0810 - $0801 ; The game, but for its BASIC line

        .res $2F00 - *, 0               ; Memory the game doesn't use
        lda #<count                     ; Have the main loop call us instead of
        sta TURN + 4                    ; SHOW
        lda #>count
        sta TURN + 5
        jmp $0810

count:  dec turns_low
        bne :+
        dec turns_high
        bne :+
        lda #0
        sta debug_cartridge
        jmp *
:       jmp SHOW

turns_low:      .byte <TURNS
turns_high:     .byte >TURNS + 1
