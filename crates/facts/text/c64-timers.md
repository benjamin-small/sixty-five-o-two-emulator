# The C64's timer chips

How the two chips keep time and reach the keys, the joysticks and the plugs at the back.

Sources: Commodore's *Programmer's Reference Guide*, the data sheet of the 6526, and the memory map at
pagetable.com. Everything is in our own words.

## Timer

```fact
id: c64/timer
see: c64/dc04, c64/dc0e, c64/dc0d, idea/cycle
```

Counts down from a number to 0, says so, and starts again. Each of the two chips has two of them.

One count is usually one clock cycle, so a timer is as exact as the processor. When it gets to 0, it can
interrupt the processor, and that is how something happens 60 times a second without anyone having to
count.

16 bits go up to 65,535, which is a 15th of a second. For longer, timer B can count how often timer A
runs out. Together they get to more than an hour.

## Keyboard

```fact
id: c64/keyboard
see: c64/dc00, c64/dc01, c64/kernal-rom
```

64 keys in a grid of 8 columns and 8 rows. A key that is down joins its column to its row.

To find out which, a program pulls one column low in DC00 and reads the rows in DC01. A row that is 0 has a
key down in that column. After eight columns it has seen all the keys. The KERNAL does that 60 times a
second.

With three keys down that are corners of a rectangle, the wires also join at the fourth. Then a key
seems to be down that isn't.

RESTORE isn't in the grid. It goes straight to the processor, as an NMI. SHIFT LOCK only holds down the
left SHIFT.

## Joystick

```fact
id: c64/joystick
see: c64/dc00, c64/dc01, c64/keyboard
```

Five switches: up, down, left, right and the button. A switch that is closed reads as 0.

The one in port 2 is at DC00, and the one in port 1 is at DC01. Those are the keyboard's wires too, so
pushing a joystick can look like typing. Port 1 is the worse of the two, and most games ask for port 2.

`LDA $DC00`, then `AND #$10` and `BEQ`, jumps if the button is down.

## The clock

```fact
id: c64/clock
see: c64/dc08, c64/dc0b, c64/dc0f, c64/timer
```

Each timer chip has a clock with hours, minutes, seconds and tenths, and an alarm.

It doesn't go by the processor's clock but by the mains electricity, which swings 50 times a second in
Europe and 60 in America. So it keeps good time for days.

The digits are decimal, so 59 seconds read as `59`. A program can show them without working anything out.

To set it, a program stores the hours first, which stops the clock, and the tenths last, which starts
it. Reading works the same way: the hours hold still what is shown, until the tenths are read. In between
the clock runs on.

Few programs use it. BASIC's own `TI$` counts interrupts, and gets it wrong after a while.

## Keyboard columns, and joystick 2

```fact
id: c64/dc00
at: c64 Timer chip 1, DC00-DCFF by 10
see: c64/keyboard, c64/joystick, c64/dc01, c64/dc02
```

Storing picks which columns of keys to look at. Reading says where joystick 2 is pushed.

| Bits | Name | What it does |
|---|---|---|
| 5-7 | Columns | 0 in a bit looks at that column of keys |
| 4 | Column, or button | Reads 0 while joystick 2's button is down |
| 3 | Column, or right | Reads 0 while it is pushed right |
| 2 | Column, or left | Reads 0 while it is pushed left |
| 1 | Column, or down | Reads 0 while it is pushed down |
| 0 | Column, or up | Reads 0 while it is pushed up |

`7F` looks at the last column, and `00` at all of them at once, to find out if any key is down.

The upper two bits also pick whose paddles the sound chip looks at.

## Keyboard rows, and joystick 1

```fact
id: c64/dc01
at: c64 Timer chip 1, DC01-DCFF by 10
see: c64/keyboard, c64/joystick, c64/dc00
```

Says which rows have a key down in the columns that DC00 picked, and where joystick 1 is pushed.

| Bits | Name | What it does |
|---|---|---|
| 5-7 | Rows | Reads 0 while a key in that row is down |
| 4 | Row, or button | Reads 0 while a key there or joystick 1's button is down |
| 3 | Row, or right | Reads 0 while a key is down or joystick 1 is pushed right |
| 2 | Row, or left | Reads 0 while a key is down or it is pushed left |
| 1 | Row, or down | Reads 0 while a key is down or it is pushed down |
| 0 | Row, or up | Reads 0 while a key is down or it is pushed up |

Nothing down reads as `FF`.

A program can't tell a joystick here from a key, as both pull the same wire. It can only pick no columns
at all in DC00. What still reads 0 is the joystick.

## Which wires are outputs

```fact
id: c64/dc02
at: c64 Timer chip 1, DC02-DCFF by 10
at: c64 Timer chip 1, DC03-DCFF by 10
at: c64 Timer chip 2, DD02-DDFF by 10
at: c64 Timer chip 2, DD03-DDFF by 10
see: c64/dc00, c64/dc01, c64/dd00, c64/dd01
```

