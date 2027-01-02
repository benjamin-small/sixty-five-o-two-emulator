# Design

## Context

The guides in `docs` are nearly lessons, and browser tests follow four of them step by step. They
show what works: one thing at a time, in our own games, by name.

They also show what doesn't. The debugging guide says `13DB`, which is right until someone rebuilds
Turnip Patrol. Its test says 13DB as well.

People can move the page's panes, fold them and change their size. So a lesson never says where
something is on the page, only what it is called.

### What was tried

Lesson 1 was written in full, and the steps and checks of the other four. A throwaway script then
played them against the real WebAssembly build. It ran the commands that a person's clicks would lead
to, and looked at the machine after every slice of 487 cycles, as the page does.

| Question | What happened |
|---|---|
| Can a step tell from the machine alone that it was done? | Yes, for all but the speed, which only the app knows. **But a plain check is often wrong.** "Put 8 in `cheeks`" was true by itself after 3.7 seconds, as the hamster had picked up 8 pellets. In the cartridge lesson, a bank was already "switched" in 6 of 6 tries, before anyone had done anything |
| Can it tell a person's change from the program's? | Yes. Only someone outside can change a byte while the clock stands still. With that rule, none of the steps came true in 30 seconds of only pressing Resume, other than those where waiting is all there is to do |
| Do lessons depend on when you start? | They did. In the cartridge lesson, the demo had moved on to another region while someone would still be reading. In 7 of 10 tries it already wanted the bank that the lesson asks for. Starting paused fixes that. Lesson 1 starts running, and worked from 10 moments |
| Do lessons survive a rebuilt game? | Yes. All five were played on older builds from the repository's history. Between those and now, up to 213 of Turnip Patrol's 295 names have moved, 127 of Pellet Eater's 237 and 134 of Deep Roots' 227. No name, command or check had to change |
| Can any step be set up again from nothing? | Yes, by doing the earlier steps again. That takes at most 12 seconds of the machine's time, and gave the same memory, processor and picture both times |
| Is the text still true? | Quoted names and instructions can be looked up in the program. The four ticks that lesson 1 describes were the same from 25 moments |
| Is there something to see? | Not always. A poke that keeps owls from catching the hamster changed nothing in 90 seconds, as the demo is good at dodging. Two others show at once, and are in the lessons below |

It didn't try the page, a phone or a person. See [Not known yet](#not-known-yet).

## Goals / Non-Goals

**Goals:**

- Someone who has never programmed finishes lesson 1.
- Someone who writes well but doesn't program can write a lesson, given an idea of what the machine
  does.
- The page can be rearranged without touching a lesson.

**Non-Goals:**

- Teaching all of the 6502. The lessons teach you to look for yourself.
- A language for scripts inside lessons. If a step needs one, the step is too clever.

## The lessons

What each step asks for, with the check it was played with:

