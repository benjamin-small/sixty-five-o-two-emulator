; Keeping a game in the cartridge's own memory, which has a battery.
;
; There is nothing special about saving. The memory is at $6000, like any other,
; and it doesn't forget. Tunnels are even kept there all along: `set_dug` writes
; straight to it.

mark:   .byte "SEEDS"

; Sets the zero flag if there is a saved game. A new cartridge has noise in it, so
; look for something that wouldn't be there by chance.
is_saved:
        ldx #4
:       lda saved_mark,x
        cmp mark,x
        bne @done
        dex
        bpl :-
        lda #0
@done:  rts

save_game:
        lda mode
        cmp #PLAYING
        bne @done               ; The demo has no business here
        ldx #4
:       lda mark,x
        sta saved_mark,x
        dex
        bpl :-
        lda found
        sta saved_found
        lda screen
        sta saved_screen
        lda cell_x
        sta saved_x
        lda cell_y
        sta saved_y
@done:  rts

; Go on with the saved game.
load_game:
        lda #PLAYING
        sta mode
        lda #>saved_dug
        sta dug_pages
        lda saved_found
        sta found
        lda saved_screen
        and #%00001111
        sta screen
        lda saved_x
        sta cell_x
        lda saved_y
        sta cell_y
        lda #DOWN
        sta facing
        jmp enter_screen

new_game:
        lda #PLAYING
        ldx #>saved_dug
        ; Carry on into start_game.

; Start from the beginning: A is the mode, and X where to keep the tunnels.
start_game:
        sta mode
        stx dug_pages
        stx from+1
        lda #0
        sta from
        sta found
        sta screen
        sta bumped
        tay
        ldx #2                  ; Two pages of tunnels to fill in
:       sta (from),y
        iny
        bne :-
        inc from+1
        dex
        bne :-
        lda #7
        sta cell_x
        lda #6
        sta cell_y
        lda #DOWN
        sta facing
        jmp enter_screen
