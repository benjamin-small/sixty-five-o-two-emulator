# Turnip Patrol

An original game by the authors of this repository, under its MIT license. The
source is in [`roms/turnip-patrol`](../../../roms/turnip-patrol).

`turnip-patrol.prg` is an ordinary C64 program. `turnip-patrol.labels` lists the
address and name of each of its routines and variables. After the name comes
`code`, or how many bytes a variable or table has. Don't edit either:
`./scripts/build-games.sh` makes them from the source, and CI checks that they
match it.
