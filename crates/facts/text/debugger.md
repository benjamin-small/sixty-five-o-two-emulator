# The debugger

What the panes and buttons on the page are for, and the words that debuggers use.

Sources: the page and `emu6502 debug` themselves. The words are the usual ones, as in the manual of GDB
and in the debugger that Chrome has for web pages.

## Pause and Resume

```fact
id: debugger/run
see: debugger/instruction, debugger/breakpoint, idea/cycle
guide: debugging.md#keys
```

Stops the whole computer between two clock cycles, and lets it go on from there.

Nothing is lost while it waits. The processor, the memory, the chips and the picture all stay as they
are, however long you look. The program can't tell that there was a pause.

While it is paused you can go one step at a time, and change registers and memory. On the page, changing
one of them pauses first.

## Restart

```fact
id: debugger/restart
see: idea/reset, debugger/back
```

Switches the computer off and on, and starts the same program from the beginning.

A reset is less than that. It makes the processor start again at an address that the computer has for it, and
leaves memory as it is. The commands `reset` in the console and in `emu6502 debug` do that.

Breakpoints stay where they are.

## Back: step backwards

```fact
id: debugger/back
see: debugger/instruction, debugger/over, debugger/run
guide: debugging.md#go-one-step-at-a-time
```

Undoes the last instruction. Everything is as it was before, down to the picture.

A real computer can't do this. The emulator keeps a copy of itself from time to time, and which keys were
pressed. To go back, it takes an earlier copy and runs that up to one instruction before.

It is for when you have gone too far, or see a wrong value and want to know where it came from. When you go on
from an earlier moment, what came after it is forgotten.

There is an end to it: on the page that is about two minutes ago, or less after many key presses.

## Cycle: the smallest step

```fact
id: debugger/cycle
see: idea/cycle, debugger/bus, debugger/instruction
guide: debugging.md#keys
```

Runs one tick of the clock. In that time the processor reads or writes one byte.

Every instruction takes several, so this stops in the middle of one. It is how to see what an instruction
does on the way, such as reading its own bytes, or an address that it needs.

The video chip works through the picture at the same time, and gets a little further with each.

## Step: one instruction

```fact
id: debugger/instruction
see: debugger/over, debugger/out, debugger/back, debugger/next
guide: debugging.md#go-one-step-at-a-time
```

Runs one instruction, then waits. If that is a call, you are at the start of the routine it calls.

Other debuggers call this *step into*, as it goes into every routine. If you trust that routine, step over it
instead.

If an interrupt comes, the next step goes to the first instruction of what handles it. Step out to get back.

## Step over

```fact
id: debugger/over
see: debugger/instruction, debugger/out, jsr, idea/routine
guide: debugging.md#keys
```

Runs one instruction, but if that calls a routine, all of the routine too.

`JSR` goes to another routine. This runs until that one has come back, so you stay in the one that you are
reading. For any other instruction it is the same as a plain step.

It still pauses on the way if something else asks for that, such as a breakpoint in that routine. If the
routine never comes back, it runs on until you pause it.

## Step out

```fact
id: debugger/out
see: debugger/calls, debugger/over, rts, debugger/return
guide: debugging.md#fix-it-and-make-sure
```

Runs until the current routine has finished, and pauses where it was called from.

It is the way back after stepping into something you didn't want to read. In an interrupt, it runs until that
is over.

If nothing called this code, there is nowhere to go, and it says so. The main loop of a game is like that.

## Frame: one picture

```fact
id: debugger/frame
see: debugger/beam, debugger/cycle, c64/line, nes/pause
```

Runs until the video chip has finished the picture that it is drawing.

There are 50 pictures a second on a C64 and 60 on an NES. Most games move everything once for each, so this
goes through a game one movement at a time.

## Speed

```fact
id: debugger/speed
see: idea/cycle, debugger/run, debugger/bus
```

How fast the computer runs, from as fast as a real one down to one clock cycle a second.

Everything slows down together, so the program notices nothing. If it is slow enough, you can
see the picture being drawn from top to bottom, and read every cycle as it happens.

