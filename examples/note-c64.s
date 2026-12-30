; A C64 program that plays a note on two voices, one through the filter, and a noise that
; fades away. Built as note-c64.prg, which loads at $C000:
; ca65 note-c64.s && ld65 -t none -S 0 -o note-c64.prg note-c64.o

        .word $C000             ; where to load it, as in every .prg file
        .org $C000

start:  SEI                     ; no interruptions
        LDA #%00011111          ; the volume at 15, and let through what is low
        STA $D418
        LDA #100                ; the filter's edge, about 6,000 waves a second
        STA $D416
        LDA #%00000001          ; the first voice goes through it
        STA $D417

        LDA #$13                ; 6,675 * 985,248 / 16,777,216 is 392 waves a second,
        STA $D400               ; which is a G
        LDA #$1A
        STA $D401
        LDA #$2A                ; how fast it rises, and falls after that
        STA $D405
        LDA #$89                ; stay at level 8 of 15, and how fast to fade in the end
        STA $D406
        LDA #%00100001          ; a sawtooth, and start the note
        STA $D404

        LDA #$85                ; 1,669 is 98 waves a second, two octaves lower
        STA $D407
        LDA #$06
        STA $D408
        LDA #$F0                ; stay at full
        STA $D40D
        LDA #%00010001          ; a triangle
        STA $D40B

        LDA #$20                ; how fast the noise moves
        STA $D40F
        LDA #$08                ; fall at once, to nothing
        STA $D413
        LDA #%10000001          ; noise
        STA $D412

wait:   JMP wait
