; The hamster: reading the controls, moving, and picking up pellets.

STICK_UP    = %00001
STICK_DOWN  = %00010
STICK_LEFT  = %00100
STICK_RIGHT = %01000
STICK_FIRE  = %10000

; Read joystick 2, and the W, A, S, D and space keys, into `stick`.
;
; The keyboard is a grid. Pull one column's wire low on port A, and port B
; shows which keys in it are down, as zeros. The joystick shares port A.
read_controls:
        lda #$FF
        sta CIA1_PORT_A         ; No columns, so only the joystick shows
        lda CIA1_PORT_A
        eor #$FF
        and #%11111
        sta stick
        ldx #4
@key:   lda key_column,x
        sta CIA1_PORT_A
        lda CIA1_PORT_B
        and key_row,x
        bne :+                  ; 1 means up
        lda key_meaning,x
        ora stick
        sta stick
:       dex
        bpl @key
        rts

                                ; W, A, S, D, space
key_column:
        .byte %11111101, %11111101, %11111101, %11111011, %01111111
key_row:
        .byte %00000010, %00000100, %00100000, %00000100, %00010000
key_meaning:
        .byte STICK_UP, STICK_LEFT, STICK_DOWN, STICK_RIGHT, STICK_FIRE

; Turn the stick into the way the player wants to go. It stays wanted after
; they let go, so turns can be asked for early. If two ways are pushed at once,
; the new one wins, which makes corners easy.
steer:
        ldx #3
        ldy #NO_WAY
@way:   lda stick
        and stick_bit,x
        beq @next
        txa
        tay
        cpx heading+HAMSTER
        bne @found
@next:  dex
        bpl @way
        cpy #NO_WAY
        beq @done
@found: sty wanted
@done:  rts

stick_bit:                      ; In the order of the ways
        .byte STICK_UP, STICK_RIGHT, STICK_DOWN, STICK_LEFT

move_hamster:
        lda walking
        bne @going
        jsr choose_way          ; Standing still: is there somewhere to go?
        lda walking
        beq @done
@going: lda wanted
        eor heading+HAMSTER
        cmp #2                  ; Opposite ways differ by 2
        bne :+
        jsr turn_back
:       ldx cheeks              ; The fuller, the slower
        lda hamster_speed,x
        sta speed+HAMSTER
        lda hamster_speed_part,x
        sta speed_part+HAMSTER
        ldx #HAMSTER
        jsr advance
        bcc @done
        jsr arrive
        jsr choose_way
@done:  rts

; Speeds for 0 to 8 pellets, from 1.5 pixels a turn down to 0.9.
hamster_speed:
        .byte >384, >368, >352, >336, >318, >300, >280, >256, >232
hamster_speed_part:
        .byte <384, <368, <352, <336, <318, <300, <280, <256, <232

; Move actor X along its path. The carry flag is set if it reached the next
; place.
advance:
        lda step_part,x
        clc
        adc speed_part,x
        sta step_part,x
        lda step,x
        adc speed,x
        sta step,x
        cmp #SPACING
        bcc @done
        sbc #SPACING            ; Carry is set
        sta step,x
        ldy heading,x
        lda place,x
        clc
        adc way_change,y
        sta place,x
        sec
@done:  rts

; Turn round between two places: start from the far one, facing the other way.
turn_back:
        ldy heading+HAMSTER
        lda place+HAMSTER
        clc
        adc way_change,y
        sta place+HAMSTER
        tya
        eor #2
        sta heading+HAMSTER
        lda #SPACING
        sec
        sbc step+HAMSTER
        sta step+HAMSTER
        lda demo
        beq :+
        jmp think_ahead         ; It was planning for the other place
:       rts

; The hamster is exactly at a place. Take the wanted way if there is one, or
; carry on, or stop. The demo has its own idea of what it wants, and then
; starts thinking about the next place.
choose_way:
        lda demo
        beq take_way
        jsr finish_search
        lda plan
        sta wanted
        jsr take_way
        jmp think_ahead

take_way:
        ldy place+HAMSTER
        ldx wanted
        cpx #NO_WAY
        beq @ahead
        lda links,y
        and way_bit,x
        beq @ahead
        stx heading+HAMSTER
        lda #1
        sta walking
        rts
@ahead: ldx heading+HAMSTER
        lda walking
        beq @stop
        lda links,y
        and way_bit,x
        bne @done
@stop:  lda #0
        sta walking
        sta step+HAMSTER
        sta step_part+HAMSTER
@done:  rts

; Pick up what is here, or bank at the nest.
arrive:
        ldy place+HAMSTER
        cpy #NEST
        bne :+
        jmp bank_pellets
:       lda pellets,y
        beq @done
        ldx cheeks
        cpx #CHEEKS_HOLD
        beq @done               ; No room. Leave it
        lda #0
        sta pellets,y
        tya
        sta carried,x
        txa                     ; PELLET is 0, so this is its note
        jsr play_effect
        inc cheeks
        lda #FLOOR_TILE
        jsr draw_object
        jsr show_cheeks
        lda cheeks
        cmp #CHEEKS_HOLD
        bne @done
        jmp say_full
@done:  rts
