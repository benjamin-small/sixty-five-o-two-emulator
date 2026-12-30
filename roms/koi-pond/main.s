; Koi Pond: twelve koi, eight sprites, and a duckling.
;
; A demonstration of the Commodore 64's video chip, in 6502 assembly. This file
; has the start-up code and the main loop, which runs 50 times a second.
; README.md is a guide to the rest.
;
; Names in CAPITALS are constants: fixed numbers and hardware addresses. Names
; in lower case are places in the program's own memory: routines and variables.

.setcpu "6502"

.include "hardware.inc"
.include "pictures.inc"
.include "variables.inc"
.include "sid.inc"

.segment "HEADER"
        .word $0801             ; Where the C64 should load the file

.segment "CODE"
; A one-line BASIC program, "10 SYS 2064". RUN makes BASIC jump to 2064, which
; is `start`.
        .word @end_of_basic
        .word 10
        .byte $9E, " 2064", 0   ; $9E is how BASIC stores the word SYS
@end_of_basic:
        .word 0
        .res 2, 0
.assert * = 2064, error, "SYS has to jump to start"

start:
        sei                     ; No interrupts until we are ready for one
        cld
        ldx #$FF
        txs
        jsr take_over
        jsr clear_variables
        jsr make_shapes
        jsr find_edges
        jsr prepare_picture
        jsr paint_pond          ; You can watch it do this
        jsr place_koi
        jsr place_duckling
        jsr prepare_ripple      ; An interrupt may need this before the first turn
        jsr prepare_sprites
        jsr prepare_interrupt
        jsr start_tune
        cli

; One turn, once per frame. Everything happens from here, but for two jobs that
; have to be done partway down the picture. Those are in show.s.
turn:
        jsr wait_for_frame
        jsr show_pond           ; Quick, while the beam is off the picture
        jsr play_sound
        inc turns
        jsr move_filter
        jsr read_controls
        jsr startle_koi
        jsr steer_if_alone
        jsr move_duckling
        jsr move_koi
        jsr prepare_ripple
        jmp turn

.include "start.s"              ; From roms/shared
.include "art.s"
.include "memory.inc"
.include "shapes.s"
.include "paint.s"
.include "koi.s"
.include "duckling.s"
.include "show.s"
.include "sid.s"
.include "music.s"
