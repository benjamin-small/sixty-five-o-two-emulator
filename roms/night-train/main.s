; Night Train: drive the last train of the day, and stop where people are waiting.
;
; This file has the start of the program, and the turn that everything happens in.
; README.md says where to read next.

.include "nes.inc"
.include "sound.inc"
.include "variables.inc"

; What an emulator needs to know about the cartridge. A real one has no need of it.
.segment "HEADER"
        .byte "NES", $1A
        .byte 2                 ; 32 KB of program
        .byte 2                 ; 16 KB of shapes
        .byte $41               ; Board 4, which is MMC3. The two screens are side by side
        .byte $08               ; The rest is in the newer format
        .byte 0, 0, 0, 0

; Where the processor goes first, and when it is interrupted
.segment "VECTORS"
        .addr new_picture, start, new_part

; Pictures come first, because `sky-tiles.s` also says which letter has which
; number, and everything after it relies on that.
.segment "SKY"
.include "sky-tiles.s"
.segment "HILLS"
        start_pictures
.include "hill-tiles.s"
.segment "TRAIN"
        start_pictures
.include "train-tiles.s"
.include "wheel-tiles.s"
.segment "SPRITES"
        start_pictures
.include "sprite-tiles.s"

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
        inx
        bne @clear
:       bit PICTURE_STATUS
        bpl :-

        jsr set_up_board
        lda #%10001000          ; Interrupt for each picture. Sprites use table 1
        sta PICTURE_CONTROL
        cli                     ; Let the cartridge interrupt too
        jsr show_title

; One turn for each picture, 60 times a second.
turn:   jsr wait_for_picture
        jsr read_buttons
        lda pressed
        and #BUTTON_START
        beq @go_on
        lda mode
        cmp #DRIVING
        beq @go_on
        jsr new_game
        jmp turn
@go_on: lda mode
        cmp #ENDED
        beq @draw
        cmp #TITLE
        bne :+
        jsr choose_for_driver
:       jsr drive
        jsr make_noises
        jsr move_people
        jsr pass_time
@draw:  jsr draw_ground
        jsr move_smoke
        jsr draw_sprites
        jsr look_from_train
        jmp turn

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
        jsr send_sky
        jsr start_parts
        lda #%00011110          ; Show the background and sprites
        sta PICTURE_SHOW
@dark:  jsr play_sound          ; The picture is safe, so there is no more hurry
        inc frame
        pla
        tay
        pla
        tax
        pla
        rti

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

show_title:
        lda #TITLE
        sta mode
        jsr start_journey
        ldx #0                  ; The name in the first three rows of the sky
:       lda title,x
        sta sky,x
        inx
        cpx #3*32
        bne :-
        lda #<press_start
        ldy #>press_start
        ldx #4*32
        jmp print

new_game:
        lda #DRIVING
        sta mode
        jsr start_journey
        jsr draw_map
        jmp draw_status

.include "parts.s"
.include "line.s"
.include "driving.s"
.include "driver.s"
.include "people.s"
.include "ground.s"
.include "sky.s"
.include "scene.s"
.include "sprites.s"
.include "noises.s"
.include "sound.s"