Sound gets lower and slower with it.

## Sound on and off

```fact
id: debugger/sound-switch
see: debugger/sound, debugger/speed
```

Whether you hear the computer. It makes no difference to the program.

It is off until you ask, as nobody wants a page that suddenly plays music. The sound chip works either way,
and the Sound pane shows what it plays even while you hear nothing.

## Explain: tap to find out

```fact
id: debugger/explain
see: debugger/look-up, debugger/keys
guide: debugging.md#what-does-that-mean
```

While it is on, tapping or clicking something explains it, and does nothing else.

What can be explained has a dashed line around it. Press the button again to go back to normal.

There are other ways. With a mouse, rest on something. With a finger, hold it there. With a keyboard,
press `?`.

## Keys

```fact
id: debugger/keys
see: debugger/instruction, debugger/explain
guide: debugging.md#keys
```

Every key that works the debugger, and whether to explain what you point at.

Those with Ctrl work anywhere, even in the middle of a game, as no game here uses them. The letters work once
you have clicked the code or its source.

## Program: what runs

```fact
id: debugger/program
see: debugger/restart, nes/cartridge, idea/code
```

The game or program in the computer now. Choose another here, or open a file of your own.

Changing programs is like taking out one cartridge and putting in another: the computer starts afresh, and a
different one takes its place if the program needs that.

Files that you open stay on your computer.

## Views: Play, Split and Inside

```fact
id: debugger/views
see: debugger/panes, debugger/code
guide: debugging.md#find-your-way-around
```

Three ways to look at the same running computer: mostly the game, half of each, or mostly the insides.

Changing views disturbs nothing. A game goes on, or stays paused at the same place.

Inside is a whole debugger. Split has most of it beside a larger screen, and Play has only what you can take in
while you play.

## Console

```fact
id: debugger/console
see: debugger/keys, debugger/name
guide: console.md#commands
```

A place to type commands that look inside the computer and change it, while it runs.

`mem d020` shows memory, `break take_turnip` adds a breakpoint, and `set a 5` changes a register. `help` lists
them all. Most are also in `emu6502 debug`, which does the same in a terminal.

In a program with names, `poke lives 9` is all it takes to cheat.

## Lesson: learn by doing

```fact
id: debugger/lesson
see: debugger/run, debugger/breakpoint, debugger/back
```

Has you do something to a running game, one step at a time, and says what happened.

It goes by what the machine does, not by what you press. So every way to do a step is as good, by mouse, by key or in
the console. Words with a line under them show where something is.

It never stops you from doing anything else. Starting a step again starts the game again too, and does the steps before
that one for you, so it always leads to the same place.

## Panes

```fact
id: debugger/panes
see: debugger/views
guide: debugging.md#make-room-for-what-you-need
```

The parts of the window. Each can be made larger, folded, or moved to where you want it.

Drag the line between two to share out the room. Drag a title or a tab to move it, and double-click one to fold
it away. The dots in the corner do the same from a menu.

Your browser remembers how you left them, and one button at the top puts them all back.

## Code: memory as instructions

```fact
id: debugger/code
see: idea/code, debugger/graph, debugger/source, debugger/note, register/pc
guide: debugging.md#find-your-way-around
```

All of memory, with the bytes that are instructions written so that people can read them.

Each line has an address, the bytes there, and the instruction that they make. The marked line runs
next. This is called a *disassembly*, as it undoes what an assembler did.

Bytes don't say whether they are code. So this follows every jump from where the program starts, and takes note
of what has run. The rest is shown as data, and some of that may turn out to be code later.

Lines beside it lead from a jump to where it goes. Where something has a name, that has a line of its own, with
what uses it. Green marks show what ran a moment ago.

## Graph: where a routine can go

```fact
id: debugger/graph
see: debugger/code, debugger/way-out, idea/routine
guide: debugging.md#see-how-a-routine-branches
```

One routine, cut into blocks of instructions that always run one after the other. Debuggers also call this a
*control flow graph*.

