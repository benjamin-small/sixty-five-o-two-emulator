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
.include "variables.inc"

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
        jsr prepare_graphics
        jsr build_maze
        jsr draw_status_line
        jsr start_demo

; One turn of the game, once per frame. Everything happens from here.
turn:
        jsr wait_for_frame
        jsr show_actors         ; Quick, while the beam is off the picture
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

; Turn off everything we don't use, and swap the system software for the RAM
; behind it. After this the machine is all ours.
take_over:
        lda #%00101111
        sta PORT_DIRECTION
        lda #%00110101          ; Chips visible, BASIC and KERNAL hidden
        sta PORT
        lda #%01111111          ; No timer interrupts
        sta CIA1_INTERRUPTS
        sta CIA2_INTERRUPTS
        lda CIA1_INTERRUPTS     ; Reading forgets any that are waiting
        lda CIA2_INTERRUPTS
        lda #0
        sta VIC_INTERRUPTS
        sta VIC_SPRITES
        lda #<ignore            ; The RESTORE key still interrupts us
        sta NMI_VECTOR
        lda #>ignore
        sta NMI_VECTOR+1
        rts

ignore: rti

clear_variables:
        lda #0
        ldx #$02                ; 0 and 1 are the processor's port
:       sta $00,x
        inx
        bne :-
:       sta RAM_START,x
        sta RAM_START+$100,x
        sta RAM_START+$200,x
        inx
        bne :-
        lda #$5A                ; Any number but zero will do
        sta seed
        rts

; Wait until the beam has drawn the last line of the playing area. We then have
; about 7,000 cycles before it starts again at the top.
wait_for_frame:
        lda #LAST_LINE
:       cmp VIC_LINE
        bne :-
        rts

; A random number in A. The same start always gives the same numbers, so a game
; can be replayed exactly. Uses Y.
random:
        ldy #8
        lda seed
@next:  asl
        rol seed+1
        bcc :+
        eor #$39
:       dey
        bne @next
        sta seed
        rts

.include "rules.s"
.include "maze.s"
.include "hamster.s"
.include "owls.s"
.include "demo.s"
.include "draw.s"
.include "art.s"
.include "status.s"
