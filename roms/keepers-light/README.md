# Keeper's Light

It is night. You keep a lighthouse, and there are boats out there that want to come home.

![Keeper's Light being played](../../crates/roms/tests/keepers-light.png)

- **Left** and **right** turn the lamp.
- **Up** makes the beam narrow. It goes further and is brighter, but takes up to six times as much oil. **Down**
  makes it wide and short.
- A boat in the light sees where the harbor is, and sails there around the rocks. It still knows the way for a second or two
  after the light has gone.
- A boat in the dark drifts to the closest rock. The third one you lose ends the game.
- When the oil is gone, it is dark until morning.
- At dawn everyone who is still out finds home alone. What is left of the oil is worth points, and the next night has more
  boats and a stronger sea.
- **Escape** goes back to DOS.

A boat is worth 100 points, and a full tank would be worth 140. Until you press a key, the game plays itself.

It is an ordinary DOS program, [`KEEPER.EXE`](../../crates/roms/keepers-light/KEEPER.EXE), for a PC with a 286 and a VGA
card. It also runs in DOSBox. Here you can't play it live yet, as DOS programs aren't on
[the web page](https://benjamin-small.github.io/sixty-five-o-two-emulator/) so far. But `emu6502` can press keys and
take pictures:

```sh
emu6502 screen crates/roms/keepers-light/KEEPER.EXE --seconds 6 --keys "1:space,3:right" --png night.png
```

## Reading the source

It is about 2,250 lines of assembly for a 286, comments and pictures included. If you are new to DOS programs, read
[`COUNT`](../dos) first, which is much shorter. Then this order works well:

| File | What to look for |
|---|---|
| `keeper.asm` | Start to end on one page: what it needs, the main loop, and leaving |
| `machine.inc` | Taking over the timer and the keyboard, and giving them back |
| `screen.inc` | Making a picture in memory, and showing it at the right moment |
| `beam.inc` | Lighting a triangle, and asking whether a boat is in it |
| `boats.inc` | How a boat finds its way, with nothing but directions |
| `rules.inc` | What happens when, and how the game plays itself |
| `chart.inc` | The sea, from two ripples |
| `numbers.inc` | Sines, directions and chance, without any fractions |
| `pictures.inc` | The sprites, drawn as text |

## How it works

**Draw where nobody looks.** The card shows what is in memory from `A000:0000` on, a byte for each dot. Drawing straight there
would show every picture half done. So the game has two pictures of its own. The *chart* has all that stays for a
night: sea, land, rocks and words. The next picture starts as a copy of that. Boats go on top, and then the light. When it is
done, the game waits for the gap between two pictures of the card and copies it all over.

**The light only changes numbers.** A dot's byte isn't a color, but the number of one, in a list of 256 that the card
has. The game uses 32 for the map and has each twice: number 5 is grass at night, and 37 is grass in the
light. To light a dot is to add 32, whatever it is. That is one instruction, `OR`, for two dots at a time. A boat is
always drawn in its night colors, and doesn't know about the light at all.

**The sea never moves.** Its dots are drawn once, in 16 colors that repeat down each wave. Every few turns each color takes over from
its neighbor, and the waves roll. Dawn is the same trick: only the list changes, from night to day.

**Time comes from the timer.** A PC could be ten times as fast as another, so the game can't count on how long
something takes. The timer interrupts 50 times a second, and `on_timer` counts how many turns are due. A fast PC draws more pictures, and
a slow one takes several turns for each. Boats are equally fast on both.

**Leave it as you found it.** The BIOS uses the same timer to keep the time of day, at 18.2 interrupts a second. So
`on_timer` calls the BIOS's routine just as often as it expects. When the game ends, it puts back both routines, the
timer's speed and the text screen. If it didn't, the PC would jump into memory that belongs to the next program.

**No fractions.** The processor only has whole numbers. A boat's place is in 64ths of a dot, and 4000h stands for 1 when
it is about sines. `times` multiplies two such numbers, and `aim` finds out how to go somewhere at a given speed.

## Watch it

This lists what it asks of DOS and the BIOS. After the first moment that is nothing, as the game does the rest itself:

```
$ emu6502 trace crates/roms/keepers-light/KEEPER.EXE --requests --max-cycles 3000000
0752:0166  DOS 4A      change how much memory it has: at 0742, 10144 bytes  ->  done
0752:016D  DOS 48      ask for memory: 64000 bytes  ->  at 09BD
0752:0176  DOS 48      ask for memory: 64000 bytes  ->  at 195E
0752:0DE0  INT 10, 1A  which card is it?  ->  done
0752:0279  INT 10, 11  look at or change the shapes of letters  ->  done
0752:0DF3  INT 10, 0F  which mode is it?  ->  done
0752:0DFB  INT 10, 00  choose a mode: 13  ->  done
0752:001B  DOS 35      where is an interrupt's routine?: 08  ->  at F000:0008
0752:002A  DOS 35      where is an interrupt's routine?: 09  ->  at F000:0009
0752:003F  DOS 25      replace an interrupt's routine: 08  ->  done
0752:0047  DOS 25      replace an interrupt's routine: 09  ->  done
```

The linker wrote down where everything is, in [`KEEPER.MAP`](../../crates/roms/keepers-light/KEEPER.MAP). It says that `move_boat` is
at `0000:0769`, counted from where the program starts, which is `0752` here. So this stops when the first boat moves:

```
$ emu6502 debug crates/roms/keepers-light/KEEPER.EXE
> break 0769
> continue
> mem ds:si 16
```

`SI` leads to the boat. Its words are in the order of `boat` in `boats.inc`: first what it is, then where it is, across and
down, and how far it goes each turn.

## Build it

```sh
./scripts/build-dos.sh
```

Microsoft's assembler and linker from 1988 do the work, in our own emulator.
