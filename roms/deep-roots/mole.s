; The mole: walking, digging and finding.

DIGGING_TIME = 18
BUMPED_TIME  = 45

; Which way each cell is, for RIGHT, LEFT, DOWN and UP
way_x:  .byte 1, <-1, 0, 0
way_y:  .byte 0, 0, 1, <-1

; It always walks from the middle of one cell to the middle of the next, so it only
; has to decide something when it gets there.
move_mole:
        lda digging
        beq @walk
        dec digging
        bne @place
        jsr dug_through
@place: jmp place_mole
@walk:  lda walked
        beq @decide
        clc
        adc #2
        sta walked
        cmp #16
        bne place_mole
        lda #0
        sta walked
        lda next_x
        sta cell_x
        lda next_y
        sta cell_y
        jsr look_for_seed
        jmp place_mole

@decide:
        lda buttons
        and #BUTTON_A
        beq @go
        jsr find_next
        bcs @go                 ; That is another screen
        lda room,y
        cmp #SOIL
        beq @dig
        cmp #BURIED
        bne @go
@dig:   lda #DIGGING_TIME
        sta digging
        lda #DIG
        jsr play_effect
        jmp place_mole

@go:    lda buttons             ; The lowest four are right, left, down and up
        ldx #0
:       lsr a
        bcs @found
        inx
        cpx #4
        bne :-
        lda #0                  ; None of them
        sta stuck
        jmp place_mole
@found: cpx facing
        beq :+
        lda #0                  ; Whatever is that way hasn't been knocked on
        sta stuck
:       stx facing
        jsr find_next
        bcs leave_screen
        lda room,y
        cmp #WALL
        beq is_stuck
        cmp #SOIL
        beq is_stuck
        cmp #THING
        beq is_stuck
        cmp #BURIED
        beq is_stuck
        lda #0
        sta stuck
        lda #2
        sta walked
        ; Carry on into place_mole.

; Work out where it is in pixels.
place_mole:
        lda cell_x
        jsr times_16
        sta mole_x
        lda cell_y
        jsr times_16
        sta mole_y
        ldx facing
        beq @right
        dex
        beq @left
        dex
        beq @down
        sec                     ; Up
        sbc walked
        sta mole_y
        rts
@right: lda mole_x
        clc
        adc walked
        sta mole_x
        rts
@left:  lda mole_x
        sec
        sbc walked
        sta mole_x
        rts
@down:  clc
        adc walked
        sta mole_y
        rts

; Something is in the way. Knock on it once, and not again until the mole has turned
; or done something else.
is_stuck:
        lda stuck
        bne place_mole
        inc stuck
        lda #KNOCK
        jsr play_effect
        jmp place_mole

; The cell in front of the mole. Leaves its number in Y, or sets the carry flag if
; it is off the screen.
find_next:
        ldx facing
        lda cell_x
        clc
        adc way_x,x
        sta next_x
        cmp #16
        bcs @off                ; Also if it went below 0, which makes 255
        lda cell_y
        clc
        adc way_y,x
        sta next_y
        cmp #ROWS
        bcs @off
        jsr times_16
        ora next_x
        tay
        clc
@off:   rts

; Into the next screen, on the other side of it.
leave_screen:
        ldx facing
        lda screen
        clc
        adc screen_that_way,x
        sta screen
        lda cell_that_way,x
        cpx #DOWN
        bcs @up_or_down
        sta cell_x
        jmp enter_screen
@up_or_down:
        sta cell_y
        jmp enter_screen

screen_that_way:        .byte 1, <-1, 4, <-4
cell_that_way:          .byte 0, 15, 0, ROWS-1

times_16:
        asl a
        asl a
        asl a
        asl a
        rts

; It has dug through the soil in front of it.
dug_through:
        jsr find_next
        lda room,y
        ldx #FLOOR
        cmp #BURIED
        bne :+
        ldx #SEED               ; There was something in it
:       txa
        sta room,y
        jsr set_dug
        jmp redraw_cell

; Take the seed, if it is on one.
look_for_seed:
        lda cell_y
        jsr times_16
        ora cell_x
        tay
        lda room,y
        cmp #SEED
        beq take_seed
        rts
take_seed:
        lda #FLOOR
        sta room,y
        ldx screen
        lda seed_here,x
        ora found
        sta found
        jsr redraw_cell
        jsr count_seeds         ; The number goes in the outbox after the cell
        sta outbox+17
        lda #>SEEDS_ADDRESS
        sta outbox+14
        lda #<SEEDS_ADDRESS
        sta outbox+15
        lda #1
        sta outbox+16
        lda #0
        sta outbox+18
        jsr save_game
        lda #FIND
        jsr play_effect
        lda found
        cmp #%11111111
        bne @none
        jmp show_ending         ; That was the last one
@none:  rts

; Whether a creature is touching the mole.
look_for_bump:
        ldx creatures
@next:  dex
        bmi @none
        lda creature_x,x
        sec
        sbc mole_x
        jsr is_near
        bcs @next
        lda creature_y,x
        sbc mole_y              ; The carry flag is clear, which takes 1 more
        jsr is_near
        bcs @next
        lda #BUMPED_TIME
        sta bumped
        lda #THUMP              ; Two at once, on different voices
        jsr play_effect
        lda #FALL
        jmp play_effect
@none:  rts

; Clears the carry flag if A is between -10 and 10.
is_near:
        clc
        adc #10
        cmp #21
        rts

; Back to where it came in. Its tunnels stay.
start_screen_over:
        lda mode
        cmp #DEMO
        bne :+
        jmp show_title          ; The demo doesn't try again
:       lda entry_x
        sta cell_x
        lda entry_y
        sta cell_y
        lda #0
        sta walked
        sta digging
        jsr fill_room           ; This also puts the creatures back
        jmp place_mole