Says for each wire whether the program sets it or reads it. DC02 is for DC00, and DC03 for DC01.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Direction | 1 for a wire that the program sets, 0 for one that it reads |

DD02 and DD03 do the same for DD00 and DD01.

The KERNAL stores `FF` in DC02 and `00` in DC03, to set the keyboard's columns and read its rows. Most
programs never touch these.

## Timer A

```fact
id: c64/dc04
at: c64 Timer chip 1, DC04-DCFF by 10
at: c64 Timer chip 1, DC05-DCFF by 10
at: c64 Timer chip 2, DD04-DDFF by 10
at: c64 Timer chip 2, DD05-DDFF by 10
see: c64/timer, c64/dc0e, c64/dc0d, idea/low-byte-first
```

Reading gives timer A's count at this moment. Storing sets the number that it starts again from.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Count | Half of a number from 0 to 65,535. The first address has the lower half |

The first chip's is at DC04 and DC05, and the second's at DD04 and DD05.

A number that is stored counts from the next time that the timer runs out. If it stands still, storing
the upper half puts the number in at once.

From one 0 to the next it takes one cycle more than the number says. The KERNAL uses chip 1's to
interrupt 60 times a second.

## Timer B

```fact
id: c64/dc06
at: c64 Timer chip 1, DC06-DCFF by 10
at: c64 Timer chip 1, DC07-DCFF by 10
at: c64 Timer chip 2, DD06-DDFF by 10
at: c64 Timer chip 2, DD07-DDFF by 10
see: c64/timer, c64/dc0f, c64/dc04, c64/dc0d
```

Reading gives timer B's count at this moment. Storing sets the number that it starts again from.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Count | Half of a number from 0 to 65,535. The first address has the lower half |

The first chip's is at DC06 and DC07, and the second's at DD06 and DD07.

It works as timer A does. It can also count how often that one runs out, and then the two are one long
timer.

## The clock's tenths

```fact
id: c64/dc08
at: c64 Timer chip 1, DC08-DCFF by 10
at: c64 Timer chip 2, DD08-DDFF by 10
see: c64/clock, c64/dc09, c64/dc0b
```

Tenths of a second. Storing them starts the clock, and reading them lets what it shows go on.

| Bits | Name | What it does |
|---|---|---|
| 0-3 | Tenths | From 0 to 9 |

A program that reads the hours has to read these too, even if it has no use for them. If it doesn't, the
clock seems to stand still.

## The clock's seconds

```fact
id: c64/dc09
at: c64 Timer chip 1, DC09-DCFF by 10
at: c64 Timer chip 2, DD09-DDFF by 10
see: c64/clock, c64/dc0a, c64/dc08
```

Seconds from 0 to 59, with a decimal digit in each half of the byte.

| Bits | Name | What it does |
|---|---|---|
| 4-6 | Tens | From 0 to 5 |
| 0-3 | Ones | From 0 to 9 |

So `42` here is 42 seconds, not 66. A program that shows the time takes one half at a time and adds `30`,
which is the character 0.

## The clock's minutes

```fact
id: c64/dc0a
at: c64 Timer chip 1, DC0A-DCFF by 10
at: c64 Timer chip 2, DD0A-DDFF by 10
see: c64/clock, c64/dc0b, c64/dc09
```

Minutes from 0 to 59, with a decimal digit in each half of the byte.

| Bits | Name | What it does |
|---|---|---|
| 4-6 | Tens | From 0 to 5 |
| 0-3 | Ones | From 0 to 9 |

It goes on to the next minute when the seconds go from `59` to `00`, and never shows `60`.

## The clock's hours

```fact
id: c64/dc0b
at: c64 Timer chip 1, DC0B-DCFF by 10
at: c64 Timer chip 2, DD0B-DDFF by 10
see: c64/clock, c64/dc0a, c64/dc08
```

Hours from 1 to 12. Storing them stops the clock, and reading them holds still what it shows.

| Bits | Name | What it does |
|---|---|---|
| 7 | Afternoon | 0 for AM and 1 for PM |
| 4 | Tens | 0 or 1 |
| 0-3 | Ones | From 0 to 9 |

If it didn't hold still, a program could read 1 hour just before 2 o'clock and 0 minutes just after, and
be an hour off.

The chip has a fault. Storing 12 in the clock swaps morning and afternoon.

## Serial data

```fact
id: c64/dc0c
at: c64 Timer chip 1, DC0C-DCFF by 10
at: c64 Timer chip 2, DD0C-DDFF by 10
see: c64/dc0e, c64/dc0d, c64/dd00
```

A byte to send over a wire, or one that has come in. The chip sends its bits one after another.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Byte | What to send, or what came |

The wires go to a plug at the back, and few C64 programs use them. The disk drive isn't on these: the
KERNAL moves each of its bits by hand, in DD00.

Nothing is plugged in here, so this only keeps what is stored in it.

## Interrupts from the timer chips

