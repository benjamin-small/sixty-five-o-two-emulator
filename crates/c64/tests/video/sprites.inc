; Shared by the test programs that use sprites. Included after common.inc.

places       = $D000            ; Across and down, in turn, for each sprite
high_places  = $D010
sprites_on   = $D015
tall         = $D017
behind       = $D01B
several      = $D01C            ; Multicolor
wide         = $D01D
touched      = $D01E            ; Other sprites
touched_text = $D01F
shared       = $D025
own_colors   = $D027
pointers     = $07F8
shapes       = $3800            ; Two shapes, over part of the character set

; Like sync, but always to the same cycle. When sync first looks at the line
; number just as it changes, it ends up a cycle early. This starts a few cycles
; late, so it always has to creep back.
DELAY = 62
line_up:
        jsr sync
        ldx #31
        wait DELAY
:       inx                     ; 2
        ldy #10                 ; 2
:       dey                     ; 49
        bne :-
        nop                     ; 2
        cpx line                ; 4
        beq :--                 ; 3, making 62
        ; That took one line less if sync was early. Go on to a known one.
:       inx                     ; 2
        ldy #11                 ; 2
:       dey                     ; 54
        bne :-
        cpx #40                 ; 2
        bne :--                 ; 3, making 63
        rts

; Draw two shapes: one with every pair of dots there is, and a solid one. Give
; each sprite the first shape and a color of its own.
.macro make_sprites
        ldx #62
:       txa
        asl a
        asl a
        asl a
        eor #$1B
        sta shapes,x
        lda #$FF
        sta shapes+64,x
        dex
        bpl :-
        ldx #7
:       lda #shapes / 64
        sta pointers,x
        lda sprite_colors,x
        sta own_colors,x
        dex
        bpl :-
        lda #11
        sta shared
        lda #15
        sta shared+1
        jmp :+                  ; Past the colors
sprite_colors:
        .byte 1, 2, 3, 4, 5, 7, 8, 10
:
.endmacro
