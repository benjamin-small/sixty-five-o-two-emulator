# Roadmap

The goal: open a web page, land on a game already running on an emulated
Commodore 64, and slow it down until you are watching single clock ticks.

Each milestone is one or more [OpenSpec](../openspec) changes, proposed and
approved before they are built.

| # | Result | State |
|---|---|---|
| 0 | Public repository with specs, docs and CI | Done |
| 1 | Cycle-accurate CPU, disassembler, flat-RAM machine, command line tool | Done |
| 2 | Playable C64 core: character graphics, keyboard and joystick, timers, and our own maze game, Pellet Eater | Built; needs people to play it |
| 3 | Web page with three switchable views (Play, Split, Inside), Pellet Eater, and loading your own file | Built, with a [console](console.md) |
| 4 | Our own alien shooter, Turnip Patrol, and BASIC. Then the public beta | Built: Turnip Patrol needs people to play it, and [BASIC](basic.md) people to type at it on phones |
| 5 | Fuller C64: sprites, bitmap graphics, scrolling, sound | Bitmap graphics, scrolling tricks and sprites are built, with [panels that show them at work](sprites.md) and a small program of our own that uses them, [Koi Pond](../roms/koi-pond). People need to try it, and C64 programs of their own. Programs also play sound now, with [a panel that shows how](sound-c64.md), and so do all three of our own. They have been listened to on a computer, but not on a real phone |
| 6 | Interactive play in a terminal; Mac and Windows window apps | Planned |
| – | The Nintendo Entertainment System, with the hardware in its cartridges shown at work, and two games and a picture of our own | Built: [Deep Roots](../roms/deep-roots) and [Night Train](../roms/night-train) need people to play them, [Stained Glass](../roms/stained-glass) people to look at it, and all of them a real NES. It plays sound, on the page and with `emu6502 sound`; our own games have tunes and effects, which a person has to listen to. A [Sound panel](sound.md) shows the chip at work |
| – | A full debugger in Split and Inside | Built: breakpoints, steps by routine and backwards, all of memory as code, variables by name, source beside the code, a graph of how a routine branches, names and comments of your own, panes that move, and explanations of whatever you point at |
| – | Guided lessons on the page | The [first](lessons.md) is built: stopping a running game. People who are new to this need to take it. Four more are planned: memory, decisions, routines, and a cartridge |
| – | A PC that runs and debugs DOS programs, up to large games from 1995 | The first of [five parts](dos.md) is built: programs that print text. Of the second, the screen, keyboard and timer are built, and so is a [game of our own](../roms/keepers-light). They run on the web page too, with your own programs and files. So does the page's debugger. People need to play and debug there, on phones as well. 32-bit programs run with `emu6502`, the free episode of *DOOM* among them, and come to the page next. Then come the sound and graphics of large games, and help with finding your way in one |

Later: an assembler in the page, disk
images, more kinds of NES cartridge, and other 6502 machines.

## What we can bundle

This repository is public, so everything in it must be legal to publish.

- **Commodore's ROMs are still copyrighted** and never go in this repository.
  People can load their own copies, which stay on their computer. The same goes for
  anyone else's NES or DOS games. The NES needs no ROM of its own.
- **System ROM and font:** the [MEGA65 Open ROMs](https://github.com/MEGA65/open-roms)
  (LGPL), unmodified, with their license and source commit, in
  [`crates/roms/open-roms`](../crates/roms/open-roms).
- **BASIC:** Microsoft's [BASIC-M6502](https://github.com/microsoft/BASIC-M6502)
  (MIT), adapted to run here. The Open ROMs system ROM only works with its own
  BASIC ROM, so this one loads into memory as an ordinary program. Its source is
  in [`roms/basic`](../roms/basic).
- **DOS programs:** five of Microsoft's own tools, from its [MS-DOS](https://github.com/microsoft/MS-DOS)
  repository (MIT), unmodified, in [`crates/roms/ms-dos`](../crates/roms/ms-dos). DOS itself and the BIOS are
  ours, so the PC needs no copy of either. Its letters are from [Unscii](http://viznut.fi/unscii/) (public domain).
- **Games:** our own code, mazes, characters and names. Games inspired by
  famous ones must not copy how they look.
