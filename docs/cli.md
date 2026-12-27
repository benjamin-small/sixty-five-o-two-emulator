# The `emu6502` command

```sh
cargo install --path crates/cli     # or put `cargo run -p emu6502-cli --` in place of emu6502
emu6502 run examples/fibonacci.prg
```

Addresses are hexadecimal; `0600`, `$0600` and `0x0600` all mean the same. In
most shells, quote the `$` form: `'$0600'`.

A `.prg` file says where to load itself in its first two bytes. Any other file
is treated as raw bytes and loads at `$0600` unless you pass `--load`. Programs
start where they were loaded unless you pass `--start`.

## run

Runs a program and says why it stopped.

```
$ emu6502 run examples/fibonacci.prg
Stopped at $061B after 277 cycles: reached BRK.
A=E9 X=0C Y=00 SP=FF ----ZC
```

The last column shows the flags that are set, in the order N V D I Z C.

| Option | Meaning |
|---|---|
| `--until <address>` | Stop before running the instruction there |
| `--max-cycles <count>` | Stop after this many clock cycles, even partway through an instruction. Default: 100 million |
| `--run-brk` | Run BRK instructions instead of stopping at them |
| `--json` | Print one JSON object |

## trace

Prints each instruction with the registers as they were before it ran. With
`--cycles`, prints every clock cycle and what the processor was doing in it.
Takes the same options as `run`.

```
$ emu6502 trace --cycles examples/fibonacci.prg
       0  0600 = A9  read   fetch opcode
       1  0601 = 00  read   read value
```

## disasm

Lists a file as assembly. Undocumented opcodes are marked `*`.

## debug

A prompt for stepping through a program and changing it as it runs. Type `help`
there for the commands. This stops in a loop, changes a register, and looks at
the result:

```
> break 0616
> continue
> set a ff
> step
> mem 0200 14
```

It also reads commands from a pipe.

## JSON

For scripts and coding agents. All numbers are plain decimal integers.

`run --json` prints one object:

| Field | Meaning |
|---|---|
| `stop` | `brk`, `jammed`, `endless_loop`, `address` or `cycle_limit` |
| `cycles` | Clock cycles run |
| `registers` | `a`, `x`, `y`, `sp`, `pc`, and `flags` |
| `registers.flags` | `negative`, `overflow`, `decimal`, `interrupt_disable`, `zero`, `carry`, each true or false |

`disasm --json` prints one object per line: `address`, `bytes`, `text` and
`undocumented`. `trace --json` adds `cycle` and `registers` to each. If the file
ends partway through an instruction, `disasm` shows the leftover bytes as
`.byte`.

`trace --cycles --json` prints one object per line: `cycle`, `address`,
`value`, `write` and `stage`. The wording of `stage` may change between
versions.

Problems go to standard error, with a non-zero exit code.
