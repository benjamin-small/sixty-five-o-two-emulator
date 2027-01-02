# Stop a running game

```lesson
id: stop-a-game
program: turnip-patrol
view: split
minutes: 5
```

Turnip Patrol is playing by itself. It looks smooth, but it is one small step after another, close
to a million of them a second. Here you slow it down until you can see one.

You don't need to know anything about programming, and you can't break anything.

## Slow it down

A Commodore 64 has a clock that ticks 985,248 times a second, and does one small thing on each
tick. Drag **Speed** to the left, until it says about 20,000 cycles a second. A cycle is one tick.

```step
show: speed, screen
do: speed 20000
done: running
done: speed under 40000
done: speed over 3000
hint: If it says less than 3,000, it is too slow for the rest of the lesson. Drag it back to the right a little.
hint: You can also Tab to **Speed** and press the left arrow key.
```

Now you can see the picture being drawn, from the top down, about once a second. A real C64 does
that 50 times a second, and each time the game moves everything a little.

## Stop it

Press **Pause**.

```step
show: run, screen
do: pause
done: paused
```

Everything has stopped, even halfway through a picture. The aliens aren't waiting for you. For
them, no time passes at all.

## Stop it somewhere

You stopped it at some moment, and nobody can say which. A program is a list of instructions, so
let's stop at one that we choose.

50 times a second, the game looks at the joystick. The part that does it is called `read_controls`.
Choose that name to see its first line in **Code**, and press **Pause here**. Then press **Resume**.

```step
show: code
do: break read_controls
do: continue
done: paused at read_controls
hint: A red dot beside the line means that it will stop there. That is called a breakpoint.
hint: If the game runs on without stopping, choose `read_controls` here again, then press **Pause here** once.
```

There it is. The marked line, `LDA #$FF`, runs next, and hasn't yet.

## Run one instruction

The processor has three places of its own for numbers, called A, X and Y. `LDA #$FF` means "put FF
in A". FF is how programmers write 255, the biggest number that fits.

Keep an eye on A in **Registers**, and press **Instruction**.

```step
show: registers, code
do: step
done: stepped 1
done: a = ff
```

A is now FF. That was one instruction, and the game needs thousands for each picture.

## Smaller still

Next is `STA $DC00`, which puts what is in A somewhere else. It takes four ticks of the clock. Press
**Cycle** four times, and each time read what it says after **Last cycle**.

```step
show: next
do: tick 4
done: ticked 4
hint: **Cycle** runs one tick. **Instruction** would run all four at once.
```

One tick to read the instruction, two to read where the number should go, and one to put it there.
Nothing in this computer is smaller than that. Everything on the screen is made of these.

The number went to DC00. That isn't memory but a chip, with the joystick's wires on the other side.

## Go back

Went too far? Press **Back**.

```step
show: back, code
do: back
done: went back
```

The last instruction hasn't happened any more. You can go back a long way like this, and the picture
goes back with you.

## Let it go

Choose `read_controls` and press **Pause here** again, so that it no longer stops there. Drag
**Speed** all the way to the right, and press **Resume**.

```step
show: code, speed
do: delete read_controls
do: speed real
do: continue
done: running
done: speed real
done: not waiting at read_controls
hint: If it stops again at once, the red dot is still there.
```

It carries on as if nothing had happened, and as far as the game knows, nothing has.

You can now stop a computer wherever you like, and watch it do one thing. To see what that is good
for, [find a bug in this game](../../../docs/debugging.md).