**1. Stop a running game.** [In full below](#a-whole-lesson).

**2. Change what a game remembers.** Pellet Eater, starting paused.

| You | It knows by | You see |
|---|---|---|
| Watch `cheeks`, and resume | `paused for cheeks` | It stops as the hamster picks up a pellet, and names the instruction that added 1 |
| Put 8 in it | `by hand cheeks = 8` | A byte you typed is as good as one the game worked out |
| Stop watching, and resume | `running`, `cheeks = 0` | The hamster is stuffed, runs home, and scores 640 for pellets it never found |

**3. Make one decision.** Pellet Eater, starting paused. `bank_pellets` is what runs at the nest.

| You | It knows by | You see |
|---|---|---|
| Stop at `bank_pellets` | `paused at bank_pellets` | The hamster is home, with full cheeks |
| Run `LDX cheeks` | `stepped 1`, `paused in bank_pellets` | X is now what was in the cheeks |
| Run `BEQ` | the same | Z is off, so it doesn't branch. That is what "if" is made of |
| Go back | `went back` | The decision hasn't been made yet |
| Switch Z on, and run it again | `z = 1`, `stepped 1` | It skips everything, straight to the end |
| Resume | `paused at bank_pellets` | The hamster leaves with its cheeks still full, and comes back to try again |

**4. There and back.** Pellet Eater, starting paused.

| You | It knows by | You see |
|---|---|---|
| Stop at `check_caught` | `paused at check_caught` | Under the calls: `turn` called it |
| Step out | `paused in turn` | The main loop, a list of routines to call. Next is `JSR draw_actors` |
| Run it | `paused at draw_actors` | It went in, and left a note on the stack of where to come back to |
| Go back | `went back`, `paused in turn` | The note is gone |
| Step over | `stepped 1`, `paused in turn` | The whole routine, as one step |
| Put `60`, which is `RTS`, at the start of `draw_actors` | `by hand draw_actors = 60` | A program is bytes too |
| Resume | `running`, `not waiting at check_caught` | The animals stand still. The cheeks go on filling: the game is still there, and only the drawing is gone |

**5. Swap the world.** Deep Roots, starting paused.

| You | It knows by | You see |
|---|---|---|
| Stop at `choose_bank` | `paused at choose_bank` | The mole is about to leave the garden. A is 1, the bank with the old roots |
| Step out | `bank at 8000 changed` | Everything from 8000 is something else, after five writes to a ROM |
| Go back to before it | `went back`, `paused at choose_bank` | The garden's bank is there again |
| Put 3 in A | `by hand a = 3` | You are about to answer for the game |
| Step out | `bank at 8000 = 3` | |
| Finish pictures until one shows | `paused`, `showing = 1`, `bank at 8000 = 3` | The mole walked out of the garden into the crystal caves, where it has no business to be |

The last one was the best surprise of the experiment: one register, and it is another world.

## Decisions

### A lesson is a Markdown file

It is a title, a few words, then a heading for each step. Under the heading is what to do, then a
block that says how to know, then what to say once it is done:

~~~~markdown
## Stop it

Press **Pause**.

```step
show: run, screen
do: pause
done: paused
hint: The button is called Resume while it is paused.
```

Everything has stopped, even halfway through a picture.
~~~~

| Line | What it is for |
|---|---|
| `done` | A check. If there are several, all have to be true at once |
| `do` | A console command that does the step: for tests, for **Show me**, and for setting up later steps |
| `show` | What the step is about, by the page's names for it. All of it comes to the front of its tabs, and the first is marked until the step is done |
| `hint` | Something more, shown when asked for, one at a time |
| `waits` | `yes` if there is nothing to do but let it run |

At the top, a `lesson` block has the lesson's `id`, its `program`, the `view` to open, about how
many `minutes`, and `start: paused` if it doesn't begin running.

Two habits carry most of the meaning. **Bold** is something on the page, and the page makes it a
button that points to it. `Code` is something in the program, or an instruction, and a name there is
a button that shows it.

*Turned down:* **Svelte components**, which only we could write and only our page could show. **JSON
or TOML**, as prose in quotes is unpleasant to write and to read. **JavaScript in a lesson**, which
would have to be trusted, and couldn't run anywhere else.

### Checks look at the machine, not at clicks

Pausing with the button, a key, the console or a phone is the same to a lesson. It also means that a
new layout can't break one.

| Check | True when |
|---|---|
| `lives = 9`, `x < 3`, `z = 1` | It is so. The same words as a breakpoint's condition. Registers and flags only count while paused |
| `by hand lives = 9` | The same, and a person made it so, not the program |
| `running`, `paused` | |
| `paused at take_turnip`, `paused in take_turnip` | The first instruction of it is next, or any |
| `paused for cheeks` | It paused because that byte was read, written or changed |
| `waiting at take_turnip`, `not waiting at take_turnip` | There is a breakpoint there that is on, or there isn't |
| `stepped 3`, `ticked 4`, `went back` | Since the step began, someone moved it on 3 times, by one cycle 4 times, or back |
| `speed under 40000`, `speed over 3000`, `speed real` | The app says so |
| `bank at 8000 = 3`, `bank at 8000 changed` | What a cartridge shows there |

**`by hand`** works because the app tells the lesson about the machine after everything it runs and
every change. If a byte is different and the clock hasn't moved, somebody changed it. What is
already so when a step begins counts too, or nobody could finish it. The tests make sure that this
doesn't happen in ours.

On the page that only goes for a step that is ready. After skipping one, or in a game that has just
started again, what the step asks for may be so without anyone doing it: reading ahead to the end
would finish the lesson. There it has to stop being so first.

Once a step is done it stays done, whatever happens next.

*Turned down:* **watching the page's buttons**, as there are several ways to do everything. **Moving on by itself** when a step is done: it takes the text away while
you are reading it.

### In the library, as a crate of its own

`crates/lessons` reads lesson files, holds ours, and judges steps. It depends only on
`crates/machine`, so it knows nothing of the C64, the NES or our games. An app gives it the machine,
its debugger, whether it is running and how fast, and a way to look up names:

```rust
let lesson = Lesson::read(text)?;               // or one of Lesson::ours()
let mut attempt = Attempt::new(&lesson.steps[0].done);
attempt.look(&machine, &debugger, now, find);   // how things are as the step begins
// after everything the app does:
if attempt.look(&machine, &debugger, now, find) { /* it is done */ }
```

`find` says where a name's first and last byte are, and in which bank. That is how a step can ask for
any place inside a routine, without this crate having to know what a routine is.

Everything in `Lesson`, `Step` and `Attempt` is public. JavaScript gets all of it too.

Doing the `do` lines is left to the app, as each already has these commands: the page in its
console, the command line in `debug`. A lesson that uses one the console doesn't have fails its
test.

**The command line** doesn't get lessons now. `emu6502 debug` doesn't know the names in our own
programs yet, and the text talks about buttons. When a terminal can show a game, which the roadmap
plans, both are worth doing, and the lessons will be there.

*Turned down:* **TypeScript in the page**, which is less work now. But the page's rules for pausing
were first written there too, and had to move to the library so that the console, the command line
and other apps would agree. And **putting it in `crates/machine`**, which would make everyone who
runs a machine carry our lessons.

### Each step can be set up from nothing

Setting up a step starts the program again and does the `do` lines of the steps before it, as fast
as it can. As the emulator always does the same thing from the same start, this gives the same place
each time. It needs no saved files, and works on a rebuilt game.

That one thing answers most of what can go wrong:

| Someone | What happens |
|---|---|
| Plays, looks elsewhere, changes the view | Nothing. The lesson waits, and never locks anything |
| Breaks the program, or gets lost | **Start this step again** is always there |
| Runs another program | The lesson says so, and offers the same |
| Reloads, or opens a link someone sent | The address has the lesson and the step, and the step is set up |
| Goes to the lesson's previous step | They see its text, and the machine stays as it is. Looking is safe, and changing is deliberate |
| Presses the debugger's **Back** | Allowed. What is done stays done |
| Doesn't know what to do | Hints, one at a time. After the last, **Show me** starts the step again and does it where they can see it |
| Doesn't want to do a step | **Next** always works. The next step then says that one was skipped, and **Get it ready** does it for them |

Setting up a step loses what was running, as choosing a program does now, so the button says it
starts again. It also puts the speed back and removes breakpoints. A cartridge starts with an empty
battery, and what someone had saved in it is left alone.

*Turned down:* **saved copies of the machine** for each step. They are about 190 KB each, and all of
them would be wrong after any change to a game.

### What lessons need from the page

This is all of it. The page could do 2, 3 and 6 before, and most of 1:

| | Name | What the page does |
|---|---|---|
| 1 | **Start** | Start a bundled program again, running or paused, at real speed, with no breakpoints and an empty battery |
| 2 | **View** | Switch to a view, by name |
| 3 | **Command** | Carry out a console command, without the console being open |
| 4 | **Tell** | After each run, step and change, let the lesson look, and say whether it is running and how fast. `step 100` is a hundred steps |
| 5 | **Point** | Bring something into view and mark it, by name, or say that it isn't there |
| 6 | **Show a name** | Show a routine in the code, or a variable in memory |
| 7 | **Room** | A pane for the lesson's text, which people can move like any other, and on a phone a bar that leads back to it |
| 8 | **Address** | Keep the lesson and the step in the page's address |

The names that **Point** has to know are in `docs/lessons.md`: each button for running and stepping, and
the panes that the five lessons are about. Later lessons add `sprites`, `line`,
`sound`, `tiles` and `console`. The page keeps that list in one place, with the words it shows for
each, and a test fails if a lesson uses another. Words in bold have to be the ones that the page
shows. Buttons count too, so "Press **Pause**" fails if that button gets another name.

A lesson's text has a pane at the left: a tab in front of Routines and Variables in Inside, a column of
its own in Split, and a place after the screen and the controls on a phone. It is only there while a
lesson is open, as the source is only there for programs that have some. An arrangement that someone
made before keeps its place, and the lesson joins it.

**The mark** is a frame with a word on it, drawn over the page and not in it. So no pane cuts it off, and
nothing moves to make room for it. It lets clicks through.

**Telling the lesson** happens where the page already looks at the machine: after each slice, each
step, each change, and as it pauses or resumes. A step that takes a while counts once, at its end.
While someone looks at another bank of a cartridge, the lesson sees the one that the program chose.

### How lessons are tested

One set of tests, without a browser, takes each lesson and plays it with the page's own `Machine`
and console commands:

- Every name, quoted instruction, command, link and thing to point to exists.
- Before a step, its check isn't true yet. After its `do` lines, it is.
- Only pressing Resume for 30 seconds doesn't make it true, unless it says `waits`.
- If it starts running, all of that is so from ten different moments.
- Setting up a step twice gives the same machine.
- No lesson has more than eight steps, and none has a step with nothing to do.

`build-games.sh` rewrites the names when a game changes, so these run against the new ones at once.

A browser test then follows each lesson with a mouse, a keyboard or a finger, as the guides' tests
do now, because the text says "click" and the `do` line says `break`. Somebody who can't write that
can leave it to us.

### The guides stay, without doing the same job

A guide explains, in one long page you can read anywhere. A lesson has you do it. When both have the
same steps, the lesson keeps them, and the guide links to it. That is a few lines in the guide, and
its test goes when the lesson's comes.

In this change that is only the part of `cartridges.md` where you switch a bank in Deep Roots. The
debugging guide keeps its steps until its lesson is made. The other way round, a lesson ends with a
link to the guide that says more.

### For everyone

- **Keyboard.** Everything in a lesson is a button or a link, in reading order. No keys of its own,
  as games and the debugger have taken enough.
- **Focus** never moves by itself. Someone typing into the game goes on typing. **Next** and **Previous**
  move it to the title of the step they lead to, as those buttons are below the text.
- **Screen readers** hear that a step is done, and after **Next** they read on from its title.
- **Marks** are an outline and a word, not only a color. They don't blink or move.
- **Less motion:** things come into view without sliding.
- **A phone** shows one step at a time. Pointing at something scrolls to it, and a bar stays in view
  that leads back to the text.
- **Finished lessons** are ticked in the list. That is kept in the browser, only as the lessons'
  ids, and can be cleared. If the browser refuses, nothing else changes.

## A whole lesson

This is the file `stop-a-game.md` as it was first played. What is in `crates/lessons/text` has changed
since, to go with what the page says now.

~~~~markdown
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
hint: You can also Tab to Speed and press the left arrow key.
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
Choose that name to see it in **Code**, and put a breakpoint on its first line: click to the left
of the line, or press B. Then press **Resume**.

```step
show: code
do: break read_controls
do: continue
done: paused at read_controls
hint: A red dot beside the line means the breakpoint is there.
hint: With a finger, choose the line and press Pause here.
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

Next is `STA`, which puts what is in A somewhere else. It takes four ticks of the clock. Press
**Cycle** four times, and read what each one does in **Registers**.

```step
show: registers
do: tick 4
done: ticked 4
hint: Cycle runs one tick. Instruction would run all four at once.
```

One tick to read the instruction, two to read where the number should go, and one to put it there.
Nothing in this computer is smaller than that. Everything on the screen is made of these.

The number went to DC00. That isn't memory but a chip, with the joystick's wires on the other side.

## Go back

Went too far? Press **Back**.

```step
show: registers, code
do: back
done: went back
```

The last instruction hasn't happened any more. You can go back a long way like this, and the picture
goes back with you.

## Let it go

Remove the breakpoint, the same way you put it there. Drag **Speed** all the way to the right, and
press **Resume**.

```step
show: speed, code
do: delete read_controls
do: speed real
do: continue
done: running
done: speed real
done: not waiting at read_controls
hint: If it stops again at once, the breakpoint is still there.
```

It carries on as if nothing had happened, and as far as the game knows, nothing has.

You can now stop a computer wherever you like, and watch it do one thing. Next,
[change what a game remembers](change-what-it-remembers.md).
~~~~

## Risks / Trade-offs

- **A check that is true by accident.** It says "done" to someone who did nothing. The 30 seconds of
  only pressing Resume catch the likely ones. One that needs longer gets through, and costs a reader
  little.
- **A check that never comes true** though someone did what was asked. They still have **Next**,
  **Show me** and **Start this step again**.
- **Text that quotes the machine.** Tests find a wrong name or instruction, not a wrong sentence.
  Lessons avoid numbers that depend on when you stopped.
- **The `do` lines and the text disagree.** Only the browser tests notice, so each lesson has one.
- **Too much on the page.** Without a lesson, there is one more button at the top, and nothing else.
- **Setting up takes a moment.** Twelve seconds of the machine's time is about one on the computer
  that `docs/testing.md` measured, and could be several on an old phone. The page says that it is
  getting ready, and stays usable. Lessons keep what they need near the start.
- **Asking after every slice costs time.** The speed tests, slowed four times, have to pass with a
  lesson open.

## What building it found

- **Three columns fit in Split from 1024 pixels wide.** The code then gets more of the width while a
  lesson is open. Its list was taller than its pane on a small window, so the line that a step is about
  could be out of reach. That was so before lessons, and is fixed for every pane with a list.
- **The speed slider shrank under the mouse** as the text beside it grew, so dragging it landed
  somewhere else. The text now has a fixed width.
- **Restart counted as pausing,** as the page pauses for a moment to do it. Only a pause that someone
  can see counts now.
- **Too slow was done too.** With the slider all the way to the left, step 1 was done at 1 cycle a
  second, and then the game would have taken hours to get to where step 3 stops it. There is a lowest
  speed now, and a hint about it.
- **A card covered the way back on a phone.** When the list of lessons closes, some browsers give the
  focus back to its button, and the page took that for someone going there by keyboard.

## Not known yet

- **Whether people learn from it.** Nobody has taken one. Lesson 1 goes to a few people before the
  others are finished, and their trouble decides what changes.
- **Whether lessons 3 to 5 work on a phone,** where the code and the screen aren't in view together.
- **How BASIC lessons know what was typed.** They come later, and need two more things: a command
  that types, and a check of the text on the screen.
