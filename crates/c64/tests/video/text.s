; Standard text: every character in every color.
.include "common.inc"
test:   jsr sync
        jsr finish
        jmp test
