# Design

## Context

There are no sprites yet, so everything on screen is characters: a grid of 40 by
25, each 8 pixels square, whose shapes a program can rewrite. Pellet Eater moves
its four animals by drawing each into characters of its own. That costs about
3,000 cycles an animal, and a frame has about 18,500 to spend after the video
chip takes its share. At that price a whole fleet is out of the question.

A prototype, thrown away since, tried another way on the emulator. The numbers in
"Time in a frame" are from the finished game.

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
spread out, about 2,100 cycles at most, and
the fleet ripples as it goes, which looks better. The last few aliens of a fleet
speed up by moving two rows a turn.

**Fleets are drawn as text.** Each is four lines of eight in the source, such as
`XXX..XXX`, so a new one is easy to make. There are at least four, used in turn.

**Two screens, one showing and one being drawn.** The first build drew on the
screen in view, as Pellet Eater does, and had to finish the visible part before
the beam came round. There was too much to draw. The video chip can switch
between two screens with one write, so the game draws on the hidden one and swaps
them below the picture. Whatever changes has to be drawn twice, once on each, and
a count beside each row and turnip says how many screens are still wrong.

**A row of the screen keeps one color.** The colors are shared by both screens, so
they can't be drawn out of sight. Each row therefore has a color that only changes
when the fleet sinks, and a raider takes the color of the row it is crossing:
green in open sky.

**Raiders are drawn as Pellet Eater draws its animals.** When an alien leaves the
fleet, its place there goes blank and it becomes one of two raiders, each with
spare characters of its own. Two is the most there is time for, so a raider also
isn't launched while the turnip of the one before it is falling. Its swoop comes
from a table of steps, which avoids multiplying.

**A few fixed places for small things.** Two peas, three drops of slime and two
falling turnips, each a row in a table that is either in use or free. That is
how many games of the time kept track of things that come and go.

**Turnips tumble.** One that fell straight down landed on whoever shot it from
below, so the demo caught every one without trying. Now it drifts to one side, and
the player has to run for it.

**One interrupt, at the edge of the soil.** The video chip has one background color
and two shared ones. An interrupt changes two of them as the beam reaches the soil,
and the main loop changes them back at the bottom. So the sky and the patch each
get colors of their own. White stays, as both need it. Pellet Eater uses no interrupts, so this is new to
anyone reading, and it can be watched on the page's stack and bus panels. In the
prototype the change came slightly late and left a notch at the left edge. The
real one makes it during the border of the line before.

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
frame. The VICE script stops each game in its main loop, `turn`, at the routine
that shows a turn's picture, and is told that routine's name.

## Time in a frame

A frame is 19,656 cycles, less about 1,100 that the video chip takes. The busiest
turn has a full fleet sinking, two raiders with turnips crossing it, two peas and
three drops of slime. Measured from when the beam leaves the picture, with the
video chip's share included wherever it fell:

| Work | Cycles | Expected |
|---|---|---|
| Swap the screens, and draw the fleet's shapes and colors | 1,520 | |
| Controls | 180 | |
| Rules | 1,640 | 1,500 |
| Put back what was behind everything | 1,000 | |
| Move one row of the fleet | 2,120 | 1,700 |
| The patch | 120 | |
| The mole | 1,330 | 1,000 |
| Two raiders | 7,890 | 8,600 |
| Small things | 2,830 | 3,500 |
| **Total** | **18,620** | **16,300** |

So about a twentieth is left. It took 22,100 at first. Shorter pictures for the
aliens, loops written out in full and the limit on falling turnips brought it
down. In ten minutes of the demo, the longest turn used about four fifths of a
frame.

## Risks / Trade-offs

- **The budget is tight.** A test sets up the busiest turn and fails if a change
  makes it too long.
- **It may be too easy, too hard, or dull.** Tests can't tell. The numbers that set
  the difficulty sit together in one table, and a person has to play it.
- **It could still look like Space Invaders.** Side by side, its four aliens share
  no shape with that game's three: a saucer on legs, a blob with a visor, a bat and
  a toad. There are no shields, and nothing crosses the top for bonus points. Stealing from the ground
  and catching what falls is an idea older games have had too, such as Defender.
- **No sound.** A shooter misses it more than a maze game does. Milestone 5 can add
  it to both.
- **"Turnip Patrol" might be taken.** One web search found no game by that name.
  That isn't a trademark search.