The lines show where the processor can go after each block. A branch has two: *yes* if it jumps, and *no* if it goes on
to the next instruction. A line that leads back up is a loop.

It shows the routine with the chosen line, or else the one that the program is paused in. While a program runs it stays
at the same one.

## Way out: on to another routine

```fact
id: debugger/way-out
see: debugger/graph, idea/routine, jmp
```

The processor can go on from here into another routine. That one has a graph of its own.

It isn't a call, as nothing comes back from there to here. When the other routine ends with `RTS`, that returns to
whatever called this one. Going on like this saves a call and a return, so it is common.

## Source: what the programmer wrote

```fact
id: debugger/source
see: debugger/code, debugger/name, debugger/directive, debugger/changed
guide: debugging.md#find-your-way-around
```

The program as someone wrote it, with names and comments, before it became bytes.

A tool called an *assembler* turned each line of it into the bytes that the processor runs. Those keep no names and no
comments. So this comes from the project's own files, and only its own programs have it.

It stays in step with the code: choose a line in one, and the other shows the same place. One line can
make several instructions, and many make nothing.

After a `;` is a comment. It is only for people.

## Name: a word for an address or a number

```fact
id: debugger/name
see: idea/variable, idea/routine, idea/address, debugger/source
```

A word that the programmer chose, such as `lives`, to use in place of an address or a number.

The processor never sees it. The assembler puts the address or the number in its place. Debuggers also call
the name of an address a *label* or a *symbol*.

In our programs' source, a name in front of a colon says where something begins, and one in front of `=` gives a
number a name. One that starts with `@` is only for nearby lines, so others can use it again.

## Your names and comments

```fact
id: debugger/notes
see: debugger/name, debugger/uses, idea/address, debugger/console
guide: debugging.md#write-down-what-you-find
```

Names that you give to addresses, and what you write about them. They show wherever the address does.

A program from a file has no names, only addresses. To find out how it works, name what you have understood:
once a routine is called `draw_player`, every `JSR` to it says so.

In a program that came with names, yours counts for more. Remove it, and the old one is back.

They belong to the file that you opened, and the program itself doesn't change. On a cartridge with banks, each is
only for the bank it was made in.

## Directive: a word to the assembler

```fact
id: debugger/directive
see: debugger/source, idea/code, debugger/name
```

A line that begins with a dot is an order to the assembler. The processor never gets to see it.

`.byte` puts bytes into the program just as they are written, for things such as pictures and texts. `.res` keeps some
bytes free for a variable. `.include` brings in another file.

`.macro` gives a name to several lines, to use them again. Unlike a routine, they are put in afresh each
time.

## Changed: no longer as it was made

```fact
id: debugger/changed
see: debugger/source, idea/code, idea/ram
guide: debugging.md#pause-where-it-should-happen
```

Memory holds something else than what this line made. It says what is there now.

Someone may have changed it by hand. A program can also do it to itself, and many C64 programs do: they
write into their own instructions, as that can be quicker than reading a variable. It is called
*self-modifying code*.

The source can't show that, so trust the bytes and not the line.

## Note: what is certain about a line

```fact
id: debugger/note
see: debugger/code, idea/hexadecimal, debugger/next
```

Something that the line doesn't say itself: a number in decimal, what a variable holds, or what a branch asks.

`if Z = 1` is when a branch jumps. Straight after a comparison it says so in words, such as `if less`. `= $04` is
what that address holds now.

While it is paused at an instruction that adds X or Y to an address, it says which byte of a list that
comes to.

## Follow

```fact
id: debugger/follow
see: debugger/code, debugger/run-to, register/pc
```

Keeps the instruction that runs next in view, wherever the program goes.

It stops when you scroll or choose a line, so that you can read in peace. Press it to get back to where the
processor is.

## Run to here

```fact
id: debugger/run-to
see: debugger/breakpoint, debugger/over, debugger/out
guide: debugging.md#keys
```

Runs until the chosen line is next, then pauses. It is a breakpoint that is used once.

It is good for getting past a loop: choose the line after it.

