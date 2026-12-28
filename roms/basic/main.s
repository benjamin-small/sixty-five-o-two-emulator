; BASIC, for the Commodore 64.
;
; Adapted from Microsoft's BASIC M6502 8K VER 1.1, of 1978, which was written for
; six other machines.
;
;   COPYRIGHT 1976 BY MICROSOFT
;
; Microsoft published its source in 2025 under the MIT license, in LICENSE:
; https://github.com/microsoft/BASIC-M6502
;
; COMMENTS IN CAPITALS ARE MICROSOFT'S. Ours are like this one, and wherever we
; changed or added something, one starts with "C64:". README.md is a guide to
; the rest, and explanation.txt is Microsoft's.
;
; Names in CAPITALS are constants. Names in lower case are places in memory:
; routines and variables. They are short because Microsoft's assembler only read
; the first six letters.

.setcpu "6502"

.include "macros.inc"
.include "constants.inc"
.include "system.inc"

.segment "ZEROPAGE"
.include "zero_page.inc"

; C64: a load address, and a jump to the start-up code at the end. The PET kept
; BASIC in a ROM and knew where to look.
.segment "HEADER"
        .word start             ; Where the C64 should load the file

.segment "CODE"
start:  jmp init

.include "words.s"
.include "storage.s"
.include "ready.s"
.include "statements.s"
.include "print.s"
.include "input.s"
.include "formulas.s"
.include "variables.s"
.include "strings.s"
.include "memory.s"
.include "arithmetic.s"
.include "numbers.s"
.include "functions.s"
.include "begin.s"
.include "c64.s"
