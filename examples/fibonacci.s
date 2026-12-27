; The first 14 Fibonacci numbers, written to $0200 onwards.
; Built as fibonacci.prg, which loads at $0600.

        * = $0600

        LDA #$00        ; the first two numbers are 0 and 1
        STA $0200
        LDA #$01
        STA $0201
        LDX #$00
loop:   CLC
        LDA $0200,X     ; add a number and the one after it
        ADC $0201,X
        STA $0202,X     ; to get the next
        INX
        CPX #$0C
        BNE loop
        BRK