If the program never gets there, it runs on until you pause it. From the chosen line itself, it goes once around to it
again.

## Used here

```fact
id: debugger/used-here
see: idea/variable, debugger/uses, mode/absolute-x
guide: debugging.md#what-else-there-is
```

The variables that the current routine names, and what they hold.

It saves looking for each. A routine is often easy to follow once you see the few values that it works with.

If an instruction adds X or Y to the address of a list, the byte that X or Y leads to at this moment is marked.

## Uses: who uses this?

```fact
id: debugger/uses
see: debugger/watch, debugger/code, idea/pointer
guide: debugging.md#what-else-there-is
```

Every instruction that calls, jumps to, reads or writes one place.

If a variable has a wrong value, one of those that write it did that. This lists them without running
anything. Other debuggers call them *cross references*.

It finds what names the address. Code that gets there through a pointer names only the pointer, so it isn't
listed. To catch that, pause when the place is read or written.

## Breakpoint

```fact
id: debugger/breakpoint
see: debugger/watch, debugger/condition, debugger/run-to
guide: debugging.md#pause-where-it-should-happen
```

A place in the program where it pauses by itself, before the instruction there runs.

It answers two questions: does the program ever get here, and how are things when it does? Put one at the start of a
routine that you wonder about, and let the program run.

A filled red dot beside a line is one that always pauses. It looks different if it has a condition, or
is switched off for now.

The program can't notice it. A debugger that ran on the real computer would have to write a `BRK` over the
instruction. This one only watches where the processor is.

## Watch: pause when memory is used

```fact
id: debugger/watch
see: debugger/breakpoint, debugger/uses, idea/variable
guide: debugging.md#what-else-there-is
```

Pauses when something reads, writes or changes a byte, wherever in the program that is.

It is the quickest way to find out who spoils a variable. It says which instruction it was, and
what the byte was before.

*Written* counts every store. *Changed* leaves out those that put back the same value. It also works for several bytes in
a row, such as everything on the screen.

Many debuggers call this a *watchpoint*, or a *data breakpoint*.

## Condition: only if

```fact
id: debugger/condition
see: debugger/breakpoint, debugger/watch
guide: debugging.md#what-else-there-is
```

Lets a breakpoint pause only when something is so, such as `x = 5` or `lives < 2`.

A routine may run a hundred times before the one time that goes wrong. If you know what is special about
that, this waits for it.

On the left goes a register, a flag, an address or a name. Then `=`, `<`, `>`, or `<>` for anything but, and
then a number in hexadecimal.

## Routines

```fact
id: debugger/routines
see: idea/routine, debugger/time, debugger/calls
guide: debugging.md#find-your-way-around
```

The parts that the program is made of, by the names that the programmer gave them.

It is a good place to start with a program you don't know, as the names tell much of the story. Click one to read
it.

They are under the files that they were written in. The longer the bar behind one, the more of the time it takes.

## Share of the time

```fact
id: debugger/time
see: debugger/routines, idea/cycle
guide: debugging.md#what-else-there-is
```

How much of the last few seconds the processor spent in each routine.

If a game is slow, the longest bar is where making something quicker would help most. It only counts what is in
the routine itself, not what that calls.

In many games the longest is one that only waits for the next picture. That is time to spare.

This is called *profiling*.

## Variables

```fact
id: debugger/variables
see: idea/variable, debugger/watch, debugger/name
guide: debugging.md#is-it-the-picture-or-the-game
```

What the program keeps in memory, by name, with what each holds now.

Click a value to change it. The dot beside one makes the program pause when it changes.

If the program has no names, type an address to add it to the list. To find out what an address is
for, change it and see what happens in the game.

## Memory: the bytes themselves

```fact
id: debugger/bytes
see: idea/memory-map, idea/hexadecimal, debugger/map, debugger/code
guide: debugging.md#put-the-bug-in
```

What is in memory, byte by byte. Click one to change it.

Each line begins with the address of its first byte. The next ones follow from left to right. If there is
room, the same bytes are on the right as characters, which makes texts easy to find.

