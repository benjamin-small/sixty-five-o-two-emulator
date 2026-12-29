; The title drives itself. This is what someone who knows the train would do: go as
; fast as they can still stop from, and wait until everyone is on.

choose_for_driver:
        lda #0
        sta buttons
        lda doors
        beq @drive
        lda people_left
        bne @done
        lda door_clock
        cmp #150
        bcc @done
        bcs @faster

@drive: lda to_go+1             ; Far away?
        cmp #2
        bcs @faster
        lsr a                   ; One place in the list for every 32 pixels
        lda to_go
        ror a
        cmp #4 / 2
        bcc @slower
        lsr a
        lsr a
        lsr a
        lsr a
        tax
        lda speed               ; In 16ths of a pixel
        asl a
        asl a
        asl a
        asl a
        sta temp
        lda speed_part
        lsr a
        lsr a
        lsr a
        lsr a
        ora temp
        cmp safe_speed,x
        beq @done
        bcs @slower
@faster:
        lda #BUTTON_A
        sta buttons
@done:  rts
@slower:
        lda #BUTTON_B
        sta buttons
        rts

; The fastest it can go with this far left, in 16ths of a pixel each turn.
safe_speed:
        .byte 6, 20, 29, 35, 41, 46, 50, 54, 58, 62, 64, 64, 64, 64, 64, 64
