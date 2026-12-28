# Design

## Context

There are no sprites yet, so everything on screen is characters: a grid of 40 by
25, each 8 pixels square, whose shapes a program can rewrite. Pellet Eater moves
its four animals by drawing each into characters of its own. That costs about
3,000 cycles an animal, and a frame has about 18,500 to spend after the video
chip takes its share. At that price a whole fleet is out of the question.

A prototype, thrown away since, tried another way on the emulator. These numbers
are from it and from Pellet Eater. "Estimated" marks the ones that aren't.

## Goals / Non-Goals

**Goals:**

- Smooth movement, 50 times a second, with never a missed frame.
- Source that teaches something Pellet Eater's doesn't.
- Fun for a few minutes, with a choice to make every few seconds.

**Non-Goals:**

- Matching any arcade game's rules or timing.
- A general game engine. The two games share a few files, not a framework.

## Decisions

**The fleet moves by changing its shapes, not by moving.** All the aliens in a row
are the same characters, repeated. Rewrite those 48 bytes with a picture two
pixels further along, and the whole row moves. Only every fourth step does a row
have to be written one character further on. In the prototype, 32 aliens took
about 3,000 cycles to move this way, and 6,800 on the fourth step. Drawing them
one by one, as Pellet Eater does its animals, would take about 96,000,
which is five frames.

**Rows take turns.** Moving all four rows at once makes every fourth step cost
twice as much as the others. If each row moves on its own turn, the cost is
spread out, about 1,700 cycles at most (estimated, a quarter of the total), and
the fleet ripples as it goes, which looks better. Later fleets speed up by
moving two rows a turn.

**Fleets are drawn as text.** Each is four lines of eight in the source, such as
`XXX..XXX`, so a new one is easy to make. There are at least four, used in turn.

**Raiders are drawn as Pellet Eater draws its animals.** When an alien leaves the
fleet, its place there goes blank and it becomes one of two raiders, each with
spare characters of its own. Two is the most there is time for. Its swoop comes
from a table of steps, which avoids multiplying.

**A few fixed places for small things.** Two peas, three drops of slime and two
falling turnips, each a row in a table that is either in use or free. That is
how many games of the time kept track of things that come and go.

**One interrupt, at the edge of the soil.** The video chip has one background color
and two shared ones. An interrupt changes all three as the beam reaches the soil,
and the main loop changes them back at the bottom. So the sky and the patch each
get a full set of colors. Pellet Eater uses no interrupts, so this is new to
anyone reading, and it can be watched on the page's stack and bus panels. In the
prototype the change came slightly late and left a notch at the left edge. The
real one will make it during the border of the line before.

**Hits are worked out, not looked up.** Each pea is compared with where the fleet
is, which gives the row and column it is in with two subtractions and a table.
Reading the screen instead would be shorter, but wrong wherever a pea shares a
character with something else.

**Joystick 1 is ruled out first.** On a C64 it shares wires with the keyboard, so
it can look like keys being pressed. The game reads the keys with none selected
first, and ignores the keyboard while anything shows. Pellet Eater lacks this
and has the bug. Fixing it there is a separate change.

**Chance is repeatable.** The game uses its own random numbers, started the same
way each time, so the same input gives the same game.

**The demo plays honestly.** It uses the same controls as a person: go for a falling
turnip first, then a raider, then whatever is above, and step aside for slime.

**Shared pieces.** `roms/shared` holds the hardware names, the letters and digits,
and the picture-drawing macros. The alternative, a second copy, would drift. The
move is safe to make because CI already checks that Pellet Eater's file matches
its source byte for byte. The rest of each game stays in its own folder, to be
read on its own.

**Suggestions belong to the program.** Each bundled program lists a few console
commands worth trying, and the page shows those. The alternative, a list in the
page, would be forgotten when a third program arrives.

**Checked as Pellet Eater is.** Scripted games test each rule, the demo's picture
after a minute is compared with VICE's, and CI rebuilds the file from its source.
A new test plays ten minutes of the demo and checks that no turn runs past its
frame. The game keeps the names `turn` and `show_actors` for the same places in
its loop, as the VICE script stops there.

## Time in a frame

The worst turn, out of about 18,500 cycles:

| Work | Cycles | From |
|---|---|---|
| Move one row of the fleet | 1,700 | Prototype, divided by four |
| Two raiders, drawn and shown | 8,600 | Pellet Eater, half its four animals at their dearest |
| The mole, always level with the characters | 1,000 | Estimated |
| Seven small things | 3,500 | Estimated |
| Rules, controls and score | 1,500 | Estimated |
| **Total** | **16,300** | |

That leaves about a tenth, and moving two rows a turn would use most of it. If
the real numbers are worse, the first thing to give is the number of slime drops,
then having the second raider wait for the first.

## Risks / Trade-offs

- **The budget is tight and half estimated.** So the first task builds the worst
  case, with everything on screen at once, and measures it before any rules are
  written.
- **It may be too easy, too hard, or dull.** Tests can't tell. The numbers that set
  the difficulty sit together in one table, and a person has to play it.
- **It could still look like Space Invaders.** The last task compares them side by
  side, as we did for the maze game.
- **No sound.** A shooter misses it more than a maze game does. Milestone 5 can add
  it to both.
- **"Turnip Patrol" might be taken.** One web search found no game by that name.
  That isn't a trademark search.
