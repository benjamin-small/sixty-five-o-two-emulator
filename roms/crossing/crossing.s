# CROSSING: goes from real mode to protected mode and back, and prints each step.
#
# A processor from 1985 starts as one from 1978: programs use 16 bits at a time, and only the
# first 1 MB of memory. That is real mode. DOS and the BIOS work nowhere else. In protected mode
# a program has 32 bits and all of the memory, but no DOS.
#
# Games wanted both. So they went back to real mode whenever they needed DOS, many times a second.
# A "DOS extender" did that for them, such as DOS/4GW. This program has a tiny one of its own.
#
# README.md, beside this file, goes through it.

.intel_syntax noprefix
.text
.org 0x100                      # DOS's notes about the program come first

# Selectors. In protected mode, a segment register doesn't say where a segment is. It says which
# entry of a table does. Each entry takes eight bytes, so these are their places in it.
.set CODE, 0x08                 # this program, as 32-bit code
.set DATA, 0x10                 # this program, as data
.set FLAT, 0x18                 # all of memory, from 0 to 4 GB
.set CODE_16, 0x20              # this program once more, as real mode sees it
.set DATA_16, 0x28

# CALL, leaving an address of four bytes, also from 16-bit code. 32-bit code does that by itself.
# So a routine here can be called in one mode and return in the other.
.macro call_wide routine
    .att_syntax
    calll \routine
    .intel_syntax noprefix
.endm

.code16
start:
    # 1. Real mode. Ask the BIOS how much memory there is that we can't reach from here.
    mov ah, 0x88
    int 0x15
    mov di, offset kilobytes_end
    call_wide write_number
    mov dx, offset first
    mov ah, 9
    int 0x21

    # 2. Get ready, and cross.
    call_wide fill_in_table
    in al, 0x92                 # Address line 20 is off, as on the first PCs. Without it, every
    or al, 2                    # second megabyte would be the one below it.
    out 0x92, al
    in al, 0x21                 # Hold off every chip but the timer. In protected mode they need
    push ax                     # routines of ours, and we have no others.
    mov al, 0xFE
    out 0x21, al
    lgdt [table_place]
    call_wide to_protected
.code32

    # These are 32-bit instructions. Write far above 1 MB, and read it again.
    mov eax, [word_to_keep]
    mov fs:[0x200000], eax
    xor eax, eax
    mov eax, fs:[0x200000]
    mov [word_from_above], eax
    mov edx, offset second
    mov ah, 9
    int 0x21                    # This goes to ask_dos, below.

    # 3. Wait for the timer. Each time it ticks, the processor calls timer, below.
    sti
wait_for_timer:
    hlt
    cmp dword ptr [ticks], 3
    jb wait_for_timer
    cli
    mov al, [ticks]
    add al, '0'
    mov [ticks_digit], al
    mov edx, offset third
    mov ah, 9
    int 0x21

    # 4. Go back for good.
    call to_real
.code16
    pop ax
    out 0x21, al                # All chips again.
    mov dx, offset fourth
    mov ah, 9
    int 0x21
    mov ax, 0x4C00              # The end.
    int 0x21

# Cross to protected mode, and return there. Its caller goes on in 32-bit code. Changes AX.
to_protected:
    cli                         # No interrupts on the way, as their table changes too.
    lidt [gates_place]
    mov eax, cr0
    or al, 1                    # This bit is the switch.
    mov cr0, eax
    .byte 0xEA                  # JMP CODE:in_protected. This gives CS its entry in the table,
    .word in_protected          # and that one says: 32-bit code.
    .word CODE
.code32
in_protected:
    mov ax, DATA                # The other segment registers still have what real mode gave them.
    mov ds, ax
    mov es, ax
    mov ss, ax                  # It is the same memory, so the stack is still there.
    mov ax, FLAT
    mov fs, ax
    movzx esp, sp
    ret

# Cross to real mode, and return there. Its caller goes on in 16-bit code. Changes AX.
to_real:
    cli
    .byte 0xEA                  # JMP CODE_16:leaving. Real mode is 16-bit code, and has to begin
    .long leaving               # in a segment that is too.
    .word CODE_16
