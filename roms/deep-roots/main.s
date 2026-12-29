; Deep Roots: a mole looks for eight seeds in a world too big to see at once.
;
; This file has the start of the program, and the turn that everything happens in.
; README.md says where to read next.

.include "nes.inc"
.include "sound.inc"
.include "region.inc"
.include "variables.inc"

; What an emulator needs to know about the cartridge. A real one has no need of it.
.segment "HEADER"
        .byte "NES", $1A
        .byte 8                 ; The program is 8 banks of 16 KB
        .byte 0                 ; There is no ROM for shapes
        .byte $12               ; Board 1, which is MMC1, and there is a battery
        .byte $08               ; The rest is in the newer format
        .byte 0, 0
        .byte $70               ; 8 KB of memory that the battery keeps
        .byte $07               ; 8 KB of memory for shapes

; Where the processor goes first, and when it is interrupted
.segment "VECTORS"
        .addr new_picture, start, unused

; Text and pictures come first, because `letters.s` also says which character has
; which number, and everything after it relies on that.
.segment "RODATA"
.include "art.s"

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
        sta $0300,x
        sta $0400,x
        sta $0500,x
        inx
        bne @clear
:       bit PICTURE_STATUS
        bpl :-

        jsr set_up_board
        jsr copy_common_shapes
        lda #$FF
        sta region_drawn        ; None of them
        lda #%10001000          ; Interrupt for each picture. Sprites use table 1
        sta PICTURE_CONTROL
        jsr show_title

; One turn for each picture, 60 times a second.
turn:   jsr wait_for_picture
        jsr read_buttons
        lda mode
        beq @title
        cmp #ENDING
        beq @ending
        cmp #DEMO
        bne @play
        jsr choose_for_demo
        lda mode
        cmp #DEMO
        bne turn                ; Someone wants to play, or it is over
@play:  jsr play
        jmp turn
@title: jsr title_turn
        jmp turn
@ending:
        jsr ending_turn
        jmp turn

play:   lda bumped
        bne @bumped
        jsr move_mole
        jsr move_creatures
        jsr look_for_bump
        jmp draw_sprites
@bumped:
        dec bumped
        bne :+
        jsr start_screen_over
:       jmp draw_sprites

; The video chip interrupts here when a picture is finished. For the next 2,270
; cycles nobody is looking, and its memory can be changed.
new_picture:
        pha
        txa
        pha
        tya
        pha
        lda showing
        beq @dark
        lda #0
        sta SPRITE_ADDRESS
        lda #>SPRITES
        sta SPRITE_COPY
        jsr send_outbox
        lda #0
        sta PICTURE_SCROLL
        sta PICTURE_SCROLL
        lda #%10001000
        sta PICTURE_CONTROL
        lda #%00011110          ; Show the background and sprites
        sta PICTURE_SHOW
@dark:  jsr play_sound          ; The picture is safe, so there is no more hurry
        inc frame
        pla
        tay
        pla
        tax
        pla
unused: rti

wait_for_picture:
        lda frame
:       cmp frame
        beq :-
        rts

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

; A number from 0 to 255 that is hard to guess. It shifts 16 bits along, and
; feeds some of them back in. Leaves X alone.
random: ldy #8
        lda chance
@bit:   asl a
        rol chance+1
        bcc :+
        eor #$2D
:       dey
        bne @bit
        sta chance
        rts

.include "cartridge.s"
.include "screens.s"
.include "mole.s"
.include "creatures.s"
.include "sprites.s"
.include "saving.s"
.include "title.s"
.include "demo.s"
.include "effects.s"
.include "sound.s"

.include "garden.s"
.include "roots.s"
.include "cellar.s"
.include "caves.s"