```fact
id: c64/dc0d
at: c64 Timer chip 1, DC0D-DCFF by 10
at: c64 Timer chip 2, DD0D-DDFF by 10
see: c64/timer, idea/irq, idea/nmi, c64/dc04
```

Reading says what has happened, and clears it. Storing says what may interrupt the processor.

| Bits | Name | What it does |
|---|---|---|
| 7 | Interrupt, or allow | Reads 1 if the chip is asking for one. Storing 1 allows what the other bits pick, and 0 forbids it |
| 4 | Outside | A signal came from the tape recorder, or for the second chip from the plug at the back |
| 3 | Serial | A byte was sent, or has come |
| 2 | Alarm | The clock got to it |
| 1 | Timer B | It ran out |
| 0 | Timer A | It ran out |

`81` allows timer A and leaves the others as they are. `7F` forbids them all, and many games begin with
that, to be rid of the KERNAL's interrupts.

DC0D is for the first chip, whose interrupts are IRQs. DD0D is for the second, whose are NMIs.

A routine for an interrupt has to read this, or the chip goes on asking. As reading clears it all, a
program that wants to know several things has to keep what it read.

## What timer A does

```fact
id: c64/dc0e
at: c64 Timer chip 1, DC0E-DCFF by 10
at: c64 Timer chip 2, DD0E-DDFF by 10
see: c64/dc04, c64/timer, c64/clock, c64/dc0c
```

Starts and stops timer A, and says what it counts.

| Bits | Name | What it does |
|---|---|---|
| 7 | 50 a second | How often the mains electricity swings, for the clock: 1 for 50, 0 for 60 |
| 6 | Send | 1 sends the byte in the serial data register, and 0 waits for one |
| 5 | Counts | 0 for clock cycles, 1 for signals from outside |
| 4 | Load | Storing 1 starts again from its number at once. Always reads 0 |
| 3 | Once | 1 stops when it runs out, and 0 goes on for ever |
| 2 | Square | 1 swaps the wire each time it runs out, 0 only makes a short pulse |
| 1 | Show | 1 shows it on a wire, which is bit 6 of DC01 or DD01 |
| 0 | Run | 1 runs it, and 0 stops it |

`11` starts it from its number, over and over. `19` runs it once, for a single wait.

The KERNAL leaves bit 7 at 0, so in Europe the clock is slow until a program changes that.

## What timer B does

```fact
id: c64/dc0f
at: c64 Timer chip 1, DC0F-DCFF by 10
at: c64 Timer chip 2, DD0F-DDFF by 10
see: c64/dc06, c64/timer, c64/clock
```

Starts and stops timer B, and says what it counts.

| Bits | Name | What it does |
|---|---|---|
| 7 | Set alarm | 1 makes storing in the clock set its alarm, and 0 the time |
| 5-6 | Counts | 0 for clock cycles, 1 for signals from outside, 2 for each time timer A runs out, 3 for the same while a wire is high |
| 4 | Load | Storing 1 starts again from its number at once. Always reads 0 |
| 3 | Once | 1 stops when it runs out, and 0 goes on for ever |
| 2 | Square | 1 swaps the wire each time it runs out, 0 only makes a short pulse |
| 1 | Show | 1 shows it on a wire, which is bit 7 of DC01 or DD01 |
| 0 | Run | 1 runs it, and 0 stops it |

`51` has it count timer A, over and over, from its own number.

## The disk drive's wires, and what the video chip sees

```fact
id: c64/dd00
at: c64 Timer chip 2, DD00-DDFF by 10
see: c64/video-bank, c64/dc02, c64/d018
```

Picks which 16 KB of memory the video chip sees, and talks to the disk drive and the printer.

| Bits | Name | What it does |
|---|---|---|
| 7 | Data in | Reads 0 while anyone pulls the wire for data |
| 6 | Clock in | Reads 0 while anyone pulls the wire for the clock |
| 5 | Data out | 1 pulls that wire |
| 4 | Clock out | 1 pulls that wire |
| 3 | Attention | 1 tells everyone on the cable to listen |
| 2 | Spare | A wire of the plug at the back |
| 0-1 | Video memory | 3 for 0000, 2 for 4000, 1 for 8000, and 0 for C000 |

The numbers for the video chip go backward. A C64 starts with 3, the first 16 KB.

The drive sits on the same few wires as the printer, and the KERNAL sends each bit by hand. Fast loaders
use both wires for data, which is most of their secret.

A program that moves the picture changes only the lowest two bits, or it could confuse a drive.

## The plug at the back

```fact
id: c64/dd01
at: c64 Timer chip 2, DD01-DDFF by 10
see: c64/dc02, c64/dc0d
```

Eight wires that go to a plug at the back, known as the user port.

| Bits | Name | What it does |
|---|---|---|
| 0-7 | Wires | Each can be set or read, as DD03 says |

Modems and printers went here, and so did whatever people built at home. With eight wires a program can
switch lamps on, or notice a door that opens.

Nothing is plugged in here.
