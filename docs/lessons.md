# Writing a lesson

A lesson has someone do something to a running game, one step at a time, and knows when they have
done it. Press **Learn** on [the page](https://benjamin-small.github.io/sixty-five-o-two-emulator/)
to take one.

Lessons are Markdown files in [`crates/lessons/text`](../crates/lessons/text). To fix one, edit it
there. You need no code for that, but you do need to know what the machine does.

## One step

````markdown
## Stop it

Press **Pause**.

```step
show: run, screen
do: pause
done: paused
hint: The button is called Resume while it is paused.
```

Everything has stopped, even halfway through a picture.
````

The heading is the step's title. Under it is what to do. The block says how to know that it was
done, and what comes after the block shows once it is.

| Line | What it is for |
|---|---|
| `done:` | [A check](#checks). If there are several, all have to be true at once |
| `do:` | A [console command](console.md) that does the step. **Show me** uses it, and so do later steps to get ready, and the tests |
| `show:` | What the step is about, by [these names](#things-to-point-to). All of it comes into view, and the first is marked until the step is done |
| `hint:` | Something more, for someone who asks. They show one at a time |
| `waits: yes` | There is nothing to do in this step but let the game run |

Every step needs `do:` and `done:`, even one that `waits`, as the tests do it too. Once a step is done it stays done,
whatever happens next.

## The top of the file

````markdown
# Stop a running game

```lesson
id: stop-a-game
program: turnip-patrol
view: split
minutes: 5
```

Turnip Patrol is playing by itself.
````

| Line | What it is for |
|---|---|
| `id:` | What the page's address calls it, and the name of its file |
| `program:` | Which of our programs it is about, as in the page's address |
| `view:` | `play`, `split` or `inside` |
| `minutes:` | About how long it takes |
| `start: paused` | Leave this out if it begins running |

What follows shows with the first step, and in the list of lessons.

## The words

Only three marks mean anything:

- `**Pause**` is something on the page, by the word that the page uses. It becomes a button that
  shows where that is.
- `` `read_controls` `` is a name in the program, or an instruction such as `` `LDA #$FF` ``. A
  name becomes a button that shows it.
- `[text](../../../docs/debugging.md)` is a link, from the folder that the lesson is in.

Some advice:

- Ask for one thing in a step, and have at most eight steps.
- Say what someone will see, and why it matters. The first lesson is for people who have never
  programmed.
- Say what something is called, not where it is. People move the page's panes.
- Write names, not addresses. Addresses change when a game is built again.
- If a demo is playing, a step may find it anywhere. Use `start: paused` if that matters.

## Checks

These look at the machine, not at what someone clicked. So a key, a button and the console all
count.

| Check | True when |
|---|---|
| `lives = 9`, `x < 3`, `z = 1` | It is so. These are the words of [a breakpoint's condition](console.md), and numbers are hexadecimal. Registers and flags only count while it is paused |
| `by hand lives = 9` | The same, and a person made it so, not the program |
| `running`, `paused` | |
| `paused at take_turnip`, `paused in take_turnip` | Its first instruction runs next, or any of them does |
| `paused for cheeks` | It paused because that byte was read, written or changed |
| `waiting at take_turnip`, `not waiting at take_turnip` | There is a breakpoint there that is on, or there isn't |
| `stepped 3`, `ticked 4` | Since the step began, someone moved it on 3 times, or 4 times by one clock cycle |
| `went back` | Since the step began, someone went back |
| `speed under 40000`, `speed over 3000`, `speed real` | That is how fast it goes, in clock cycles a second |
| `bank at 8000 = 3`, `bank at 8000 changed` | What a cartridge shows there. Bank numbers are ordinary ones |

A plain check can come true by itself. The hamster in Pellet Eater soon has `cheeks = 8` without any
help, so a step that asks for that needs `by hand`.

## Things to point to

`screen`, `run`, `restart`, `back`, `cycle`, `instruction`, `over`, `out`, `frame`, `speed`, `code`,
`pause here`, `run to here`, `next`, `registers`, `memory`, `variables`, `routines`, `calls`,
`breakpoints`, `cartridge`

`run` is the button that says Pause or Resume. `next` is the pane that says what the next
instruction will do, and what the last cycle did. To add one, or a word in bold, see
[`things.ts`](../web/ui/src/lib/things.ts).

## Try it

To see your change on the page:

```sh
cd web/ui
pnpm run api     # puts the lessons in the emulator
pnpm dev
```

The address leads straight to a step: `#lesson=stop-a-game&step=3`. Then run the tests:

```sh
pnpm test lessons
```

They take every lesson, as someone would, and say what is wrong with yours:

- a name, instruction, command, link or word in bold that doesn't exist
- a step that is done before anyone does it, or isn't once its commands have run
- a step that only pressing Resume for 30 seconds would do
- a step that isn't the same each time it is set up

They can't tell whether a sentence is true, or whether the text asks for the same thing as the
`do:` lines. For that, take the lesson yourself. Each lesson also has a browser test that does what its text
says, such as [`lessons.spec.ts`](../web/ui/browser-tests/lessons.spec.ts).

For a new lesson, also add its file to `TEXTS` in
[`lesson.rs`](../crates/lessons/src/lesson.rs), in the order to take them.

## Lessons in your own app

`emu6502_lessons` reads lessons and judges steps, on any machine. An app shows the text, carries out the commands, and lets
an `Attempt` look at the machine after everything it does. [From JavaScript](../crates/wasm/README.md#lessons), that is
`computer.judge`.
