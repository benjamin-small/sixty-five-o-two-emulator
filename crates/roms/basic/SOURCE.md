# BASIC

Adapted from Microsoft's BASIC-M6502, version 1.1 of 1978, taken from
<https://github.com/microsoft/BASIC-M6502> at commit
`7460af2c03ae19c0e60ff327489229d2005b9357`. It is Copyright (c) Microsoft
Corporation, under the MIT license in `LICENSE`. Our changes are under the same
license.

The source is in [`roms/basic`](../../../roms/basic), whose README lists what we
changed. Microsoft didn't make this version and doesn't endorse it.

`basic.prg` is an ordinary C64 program. `basic.labels` lists the
address and name of each of its routines and variables. After the name comes
`code`, or how many bytes a variable or table has. Don't edit either:
`./scripts/build-games.sh` makes them from the source, and CI checks that they
match it.
