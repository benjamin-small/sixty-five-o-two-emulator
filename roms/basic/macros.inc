; Shorthand that Microsoft's source uses all the time, under its own names.
;
; [Y,A] means a 16-bit number with its low half in A and its high half in Y.
; "Word" means two bytes in memory, low half first.

; Load [Y,A] with the word at an address.
.macro ldwd word
        lda word
        ldy 1+word
.endmacro

; Load [Y,A] with a number or an address itself.
.macro ldwdi word
        lda #<(word)
        ldy #>(word)
.endmacro

; The same, into [X,A].
.macro ldwx word
        lda word
        ldx 1+word
.endmacro
.macro ldwxi word
        lda #<(word)
        ldx #>(word)
.endmacro

; And into [Y,X].
.macro ldxy word
        ldx word
        ldy 1+word
.endmacro
.macro ldxyi word
        ldx #<(word)
        ldy #>(word)
.endmacro

; Store [Y,A], [X,A] or [Y,X].
.macro stwd word
        sta word
        sty 1+word
.endmacro
.macro stwx word
        sta word
        stx 1+word
.endmacro
.macro stxy word
        stx word
        sty 1+word
.endmacro

; Set a byte to zero.
.macro clr place
        lda #0
        sta place
.endmacro

; Flip every bit of a byte.
.macro com place
        lda place
        eor #$FF
        sta place
.endmacro

; Push a word on the stack, or pull one.
.macro pshwd word
        lda 1+word
        pha
        lda word
        pha
.endmacro
.macro pulwd word
        pla
        sta word
        pla
        sta 1+word
.endmacro

; Jump if equal, or not equal, to places too far for a branch.
.macro jeq place
        bne *+5
        jmp place
.endmacro
.macro jne place
        beq *+5
        jmp place
.endmacro

; Branches that always branch. The 6502 has no BRA, so these use a flag whose
; value is certain.
.macro bcca place
        bcc place
.endmacro
.macro bcsa place
        bcs place
.endmacro
.macro beqa place
        beq place
.endmacro
.macro bnea place
        bne place
.endmacro

; Skip the next instruction, if it is one byte long, or two. The byte this puts
; down is the start of a BIT instruction, which takes the ones after it for its
; address and does nothing that matters.
.macro skip1
        .byte $24
.endmacro
.macro skip2
        .byte $2C
.endmacro

; Insist that the next character of the program is this one.
.macro synchk character
        lda #<(character)
        jsr synchr
.endmacro

; Text whose last letter has its top bit set, to mark the end.
.macro dc text
        .repeat .strlen(text)-1, i
        .byte .strat(text, i)
        .endrepeat
        .byte .strat(text, .strlen(text)-1) | $80
.endmacro

; The next word of the language. Q is its token, the byte that stands for it.
.macro dci text
        Q .set Q+1
        dc text
.endmacro
