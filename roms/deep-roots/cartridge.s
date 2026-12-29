; The chip in the cartridge that switches banks.
;
; The processor has 32 KB of addresses for a program, and this one is 128 KB. So
; there is another chip on the board, Nintendo's MMC1, between the processor and
; the ROM. The 16 KB from $C000 always show the last bank, where all of this code
; is. The 16 KB from $8000 show whichever bank the chip has been told to.
;
; To tell it, a program writes to the ROM. That can't change the ROM, but the chip
; sees the write. It has only one wire for data, so a number takes five writes, one
; bit each, lowest first. The address of the fifth says what the number is for.

BOARD_SETUP = $8000             ; How banks and screens are laid out
BOARD_BANK  = $E000             ; The bank to show at $8000

set_up_board:
        lda #%10000000          ; The top bit makes it forget any half a number
        sta BOARD_SETUP
        lda #%01111             ; Keep the last bank at $C000, and switch $8000
        .repeat 4
            sta BOARD_SETUP
            lsr a
        .endrepeat
        sta BOARD_SETUP
        lda #0
        ; Carry on into choose_bank.

; Show bank A at $8000. From the fifth write on, everything there is different.
; This only works because the code doing it isn't there itself.
choose_bank:
        sta bank
        .repeat 4
            sta BOARD_BANK
            lsr a
        .endrepeat
        sta BOARD_BANK
        rts
