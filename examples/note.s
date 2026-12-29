; An NES cartridge that plays a note on two voices, and a noise that fades away.
; Built as note.nes: ca65 note.s && ld65 -t none -S 0 -o note.nes note.o

        .byte "NES", $1A        ; what a .nes file begins with
        .byte 1, 0              ; 16 KB of program, and no shapes
        .res 10

        .org $C000
start:  LDA #%00001111          ; switch on two pulses, the triangle and noise
        STA $4015

        LDA #%10111001          ; high for half of each wave, until told to stop,
        STA $4000               ; at volume 9
        LDA #%00001000          ; keep to one pitch
        STA $4001
        LDA #<284               ; 1,789,773 / 16 / (284 + 1) is 392 waves a second,
        STA $4002               ; which is a G
        LDA #>284
        STA $4003               ; this starts the note

        LDA #%11111111          ; until told to stop
        STA $4008
        LDA #<569               ; 1,789,773 / 32 / (569 + 1) is 98, two octaves lower
        STA $400A
        LDA #>569
        STA $400B

        LDA #%00000111          ; fade, a step every 8 quarters of a picture
        STA $400C
        LDA #3                  ; a hiss
        STA $400E
        LDA #%00001000          ; for as long as there is
        STA $400F

wait:   JMP wait

        .res $FFFA - *
        .addr wait, start, wait ; where it begins, and nothing for interrupts to do
