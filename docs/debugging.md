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
  At the end of a line is a note where something is certain: a number in decimal, what a
  variable holds, or what a branch asks.
- **Under the code** is what the next instruction will do, in words, worked out by
  running it on a copy. Below that is what the last clock cycle did.
- **Registers** marks in red what changed since the last stop.
- **The line at the bottom** says why it paused, and where the picture has got to.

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

1. In **Variables**, type `patch` in the box. This byte and the seven after it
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

Where should it have gone? Click the line `BEQ set_spot`, then click `set_spot`
in it. The list goes there:

```
set_spot   13EB   STA patch,Y
```

It stores A in the patch. To take a turnip away, A has to be zero. And if A were
zero, Z would be 1, and `BEQ` would come here. Both faults have the same cause:
`LDA #$01` should be `LDA #$00`.

The arrows beside the box go back to where you were, and forward again.

## Fix it, and make sure

1. In **Memory**, go to `13DB` again and change it to `00`. In **Code**, the line
   now says `LDA #$00`.
2. Press **Resume**. The breakpoint is still there, so it pauses at the next
   turnip.
3. Press **Out**, which runs until this routine is finished. One of the eight
   bytes of `patch` is now `00`.
4. Click the red dot to remove it, and press **Resume**. There is a hole in the
   ground.

[The game's source](../roms/turnip-patrol/patch.s) has the line as it should be,
with a note that the branch after it is always taken.

## What else there is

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
- **Busiest** shows which routines take the time.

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
goes to a name or address.

The arrow keys, Page Up, Page Down, Home and End choose a line, Enter goes where
it points, and Escape follows the processor again. The **Keys** button lists them
all.

The page's [console](console.md) has the same breakpoints and steps as commands,
and so does [`emu6502 debug`](cli.md) in a terminal.
