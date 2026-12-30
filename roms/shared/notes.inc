; Names for notes. A note's number is how far it is above the lowest C that the program
; has. `Fs4` is F sharp and `Bb4` is B flat, both in the octave that starts at middle C.
.macro name_notes lowest, octaves
    .repeat octaves, i
        .ident(.sprintf("C%d",  i + lowest)) = i * 12
        .ident(.sprintf("Cs%d", i + lowest)) = i * 12 + 1
        .ident(.sprintf("D%d",  i + lowest)) = i * 12 + 2
        .ident(.sprintf("Eb%d", i + lowest)) = i * 12 + 3
        .ident(.sprintf("E%d",  i + lowest)) = i * 12 + 4
        .ident(.sprintf("F%d",  i + lowest)) = i * 12 + 5
        .ident(.sprintf("Fs%d", i + lowest)) = i * 12 + 6
        .ident(.sprintf("G%d",  i + lowest)) = i * 12 + 7
        .ident(.sprintf("Ab%d", i + lowest)) = i * 12 + 8
        .ident(.sprintf("A%d",  i + lowest)) = i * 12 + 9
        .ident(.sprintf("Bb%d", i + lowest)) = i * 12 + 10
        .ident(.sprintf("B%d",  i + lowest)) = i * 12 + 11
    .endrepeat
.endmacro