Colors show what was run, read or written a moment ago.

Debuggers call this a *hex dump*.

## Map: all of memory at once

```fact
id: debugger/map
see: idea/memory-map, debugger/colors, debugger/strip
```

A dot for each of the 65,536 bytes. A dot lights up when something uses its byte.

You can see how a program works without reading any of it: its code as a few busy lines, a copy as a
stripe that runs along, and the stack as a flicker near the top.

Click a dot to see that byte in Memory.

## Colors: run, read and written

```fact
id: debugger/colors
see: debugger/map, debugger/bytes, debugger/bus
```

Green is for bytes that ran as code, and there is a color each for those that were read and written.

They light up as it happens and then fade, as at full speed there are more than half a million a second. Where all three
come together, a program is often doing something unusual, such as changing its own code.

## The strip of memory

```fact
id: debugger/strip
see: idea/memory-map, debugger/code, debugger/map
guide: debugging.md#find-your-way-around
```

All of memory from left to right, colored by what each part holds.

The narrow mark is where the processor is, and red ones are breakpoints. Click anywhere to see that place in the
code.

Under it is what each color stands for. What is there can change, such as when a program switches a ROM off to
use the memory behind it.

## Bus: every read and write

```fact
id: debugger/bus
see: idea/cycle, debugger/cycle, idea/address
```

What the processor asked of memory and the chips, one line for each clock cycle.

The *bus* is the wires between them: sixteen for the address, eight for the byte, and one that says whether
to read or write. All that a processor ever does to the world goes over these.

The processor uses them on every cycle, even if it needs nothing. Then it reads something and forgets it.

## Stack: what has been put there

```fact
id: debugger/stack
see: memory/stack, register/sp, debugger/return, debugger/calls
guide: debugging.md#what-else-there-is
```

The bytes on the stack now, with the latest first. That one comes off next.

Where a call left the address to go back to, it says which routine that is in. Other bytes are what a
program put there to keep for a while.

If it only ever grows, something puts bytes there and never takes them off, and one day it will come round and
write over itself.

## Return address

```fact
id: debugger/return
see: jsr, rts, memory/stack, debugger/calls
check: with sp = FF: JSR $1234 gives 01FF = 03, 01FE = 02, sp = FD, pc = 1234
check: with sp = FD, 01FE = 02, 01FF = 03: RTS gives pc = 0303, sp = FF
guide: debugging.md#what-else-there-is
```

Where to go on after a routine has finished. A call leaves it on the stack, as two bytes.

What is on the stack is the address of the last byte of the `JSR`. `RTS` takes it off and adds one, and so gets to
the instruction after.

`pull+B` means 11 bytes into the routine `pull`, as the number is hexadecimal.

## Calls: the call stack

```fact
id: debugger/calls
see: idea/routine, debugger/return, debugger/out
guide: debugging.md#who-called-it
```

The routine that runs now, what called it, what called that, and so on.

Something is often wrong not in the routine where it shows, but in the one that called it. Click a line to read that
one.

An interrupt is in the list too, with where it broke in.

The usual name is *call stack*. Some debuggers call it a *backtrace*.

## Registers and flags

```fact
id: debugger/registers
see: register/a, register/pc, register/p, debugger/run
guide: debugging.md#find-your-way-around
```

All that the processor itself remembers: five registers and its flags. Click one to change it.

That is very little, so programs keep moving values between here and memory. What changed since the last stop has another
color, which shows at a glance what an instruction did.

## What happens next

```fact
id: debugger/next
see: debugger/instruction, debugger/back, debugger/bus
guide: debugging.md#find-your-way-around
```

What the next instruction will read, write and change, in words, before it does.

It isn't a guess. The emulator runs the instruction on a copy of the whole computer, and says what happened to
that.

Try to say it yourself first, then read it. It is a good way to learn what instructions do.

## Just ran

```fact
id: debugger/ran
see: debugger/calls, debugger/back, debugger/code
guide: debugging.md#what-else-there-is
```

The latest instructions, in the order they ran, with the newest at the bottom.

