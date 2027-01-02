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
| `speed under 40000`, `speed real` | That is how fast it goes, in clock cycles a second |
| `bank at 8000 = 3`, `bank at 8000 changed` | What a cartridge shows there. Bank numbers are ordinary ones |
