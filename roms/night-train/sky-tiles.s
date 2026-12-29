; Pictures for the sky: letters, stars, the moon, a map of the line and the title.
; In the sky's colors `o` is the night, `y` is moonlight and `#` is white. The same
; letters are on the stations' signs, where `o` is green.

; Text uses the numbers these pictures have, not the usual ones.
        .charmap 32, 0
        .repeat 26, letter
            .charmap 65 + letter, 1 + letter
        .endrepeat
        .repeat 10, digit
            .charmap 48 + digit, 27 + digit
        .endrepeat
        .charmap 58, 37

; Nothing, and A to G
        pixels "ooooooooo######oo#####ooo######oo#####ooo######oo######oo######o"
        pixels "ooooooooo##oo##oo##oo##oo##oooooo##oo##oo##oooooo##oooooo##ooooo"
        pixels "ooooooooo##oo##oo##oo##oo##oooooo##oo##oo##oooooo##oooooo##ooooo"
        pixels "ooooooooo######oo#####ooo##oooooo##oo##oo#####ooo#####ooo##o###o"
        pixels "ooooooooo##oo##oo##oo##oo##oooooo##oo##oo##oooooo##oooooo##oo##o"
        pixels "ooooooooo##oo##oo##oo##oo##oooooo##oo##oo##oooooo##oooooo##oo##o"
        pixels "ooooooooo##oo##oo#####ooo######oo#####ooo######oo##oooooo######o"
        pixels "oooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo"

; H to O
        pixels "o##oo##ooo####oooooo###oo##oo##oo##oooooo##ooo##o##oo##oo######o"
        pixels "o##oo##oooo##oooooooo##oo##o##ooo##oooooo###o###o###o##oo##oo##o"
        pixels "o##oo##oooo##oooooooo##oo####oooo##oooooo#######o######oo##oo##o"
        pixels "o######oooo##oooooooo##oo###ooooo##oooooo##o#o##o######oo##oo##o"
        pixels "o##oo##oooo##oooo##oo##oo####oooo##oooooo##ooo##o##o###oo##oo##o"
        pixels "o##oo##oooo##oooo##oo##oo##o##ooo##oooooo##ooo##o##oo##oo##oo##o"
        pixels "o##oo##ooo####ooo######oo##oo##oo######oo##ooo##o##oo##oo######o"
        pixels "oooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo"

; P to W
        pixels "o######oo######oo######oo######oo######oo##oo##oo##oo##oo##ooo##"
        pixels "o##oo##oo##oo##oo##oo##oo##oooooooo##oooo##oo##oo##oo##oo##ooo##"
        pixels "o##oo##oo##oo##oo##oo##oo##oooooooo##oooo##oo##oo##oo##oo##ooo##"
        pixels "o######oo##oo##oo######oo######oooo##oooo##oo##oo##oo##oo##o#o##"
        pixels "o##oooooo##oo##oo####oooooooo##oooo##oooo##oo##oo##oo##oo#######"
        pixels "o##oooooo##o##ooo##o##ooooooo##oooo##oooo##oo##ooo####ooo###o###"
        pixels "o##oooooo###o##oo##oo##oo######oooo##oooo######oooo##oooo##ooo##"
        pixels "oooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo"

; X to 4
        pixels "o##oo##oo##oo##oo######oo######oooo##oooo######oo######oo##oo##o"
        pixels "o##oo##oo##oo##oooooo##oo##oo##ooo###oooooooo##oooooo##oo##oo##o"
        pixels "oo####ooo##oo##ooooo##ooo##o###oooo##oooooooo##oooooo##oo##oo##o"
        pixels "ooo##oooo######oooo##oooo######oooo##oooo######ooo#####oo######o"
        pixels "oo####ooooo##ooooo##ooooo###o##oooo##oooo##oooooooooo##oooooo##o"
        pixels "o##oo##oooo##oooo##oooooo##oo##oooo##oooo##oooooooooo##oooooo##o"
        pixels "o##oo##oooo##oooo######oo######ooo####ooo######oo######oooooo##o"
        pixels "oooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo"

; 5 to 9, a colon and two kinds of star
        pixels "o######oo######oo######oo######oo######ooooooooooooooooooooooooo"
        pixels "o##oooooo##oooooooooo##oo##oo##oo##oo##ooooooooooooooooooooooooo"
        pixels "o##oooooo##oooooooooo##oo##oo##oo##oo##oooo##oooooooooooooyooooo"
        pixels "o######oo######ooooo##ooo######oo######oooo##ooooooo#ooooooooooo"
        pixels "ooooo##oo##oo##oooo##oooo##oo##oooooo##ooooooooooooooooooooooooo"
        pixels "ooooo##oo##oo##oooo##oooo##oo##oooooo##oooo##ooooooooooooooooooo"
        pixels "o######oo######oooo##oooo######oo######oooo##oooooooooooooooooyo"
        pixels "oooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo"

; The top of the moon, then the line on the map and a station on it
        pixels "oooooooooooooooooooooooooooooooo"
        pixels "ooooyy#ooooooooooooooooooo###ooo"
        pixels "oooy###oooooooooooooooooo#####oo"
        pixels "ooyy##ooooooooooyyyyyyyyy#####yy"
        pixels "oyy###ooooooooooooooooooo#####oo"
        pixels "oyy###oooooooooooooooooooo###ooo"
        pixels "oy####oooooooooooooooooooooooooo"
        pixels "oy####oooooooooooooooooooooooooo"

; The rest of the moon
        pixels "oy####oooooooooo"
        pixels "oyy####ooooooooo"
        pixels "oyy####ooooooooo"
        pixels "oyyy#####ooooooo"
        pixels "ooyy##########oo"
        pixels "oooyyy#######ooo"
        pixels "ooooyyyy###yoooo"
        pixels "oooooooooooooooo"

; The title is made of blocks a quarter of the size of a tile. These are all 16 ways
; that a tile's quarters can be there or not, so any title can be built from them.
FIRST_BLOCK = 46
        pixels "oooooooo####oooooooo############oooooooo####oooooooo############"
        pixels "oooooooo####oooooooo############oooooooo####oooooooo############"
        pixels "oooooooo####oooooooo############oooooooo####oooooooo############"
        pixels "ooooooooyyyyooooooooyyyyyyyyyyyyooooooooyyyyooooooooyyyyyyyyyyyy"
        pixels "oooooooooooooooooooooooooooooooo####oooo####oooo####oooo####oooo"
        pixels "oooooooooooooooooooooooooooooooo####oooo####oooo####oooo####oooo"
        pixels "oooooooooooooooooooooooooooooooo####oooo####oooo####oooo####oooo"
        pixels "ooooooooooooooooooooooooooooooooyyyyooooyyyyooooyyyyooooyyyyoooo"

        pixels "oooooooo####oooooooo############oooooooo####oooooooo############"
        pixels "oooooooo####oooooooo############oooooooo####oooooooo############"
        pixels "oooooooo####oooooooo############oooooooo####oooooooo############"
        pixels "ooooooooyyyyooooooooyyyyyyyyyyyyooooooooyyyyooooooooyyyyyyyyyyyy"
        pixels "oooo####oooo####oooo####oooo####################################"
        pixels "oooo####oooo####oooo####oooo####################################"
        pixels "oooo####oooo####oooo####oooo####################################"
        pixels "ooooyyyyooooyyyyooooyyyyooooyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"
