# Design

## Context

The rules in `docs/architecture.md` shape this: a `no_std` library, open
state, and clarity before speed.

## Goals / Non-Goals

**Goals:**

- Match the real chip on every bus cycle.
- Let an app see and change anything between two cycles.
- Read well to someone learning how a processor works.

**Non-Goals:**

- Running as fast as possible.
- Modelling analog behavior. A few undocumented opcodes depend on temperature
  and chip batch; we use the constant the public test suite uses.

## Decisions

**Named stages instead of cycle numbers.** Each cycle of an instruction is a
`Stage` such as `AddressLow` or `FixPage`. A debugger can print the stage as
plain words, and the code reads as a description of the chip. The alternative,
`match (opcode, cycle)`, is a table of about 1,300 cases that explains nothing.

**Each tick is two steps: ask, then finish.** `next_access()` says which
address the processor will touch and whether it reads or writes, without
changing anything. The tick performs that access and then finishes the stage.
This gives a debugger the next bus access before it happens, and makes the RDY
line simple: while RDY is low, a read is repeated and nothing advances.

**Instructions carry no hidden state.** The instruction in progress lives in
public fields: opcode, stage, cycle, address, pointer and value. `jump_to`
drops it and starts cleanly somewhere else.

**Interrupts are sampled at the end of every cycle.** An instruction acts on
the sample taken before its last cycle. The familiar one-instruction delay
after CLI and SEI follows from this with no special case. Taken branches that
stay on their page are the one exception on the real chip, and here.

**Snapshots are clones.** A machine is plain data, so saving it is `clone()`.

**Activity recording belongs to the machine.** The processor returns what each
tick did on the bus. The machine counts it. Turning recording off costs
nothing in the processor.

**Screen and input wait for the C64.** The machine interface gains them in the
change that has a real screen to design against.

## Risks / Trade-offs

- **The public suite does not cover interrupts, RDY or reset.** These get
  hand-written cycle tests based on published descriptions of the chip.
- **The full suite is large.** CI caches it. The committed sample covers every
  opcode with a few cases each.
- **Public fields are hard to change later.** Before 1.0 we accept breaking
  changes and say so in the release notes.
