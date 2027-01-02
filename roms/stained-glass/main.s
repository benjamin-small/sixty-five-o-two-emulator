; Stained Glass: a church window, a story beside it, and an organ.
;
; It isn't a game. It shows what the largest chip that Nintendo put in cartridges can do,
; and what the console does without it. Press A to take the chip's help away.
;
; This file has the start of the program, and what happens for every picture. README.md says
; where to read next.

.include "nes.inc"
.include "mmc5.inc"
.include "variables.inc"

; What an emulator needs to know about the cartridge. A real one has no need of it.
.segment "HEADER"
        .byte "NES", $1A
        .byte 1                 ; 16 KB of program
        .byte 2                 ; 16 KB of shapes
        .byte $50               ; Board 5, which is MMC5
        .byte $08               ; The rest is in the newer format
        .byte 0, 0, 0, 0

; Where the processor goes first, and when it is interrupted
.segment "VECTORS"
        .addr new_picture, start, next_third

.include "window.s"
.include "letters.s"

.segment "CODE"
start:  sei
        cld
        ldx #$40
        stx FRAME_COUNTER       ; Keep the sound chip from interrupting
        ldx #$FF
        txs
        inx
        stx PICTURE_CONTROL     ; No interrupts and no picture yet
        stx PICTURE_SHOW
        bit PICTURE_STATUS
:       bit PICTURE_STATUS      ; The video chip needs two pictures to warm up
        bpl :-
        txa
@clear: sta $00,x
        inx
        bne @clear
:       bit PICTURE_STATUS
        bpl :-

        jsr set_up_chip
        jsr give_glass
        jsr write_story
        jsr draw_window
        jsr share_colors
        jsr send_palette
        jsr start_organ
        lda #HELP
        sta help
        lda #%10000000          ; Interrupt for each picture
        sta PICTURE_CONTROL
        cli                     ; Let the cartridge interrupt too

; The pictures draw themselves, so all that is left to do is to look for A.
turn:   lda frame
:       cmp frame
        beq :-
        jsr read_buttons
        lda pressed
        and #BUTTON_A
        beq turn
        lda help
        eor #HELP ^ NO_HELP
        sta help
        jmp turn

; The video chip interrupts here when a picture is finished. For the next 2,270 cycles nobody
; is looking.
new_picture:
        pha
        txa
        pha
        tya
        pha
        lda help                ; This is all it takes to have the chip's help, or not
        sta MEMORY_USE
        jsr name_helper
        jsr start_thirds
        jsr move_story
        lda #0
        sta PICTURE_SCROLL
        sta PICTURE_SCROLL
        lda #%10000000
        sta PICTURE_CONTROL
        lda #%00001010          ; Show the background, up to the left edge
        sta PICTURE_SHOW
        jsr play_organ
        inc frame
        pla
        tay
        pla
        tax
        pla
        rti

; A controller hands over its eight buttons one at a time.
read_buttons:
        lda buttons
        sta temp
        lda #1
        sta CONTROLLER
        lsr a
        sta CONTROLLER
        ldx #8
:       lda CONTROLLER
        lsr a
        rol buttons
        dex
        bne :-
        lda temp
        eor #$FF
        and buttons
        sta pressed
        rts

; Banks of shapes of 4 KB, and the story from the 21st column on.
set_up_chip:
        lda #3
        sta PROGRAM_SIZE
        lda #1
        sta SHAPES_SIZE
        lda #0
        sta SCREENS
        sta HIGHER_BANKS
        sta story_line
        lda #SPLIT_FROM | WINDOW_WIDTH
        sta SPLIT
        lda #LETTERS
        sta SPLIT_BANK
        lda #FILLING
        sta MEMORY_USE
        rts

send_palette:
        lda #$3F
        sta PICTURE_ADDRESS
        ldx #0
        stx PICTURE_ADDRESS
:       lda palette,x
        sta PICTURE_DATA
        inx
        cpx #16
        bne :-
        rts

; Four kinds of glass, from dark to light. Lead is black, and comes first in each.
palette:
        .byte $0F, $06, $27, $38        ; Red, orange and gold
        .byte $0F, $02, $12, $31        ; Blue
        .byte $0F, $0A, $1A, $29        ; Green
        .byte $0F, $04, $24, $30        ; Violet, pink and white

.include "draw.s"
.include "glass.s"
.include "alone.s"
.include "story.s"
.include "organ.s"
