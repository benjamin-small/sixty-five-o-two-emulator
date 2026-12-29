; The game plays itself. A letter is a step, and the letters were chosen by someone
; who knows the way: R, L, U and D to walk, A to dig, and a dot to wait a moment.

show_demo:
        lda #<demo_steps
        sta demo_at
        lda #>demo_steps
        sta demo_at+1
        lda #1
        sta chance              ; The same luck every time
        sta chance+1
        sta frame
        lda #DEMO
        ldx #>demo_dug
        jmp start_game

; Press the button for the next step, if the last one is finished.
choose_for_demo:
        lda pressed
        beq :+
        jmp show_title          ; Someone is here
:       lda bumped
        ora walked
        ora digging
        beq @next
        lda #0
        sta buttons
        rts
@next:  ldy #0
        lda (demo_at),y
        bne :+
        jmp show_title          ; That was all of them
:       inc demo_at
        bne :+
        inc demo_at+1
:       ldx #4
@which: cmp demo_letters,x
        beq @found
        dex
        bpl @which
@found: lda demo_buttons,x
        sta buttons
        rts

demo_letters:
        .byte "RLDUA."
demo_buttons:
        .byte BUTTON_RIGHT, BUTTON_LEFT, BUTTON_DOWN, BUTTON_UP, BUTTON_A, 0

demo_steps:
        .byte "DDDDRRRRRRRRRRRRRRRRRRRRRRRRUUUUAURRDRRUURRDDDDD"
        .byte "DDDDURARRRRRRDDDADDDDLDADDRRRDDRRRRRRRRRRRRRRRRU"
        .byte "UUUUULLLLUURRUULLALLLUURRRRUULLALUUDDRRDDLLLLDDR"
        .byte "RRRDDLLDDRRRRDDDDDDLLLLLLLLLLLLLLLLDADLDADDDLALL"
        .byte "ALLALLALLDDDDDRDDDDRRRDDRRRRRRURURUUUURURRDADDAD"
        .byte "RARRARDDDRRRAR.................................."
        .byte ".........................."
        .byte 0
