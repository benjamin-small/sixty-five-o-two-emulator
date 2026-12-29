; The NES's own addresses, and how to draw its pictures as text.

; The video chip
PICTURE_CONTROL = $2000         ; Which tables to use, and whether to interrupt
PICTURE_SHOW    = $2001         ; What to show: background, sprites or nothing
PICTURE_STATUS  = $2002         ; Bit 7 is set between pictures
SPRITE_ADDRESS  = $2003
PICTURE_SCROLL  = $2005         ; Written twice: across, then down
PICTURE_ADDRESS = $2006         ; Written twice: the high byte, then the low
PICTURE_DATA    = $2007         ; The video chip's memory, a byte at a time

; The sound chip. These are the first voice's registers, and the others' come after
; them, four for each.
VOICE_TONE      = $4000         ; How it sounds and how loud, or how long
VOICE_SLIDE     = $4001         ; Whether the chip bends the pitch
VOICE_PITCH     = $4002         ; The low byte of the pitch
VOICE_START     = $4003         ; Its high bits. A write here starts a note
VOICES_ON       = $4015         ; A bit for each voice

; The rest
SPRITE_COPY     = $4014         ; Copies a page of memory to the sprites
CONTROLLER      = $4016
FRAME_COUNTER   = $4017

; Buttons, as `read_buttons` leaves them
BUTTON_A      = %10000000
BUTTON_B      = %01000000
BUTTON_SELECT = %00100000
BUTTON_START  = %00010000
BUTTON_UP     = %00001000
BUTTON_DOWN   = %00000100
BUTTON_LEFT   = %00000010
BUTTON_RIGHT  = %00000001

; Pictures made of text. Each pixel is one of four colors: `.` shows what is
; behind, and `o`, `y` and `#` are the three colors of whichever palette is used.
;
; The video chip wants a tile's eight rows twice: first the low bit of every
; pixel, then the high bit. So these remember rows until there are eight, and
; then write out all the tiles in them from left to right.
; A `.scope` has counters of its own, so begin one with `start_pictures`.
.macro start_pictures
        picture_row .set 0
        low_bits .set 0
        high_bits .set 0
.endmacro
start_pictures

; One row of a picture. It can be any number of tiles wide.
.macro pixels art
        .assert .strlen(art) .mod 8 = 0, error, "a row is not whole tiles"
        .repeat .strlen(art), at
            low_bits .set (low_bits << 1 | (.strat(art, at) = 'o') | (.strat(art, at) = '#')) & $FF
            high_bits .set (high_bits << 1 | (.strat(art, at) = 'y') | (.strat(art, at) = '#')) & $FF
            .if at .mod 8 = 7
                .ident(.sprintf("low_%d_%d", at / 8, picture_row)) .set low_bits
                .ident(.sprintf("high_%d_%d", at / 8, picture_row)) .set high_bits
            .endif
        .endrepeat
        picture_row .set picture_row + 1
        .if picture_row = 8
            picture_row .set 0
            .repeat .strlen(art) / 8, tile
                .repeat 8, row
                    .byte .ident(.sprintf("low_%d_%d", tile, row))
                .endrepeat
                .repeat 8, row
                    .byte .ident(.sprintf("high_%d_%d", tile, row))
                .endrepeat
            .endrepeat
        .endif
.endmacro
