; The story goes up beside the window, which stays where it is. The video chip can't do that by
; itself: when it moves, the whole picture does.
;
; The MMC5 answers for the screen from the 21st column on, with a picture from its own memory.
; That has a line of its own to start from. So the story is written once, and then one store
; moves it all.

STORY_ROWS = 30
STORY_PACE = 6                  ; Pictures for each line that it goes up

; The window has the first 20 tiles of every row of the chip's memory, and this has the rest.
write_story:
        lda #<(CHIP_MEMORY + WINDOW_WIDTH)
        sta to
        lda #>(CHIP_MEMORY + WINDOW_WIDTH)
        sta to+1
        lda #<story
        sta from
        lda #>story
        sta from+1
        ldx #STORY_ROWS
@row:   ldy #0
:       lda (from),y
        sta (to),y
        iny
        cpy #32 - WINDOW_WIDTH
        bne :-
        tya
        clc
        adc from
        sta from
        bcc :+
        inc from+1
:       jsr next_row
        dex
        bne @row

        ldx #63                 ; After the rows come their colors, as on any screen
        lda #VIOLET * %01010101 ; The same for all four squares
:       sta CHIP_MEMORY + STORY_ROWS * 32,x
        dex
        bpl :-
        rts

; Go up one line, or stay. It is as tall as the screen, so it follows itself around.
move_story:
        ldx story_line
        dec story_wait
        bpl @show
        lda #STORY_PACE - 1
        sta story_wait
        inx
        cpx #STORY_ROWS * 8
        bne :+
        ldx #0
:       stx story_line
@show:  stx SPLIT_LINE
        rts

story:
        .byte " THE WINDOW "
        .byte "            "
        .byte " A STORM    "
        .byte " BROKE IT.  "
        .byte "            "
        .byte " NOBODY HAD "
        .byte " MONEY FOR  "
        .byte " NEW GLASS. "
        .byte "            "
        .byte " SO THE     "
        .byte " BAKER GAVE "
        .byte " A RED JAR, "
        .byte " THE FERRY  "
        .byte " A BLUE     "
        .byte " LAMP, AND  "
        .byte " THE SCHOOL "
        .byte " ALL ITS    "
        .byte " GREEN      "
        .byte " BOTTLES.   "
        .byte "            "
        .byte " NO TWO     "
        .byte " PANES WERE "
        .byte " ALIKE.     "
        .byte "            "
        .byte " THAT IS    "
        .byte " WHY YOU    "
        .byte " CAN SEE US "
        .byte " ALL IN IT. "
        .byte "            "
        .byte "            "
        .assert * - story = STORY_ROWS * (32 - WINDOW_WIDTH), error, "the story isn't 30 rows"