.code16
leaving:
    mov ax, DATA_16             # Segments of 64 KB, which is what real mode counts on.
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov fs, ax
    mov eax, cr0
    and al, 0xFE
    mov cr0, eax
    .byte 0xEA                  # JMP to in_real, with a segment that means its address again.
    .word in_real
real_segment:
    .word 0                     # fill_in_table puts ours here.
in_real:
    mov ax, cs
    mov ds, ax
    mov es, ax
    mov ss, ax
    lidt [real_gates_place]
    data32 ret                  # 16-bit code would take only two of the four bytes.

# The extender. In protected mode, INT 21h comes here. DOS can't do it from there, so go to real
# mode, ask the same again, and come back with the answer.
.code32
ask_dos:
    mov byte ptr [number + 1], 0x21
    call do_in_real_mode
    iretd

# The timer comes here. Count, and let the BIOS have it too, or DOS's clock would stop.
timer:
    inc dword ptr [ticks]
    mov byte ptr [number + 1], 8
    call do_in_real_mode
    iretd

# Do an interrupt in real mode, with the registers as they are now.
do_in_real_mode:
    pushad
    call to_real
.code16
    popad
number:
    int 0                       # Our callers write its number over the 0.
    pushad
    call_wide to_protected
.code32
    popad
    ret

# Real mode says where a segment is, in steps of 16 bytes. The table needs its address. It is
# only known now, as DOS puts a program wherever there is room.
.code16
fill_in_table:
    mov [real_segment], cs
    xor eax, eax
    mov ax, cs
    shl eax, 4
    or [table + CODE + 2], eax
    or [table + DATA + 2], eax
    or [table + CODE_16 + 2], eax
    or [table + DATA_16 + 2], eax
    add [table_place + 2], eax
    add [gates_place + 2], eax
    data32 ret

# Write AX in decimal digits. The last one goes in front of DI.
write_number:
    mov bx, 10
next_digit:
    xor dx, dx
    div bx
    add dl, '0'
    dec di
    mov [di], dl
    test ax, ax
    jnz next_digit
    data32 ret

# The table of segments, or GDT. Each entry has its size, where it starts, who may use it and
# whether it is for 32 bits, in pieces, as the chip before this one had only some of them.
.balign 8, 0
table:
    .quad 0                     # A selector of 0 means none.
    .quad 0x00409A000000FFFF    # CODE: 64 KB, 32-bit
    .quad 0x004092000000FFFF    # DATA: the same, to read and write
    .quad 0x00CF92000000FFFF    # FLAT: starts at 0, and is 4 GB large
    .quad 0x00009A000000FFFF    # CODE_16: 64 KB, 16-bit
    .quad 0x000092000000FFFF    # DATA_16
table_place:
    .word table_place - table - 1
    .long table

# Where interrupts lead in protected mode, or IDT. Without an entry, one would be an error.
.balign 8, 0
gates:
    .fill 8, 8, 0
    .word timer, CODE, 0x8E00, 0         # 08h
    .fill 0x18, 8, 0
    .word ask_dos, CODE, 0x8E00, 0       # 21h
gates_place:
    .word gates_place - gates - 1
    .long gates
real_gates_place:               # And in real mode: 256 addresses, from 0 on.
    .word 0x3FF
    .long 0

ticks:
    .long 0
word_to_keep:
    .ascii "here"

first:
    .ascii "1. Real mode. There are "
kilobytes:
    .ascii "     "
kilobytes_end:
    .ascii " KB above 1 MB, out of reach.\r\n$"
second:
    .ascii "2. Protected mode. Something was written at 200000, and is still "
word_from_above:
    .ascii "....\r\n$"
third:
    .ascii "3. The timer ticked "
ticks_digit:
    .ascii "0 times, and a 32-bit routine counted.\r\n$"
fourth:
    .ascii "4. Real mode again, where DOS is at home.\r\n$"