When it pauses somewhere surprising, this says how it got there, jumps and all. The list of calls has only the
larger steps.

Debuggers call this a *trace*.

## Chips: what the others are doing

```fact
id: debugger/chips
see: idea/chip-register, c64/video-chip, nes/video-chip, idea/irq
guide: debugging.md#what-else-there-is
```

The state of the chips beside the processor, such as which line of the picture is being drawn.

They work by themselves all the time. A program tells them what to do through their registers, and
they interrupt the processor when something has happened.

## Requests: what the program asked for

```fact
id: debugger/requests
see: debugger/breakpoint, debugger/files, debugger/calls
guide: dos.md#debug-it-on-the-web-page
```

What a DOS program has asked of DOS and the BIOS, and how each request went.

A program for a PC does little by itself. To open a file, read a key or print a line, it puts a number for that in a
register, and runs the instruction `INT`.

When a program gives up, the last requests often say why: a file that wasn't there, or memory that
it couldn't have. Each has a button to pause right before the program asks for the same again.

## Files: what the program can open

```fact
id: debugger/files
see: debugger/requests
guide: dos.md#debug-it-on-the-web-page
```

The files of the PC's disk.

They are copies: the program can read, change and delete them, and yours stay as they were. What it
made or changed stays in the page until you download it.

## Cartridge: what is in the box

```fact
id: debugger/cartridge
see: nes/cartridge, nes/board, nes/bank
guide: cartridges.md#see-it
```

The chips in this game's cartridge, and which part of each the computer can see now.

An NES game brings hardware of its own. Many games are far larger than the space for them, so their cartridge
switches parts in and out while they run. This shows that as it happens.

## Tiles: the shapes for the picture

```fact
id: debugger/tiles
see: nes/shapes, nes/background, nes/sprite
guide: cartridges.md#shapes-in-rom-or-in-memory
```

Every shape that the NES can draw with now. Its whole picture is put together from these.

Each is 8 dots wide and 8 high. A shape has no colors of its own: the picture says which to use, so one shape can
look different in two places.

With an MMC5, sprites can have other shapes than the background. Then you can switch between the two.

## Sound: what each voice plays

```fact
id: debugger/sound
see: debugger/sound-switch, c64/voice, nes/pulse
```

Each voice of the sound chip, with its note, its volume and the wave it makes.

You can silence one, or hear only that one. That is a good way to find out how a tune is made: which voice has the
melody, and which has the drums.

Below that is what the program told the chip, with the instruction that did it.

## Sprites: things that move

```fact
id: debugger/sprites
see: c64/sprite, c64/sprite-pointer, debugger/line
guide: sprites.md#look-at-it
```

Each of the C64's eight sprites: what it looks like, where it is, and what it touches.

If there are more than eight things on the screen, the program uses some of them several times in one picture. Then
each time is listed.

## Line: one line of the picture

```fact
id: debugger/line
see: c64/line, c64/bad-line, debugger/beam
guide: sprites.md#go-through-one-line
```

What the C64's video chip does in each cycle of one line, and when the processor has to wait for it.

They share the same memory, and the video chip goes first. On some lines it needs so much that the processor gets
hardly anything done. Programs that do things at an exact place in the picture have to plan for it.

## Beam: where the picture has got to

```fact
id: debugger/beam
see: c64/line, nes/pause, debugger/frame
```

The place in the picture that the video chip is drawing at this moment.

An old television draws with a beam of electrons that sweeps from left to right, line by line from
the top. The chip has to keep up with it, so it can't wait for the program.

If a program changes something in the middle of a picture, only what is below looks different. Many games use that, for
more colors, or for a part that stays still while the rest scrolls.

## Look up

```fact
id: debugger/look-up
see: debugger/explain, idea/address
guide: debugging.md#what-does-that-mean
```

A list of everything that can be explained here. Search for a word or an address.

`carry` finds what has to do with the carry flag, and `$D011` what is at that address. An address counts on the
computer that is running, as the C64 and the NES have different things there.

`emu6502 explain` has the same in a terminal.
