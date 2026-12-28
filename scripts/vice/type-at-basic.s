; Runs BASIC, unchanged, and types a session at it, for VICE to take a picture of
; where it ends. make-references.sh copies them to "basic.prg" and "session.txt"
; and supplies START, where BASIC is. The session ends VICE itself, with a POKE.

interrupt_vector = $0314                ; Where the KERNAL goes 60 times a second
key_buffer = $0277                      ; Characters typed and not yet read
keys_waiting = $C6
typist = $C000                          ; Memory that BASIC leaves alone
text = $FB
PAGES = 4                               ; Room for this and the session

.segment "CODE"
        .word $0801
        .org $0801
        .word @end_of_basic, 10
        .byte $9E, " 2064", 0          ; $0810
@end_of_basic:
        .word 0
        .res $0810 - *, 0

        ldx #0                          ; BASIC will use this memory, so move out
@copy:  .repeat PAGES, page
        lda typist_start + page * 256,x
        sta typist + page * 256,x
        .endrepeat
        inx
        bne @copy
        lda #<(typist + session - typist_start)
        sta text
        lda #>(typist + session - typist_start)
        sta text + 1
        sei
        lda interrupt_vector
        sta typist + go_on - typist_start + 1
        lda interrupt_vector + 1
        sta typist + go_on - typist_start + 2
        lda #<typist
        sta interrupt_vector
        lda #>typist
        sta interrupt_vector + 1
        cli
        jmp START

; Copied to "typist", so it can only use branches within itself.
typist_start:
        lda keys_waiting
        bne go_on
        ldy #0
        lda (text),y
        beq go_on                       ; The end
        cmp #10
        bne :+
        lda #13                         ; RETURN
:       sta key_buffer
        inc keys_waiting
        inc text
        bne go_on
        inc text + 1
go_on:  jmp $FFFF                       ; Filled in above

session:
        .incbin "session.txt"
        .byte 0
.assert * - typist_start <= PAGES * 256, error, "The session is too long"

        .res START - *, 0
        .incbin "basic.prg", 2
