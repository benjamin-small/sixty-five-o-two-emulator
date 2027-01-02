# Finding a bug on the page

The **Inside** view of [the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/)
is a debugger. It can pause a program for a reason, show all of its code, and say
how it got where it is. **Split** has most of it too, beside a larger screen.
Both fill the window, much like debuggers that people use for real work.
It works the same on a C64 or an NES. For what only the NES has, see
[The hardware inside a cartridge](cartridges.md).

The best way to learn it is to look for something. So let's put a bug into a
game, pretend we don't know where it is, and track it down.

![Inside, paused as an alien pulls up a turnip](debugging.png)

## Find your way around

- **The strip across the top is all of memory.** Its colors say what each part holds, such
  as code, variables or the screen, and the black mark is where the processor is.
  Click it to see that place in the code.
- **Code**, in the middle, has a line for each instruction. Arrows show where a jump goes.
  Each name has a line of its own, with what uses it.
  At the end of a line is a note where something is certain: a number in decimal, what a
  variable holds, or what a branch asks.
- **Source**, beside it, is what the programmer wrote, comments and all. The two stay in
  step: choose a line in either, and the other shows the same place. In Split or a smaller
  window it has a tab beside **Code**. Only the page's own programs have source here.
- **Graph** has a tab beside **Code**, and draws one routine as blocks. See
  [how a routine branches](#see-how-a-routine-branches).
- **Routines**, on the left, are under the files they are in. The longer the bar behind one,
  the more of the time it takes. **Variables** has a tab beside it.
- **Point at a name, or choose it,** and it gets a frame everywhere it shows.
- **Under the code** is what the next instruction will do, in words, worked out by
  running it on a copy. Below that is what the last clock cycle did.
- **Registers** marks in red what changed since the last stop.
- **The line at the bottom** says why it paused, and where the picture has got to.

## Make room for what you need

Nothing has to stay where it is, in Inside or in Split.

- **Drag the line between two panes** to share the room out differently. Double-click it to put it back.
- **Double-click a pane's title to fold it.** The panes beside it get its room. Click what is left of it to
  open it again.
- **Drag a tab or a title** to put it somewhere else: among another pane's tabs, or beside, above or below any
  pane. An outline shows where it would go, and Escape stops.
- **The dots in a pane's corner** open a small menu that does all of that without a mouse. From there a pane can
  also fill the window for a while.

By keyboard, Tab to a line and move it with the arrow keys. Enter puts it back.

Your browser remembers how you left each view. **Put panes back**, at the top, starts over, and **Undo** changes
your mind. To show someone a place on the page, add `&panes=usual` to its address. They see the panes where
this guide has them, and keep their own for later.

## Put the bug in

1. Open [Turnip Patrol in Inside](https://benjamin-small.github.io/sixty-five-o-two-emulator/#view=inside&program=turnip-patrol).
   It plays by itself until you press a key. Leave it to that.
2. Under the code, in **Memory**, type `13DB` in the box and press Enter.
   The byte there is `00`.
3. Click it, type `01` and press Enter. The game pauses while you do.
4. Press **Resume**.

Now watch the aliens for a while. They land, pull up a turnip and fly off with
it. But all eight turnips are still in the ground. That's our bug.

## Is it the picture, or the game?

Perhaps the turnip is gone, and the game forgot to draw the hole. The game's
variables will tell.

1. Open **Variables**, beside **Routines**, and type `patch` in the box. This byte and the seven after it
   say which spots have a turnip.
2. Click its name to see all eight in **Memory**. Each is `01`.

They stay `01` as an alien leaves with one. So the picture is right, and the game
really does think that the turnip is there.

A name comes from the game's source. For a program of your own, type an address
in that box instead, and press Enter to add it.

## Pause where it should happen

Something should clear that byte. Let's find out what, and whether it runs.

1. In **Code**, type `take` in the box. It suggests `take_turnip`, which sounds
   right. Choose it and press Enter.
2. Click in the space to the left of that line. A red dot appears: a breakpoint.
   With a finger, choose the line and press **Pause here**.
3. Wait for an alien to land. The game pauses, and says why at the bottom:

   ```
   Paused at 13DA (take_turnip): LDA #$01
   ```

The source beside it says `now A9 01`, as memory isn't what that line made any more.
That gives our bug away, because we put it into memory by hand. Let's pretend not to have
seen it: a real one would be in the source too.

So the routine does run. The line it's paused at runs next, and hasn't yet.

## Who called it?

Open **Calls**, beside **Stack**. It reads from the latest call down:

```
take_turnip    now
pull           called take_turnip at 1176
move_raiders   called move_raider at 10EA
```

Click `pull` to read the code that made the call. It waits until an alien has
pulled for long enough, then calls `take_turnip`. Nothing wrong there. Press
**Follow** to go back to where the processor is.

## Go one step at a time

1. Press **Instruction**. `LDA #$01` puts 1 into the register A. Under the
   registers, the flag **Z** is 0. It's 1 only when a result is zero.
2. `BEQ set_spot` means "go to `set_spot` if Z is 1". Under the code, it says what
   will happen: "Z is 0, so it carries on below".
3. Press **Instruction** again. The processor does carry on, into the next routine,
   `plant_turnip`.

Gone too far? Press **Back** to undo the last instruction. Everything is as it
was before it, down to the picture. Press it now, and you are at `BEQ set_spot`
again. Then press **Instruction** to go on.

That's odd. Taking a turnip has led to planting one. And `plant_turnip` looks for
an empty spot, finds none, and gives up. That's why nothing changes.

Where should it have gone? Click the line `BEQ set_spot`. In the source, the comment beside
it says "Always": whoever wrote it meant this jump to happen every time. Now click `set_spot`
in that line. The list goes there:

```
set_spot   13EB   STA patch,Y
```

It stores A in the patch. To take a turnip away, A has to be zero. And if A were
zero, Z would be 1, and `BEQ` would come here. Both faults have the same cause:
`LDA #$01` should be `LDA #$00`.

To go back to where you were, press Escape or use the arrows beside the box.

## Fix it, and make sure

1. In **Memory**, go to `13DB` again and change it to `00`. In **Code**, the line
   now says `LDA #$00`.
2. Press **Resume**. The breakpoint is still there, so it pauses at the next
   turnip.
3. Press **Out**, which runs until this routine is finished. One of the eight
   bytes of `patch` is now `00`.
4. Click the red dot to remove it, and press **Resume**. There is a hole in the
   ground.

Now that memory is as the source made it, the mark beside that line is gone. You can read
the whole file [in the project](../roms/turnip-patrol/patch.s) too.

## See how a routine branches

A list shows code in the order it is in memory. That isn't always the order it runs in. For that, open
**Graph**, beside **Code**, or press Space on a line.

Type `move_raider` in its box. This routine moves one of the aliens that fly down at you:

![The graph of move_raider, with five questions and three ways out](graph.png)

- **Each block** always runs from its first line to its last.
- **The lines** show where the processor can go next. After a branch there are two: green with *yes* if it
  jumps, and red with *no* if it goes on to the next instruction. A line that leads back up is a loop.
- **A box with a dashed edge** is another routine. Nothing comes back from there, unlike after a call. Click it to go on.

So you can see at once what took some reading before. An alien that isn't flying is done in two blocks. For
any other the game counts down what it is doing, with a question for each: diving, pulling or climbing.

It has the same breakpoints as the code, and marks the line that runs next. Choose a line here and **Source**
shows it too. Press Space again to see it in the code. While the game runs, the graph stays at one routine, as it
would change too fast to read.

Drag the background to look around, or use **−**, **Fit** and **+** above it.

## Write down what you find

The page's own programs come with names. A file of your own is only addresses, and the way to understand it
is to give them names, one at a time, as you work out what they are for.

Choose a line and press **N** to name it, or **;** to write a comment. The pencil above the code does both, and the
one in **Memory** is for the chosen byte. On a name in **Variables** or **Routines**, the same keys work.

![A small program with names and comments of its own](names.png)

This is [`examples/note-c64.prg`](../examples/note-c64.prg), which plays a few notes and came without any names. Once D418 is
called `volume`, every instruction that uses it says so, and the breakpoints, the console and its conditions take the name too.

- **Your names count for more** than those of a program that has its own. Remove one, and the old name is back. The
  source stays as it was written, and says beside a line what you call it.
- **A line in the middle of a routine** can have a name as well. It is still part of that routine.
- **They are for that file.** Your browser keeps them and has them again the next time you open it, whatever
  it is called by then. They aren't sent anywhere.
- **All of yours**, in the same window, lists them. **Save to a file** writes them as text, to keep or to give to
  someone else, and **Open a file** adds those in one to yours. Each line has an address, a name and what it
  is, and a comment: `0813 draw_player code ; once a picture`. [`emu6502 debug --names`](cli.md#debug) reads it too.
- **In a cartridge with banks**, a name is for the bank that was there when you gave it. `3:8123` in that list, or in a file, is
  8123 in bank 3. What is always in view has no number.

## What else there is

- **What uses this?** Choose a line of code and press **X**, and **Uses** lists every
  instruction that calls, reads or writes what it names. Those that write are marked. It's a
  quick way to find out what could have changed a variable. Some code gets to memory
  through a pointer, and only running it tells where, so **Uses** can also pause when
  a variable is read or written.
- **Used here** lists the variables that the current routine names, with their values. If
  X or Y points at one byte of several, that one is marked.
- **Pause when a byte changes.** Each variable has a dot of its own, to the right.
  Click it, and the game pauses when that variable changes and says what changed
  it. It wouldn't have helped here, as nothing did.
- **Pause only sometimes.** In **Breakpoints**, a condition such as `a = 1` or
  `lives < 2` goes in "Only if". You can also wait for a byte to be read or
  written, and clear a tick to switch a breakpoint off for now.
- **Back** goes further the more you press it: to where the page opened, or about
  two minutes ago. Each key you press in a game uses up some of that. When you go
  on from an earlier moment, what came after it is forgotten.
- **Over** runs a whole routine as one step. **Run to here** goes to the line you
  chose. **Cycle** and **Frame** are the shortest and the longest steps.
- **Code** covers all of memory, from 0000 to FFFF. What isn't code is shown as
  bytes and characters. If you open a file of your own, much of it looks like
  that at first, until it runs. Green marks show what ran lately.
- **Just ran** lists the last few instructions. Click one to see it in the code.
- **Map** shows all of memory at once, a dot for each byte. **Bus** has every clock cycle, and
  **Stack** what is on the stack and where each call goes back to: `pull+B` is 11 bytes
  into `pull`, as those numbers are hexadecimal.
- **Chips** says what the video chip and the two timer chips are doing: which line
  is being drawn, how fast a timer runs, and what may interrupt the processor.
- **Sprites**, on a C64, shows each of its eight: what it looks like, where it is and what
  it touches. Choose one to see it outlined on the screen. **Line** shows what the video
  chip does on each cycle of a line, and when the processor has to wait for it.
  [Watching a sprite take its time](sprites.md) uses both.
- **Busiest first**, in **Routines**, sorts them by how much of the time they take.

## What does that mean?

Rest the pointer on an instruction, what it works on, a flag, a register, a byte of memory, a bank of a
cartridge or a name in **Chips**, **Sound**, **Tiles**, **Sprites** and **Line**, and a card says what it is for. While the game is paused, it also says what is so right now. **More** opens the rest and keeps it
open while you step, so you can watch what it describes happen.

The debugger explains itself too. Every tab, title and button has a card, and so has each word in **Source**. On a
name, such as `lives`, it says where that is and what it holds.

Many of a chip's registers can't be read back, or say something else than they were told. The card for one
says both. Try it: find a line that stores in `$D418`, or in `$2001` in a game for the NES, and point at the address.

By keyboard, press **?** on the chosen line, a flag or a register, and Escape to go back. Where nothing has a card,
**?** says what the pane is for. A line's card leads to everything else on that line, such as the names in it. On a phone or
tablet, hold a finger on something, or press **Explain** and then tap things.

**Look up**, beside **Memory**, lists everything there is a card for. Type a word, such as `pointer`, or an
address, such as `$D011`, and click what you find.

If you know all this, clear the box in **Keys**. Then only **?** and **Explain** show a card.

## Keys

These work anywhere on the page, even in the middle of a game:

| Key | What it does |
|---|---|
| Ctrl+\ | Pause or resume |
| Ctrl+' | Step over |
| Ctrl+; | Step one instruction, into routines too |
| Ctrl+, | Step back one instruction |
| Ctrl+Shift+; | Step out |

Click the code or Tab to it, and letters work too, most of them the ones that
[`emu6502 debug`](cli.md) has: **C** pauses or resumes, **S** steps, **Shift+S** steps back, **O** steps over,
**Shift+O** steps out, **T** is one clock cycle and **F** finishes the picture.
**B** adds a breakpoint or removes it, **U** runs to the chosen line, and **G**
goes to a name or address. **X** shows what uses the thing that the chosen line names, and
**Shift+X** what uses the line itself. **N** names the line, and **;** writes a comment on it. Space changes between the code and its graph. They all work in the source
and the graph too.

The arrow keys, Page Up, Page Down, Home and End choose a line. In the graph, left and right go to the block
beside, and Tab goes from block to block. Enter goes where a line points, and Escape goes back to where you were before that. Once there is nowhere left to
go back to, it follows the processor again. The **Keys** button lists them
all.

The page's [console](console.md) has the same breakpoints and steps as commands,
and so does [`emu6502 debug`](cli.md) in a terminal.
