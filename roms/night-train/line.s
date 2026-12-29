; The railway: where its stations are, and when the train should be there.
;
; Stops are in units of 512 pixels, which is also one tile on the map. The timetable
; is in minutes after ten o'clock. A minute takes a second.

STOPS = 6
FIRST_STOP = 256                ; Where the first is, in pixels

stop_at:        .byte 0,  4,  8, 14, 18, 25
stop_time:      .byte 0, 18, 34, 54, 71, 93
stop_people:    .byte 3,  5,  4,  6,  5,  0

; Eight letters each
stop_names:
        .byte "MOSSY   "
        .byte "MILL    "
        .byte "OWLS    "
        .byte "FERRY   "
        .byte "PINES   "
        .byte "HARBOR  "

; How many pixels are left to stop X. To its left is above zero.
find_to_go:
        lda stop_at,x
        asl a                   ; Times 512, plus where the first one is
        clc
        adc #>FIRST_STOP
        sta temp
        lda #<FIRST_STOP
        sec
        sbc position
        sta to_go
        lda temp
        sbc position+1
        sta to_go+1
        rts
