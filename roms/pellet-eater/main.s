; Pellet Eater: a hamster, its pellets, and three hungry owls.
;
; A game for the Commodore 64, in 6502 assembly. This file has the start-up
; code and the main loop, which runs 50 times a second. README.md is a guide to
; the rest.
;
; Names in CAPITALS are constants: fixed numbers and hardware addresses. Names
; in lower case are places in the game's own memory: routines and variables.

.setcpu "6502"

.include "hardware.inc"
.include "memory.inc"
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
        sei                     ; We never use interrupts
        cld
        ldx #$FF
        txs
        jsr take_over
        jsr clear_variables
        jsr prepare_sound
        jsr prepare_graphics
        jsr build_maze
        jsr draw_status_line
        jsr start_demo

; One turn of the game, once per frame. Everything happens from here.
turn:
        jsr wait_for_frame
        jsr show_actors         ; Quick, while the beam is off the picture
        jsr play_sound
        inc turns
        bne :+
        inc turns+1
:       jsr read_controls
        jsr start_if_asked
        jsr run_mode
        jsr place_actors
        jsr check_caught
        jsr draw_actors         ; Slow, so it draws where nobody can see yet
        jmp turn

.include "start.s"              ; From roms/shared, like a few others
.include "rules.s"
.include "maze.s"
.include "hamster.s"
.include "owls.s"
.include "demo.s"
.include "draw.s"
.include "art.s"
.include "status.s"
.include "effects.s"
.include "sid.s"
