; The chip in this cartridge is Nintendo's MMC5. These are the registers that the program uses,
; which is about half of them.

; Its banks
PROGRAM_SIZE  = $5100           ; 3 is banks of 8 KB
SHAPES_SIZE   = $5101           ; 1 is banks of 4 KB
GLASS_BANK    = $5123           ; Which bank the background sees, without the chip's help
HIGHER_BANKS  = $5130           ; Two more bits for that, for cartridges larger than this

; Its memory, 1 KB. That is as much as a screen needs.
MEMORY_USE    = $5104
SCREENS       = $5105           ; 0 shows the console's first screen everywhere
CHIP_MEMORY   = $5C00

; What MEMORY_USE can be
NO_HELP       = 0
HELP          = 1               ; Take the colors and the bank of each tile from that memory
FILLING       = 2               ; It is for the program. Otherwise it can only be changed while
                                ; a picture is being drawn

; The split: a second picture beside the first. It is always taken from that memory.
SPLIT         = $5200
SPLIT_LINE    = $5201           ; The line of it that is at the top of the screen
SPLIT_BANK    = $5202
SPLIT_FROM    = %11000000       ; Add a column. The split goes from there to the right edge

; Its line counter
LAST_LINE     = $5203           ; Interrupt when this line begins. 0 is never
LINE_STATUS   = $5204           ; Write %10000000 to allow that. Reading it answers one

; Its two pulses, like the first two voices of the console
CHIP_PULSES   = $5000
CHIP_PULSES_ON = $5015
