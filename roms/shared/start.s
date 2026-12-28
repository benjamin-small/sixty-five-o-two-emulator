; Taking over the machine, and other things every game here needs. A game says
; where its larger variables start with RAM_START, and has a variable, `seed`.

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
