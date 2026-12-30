# Design

## Context

`web/ui/src/lib/views.ts` holds each view as a tree of rows, columns and cards, and a card shows one
panel or several in tabs. `redesign-debugger` left dragging for later, and has two parts still to come: a
graph beside the code, and names of your own. Guided lessons are being planned too. All of them
need to know where a panel is.

A prototype on the branch `feat/movable-panels` does everything below. Its last section says what it lacks.

## Goals / Non-Goals

**Goals:**

- Someone can make room for what they are working on, in one or two moves.
- Everything that a mouse can do, the keyboard can too.
- It is always clear how to get back.

**Non-Goals:**

- Closing a pane. A folded one takes 30 pixels, and a jump such as "show this byte" always has
  somewhere to go.
- Panes in windows of their own, and several named arrangements.
- Changing anything while the page is one column.

## Decisions

### No library

The page is already made with Svelte 5, so a "UI library" here means one with ready-made panes.
These were looked up on npm and GitHub on 30 December 2026. "Added" is JavaScript, compressed, measured by building a small page with
and without it. The page's own script is 110 KB. All of them have the MIT license.

| Library | Svelte 5 | Last release | Added | What it does for us |
|---|---|---|---|---|
| paneforge 1.0.2 | yes | August 2025, and no changes since | 14 KB | Boundaries, by keyboard too, and folding. Sizes are percentages, so nothing can fit its contents. No moving |
| svelte-splitpanes 8.0.12 | yes | November 2025 | 8 KB | Boundaries, but not by keyboard. Expects SvelteKit, and doesn't build here without a workaround |
| svelte-dnd-action 0.9.82 | yes | December 2026 | 11 KB | Moves things between lists, by keyboard too. No boundaries, and nowhere to drop beside a pane |
| bits-ui 2.24.5 | yes | December 2026 | 35 KB | A menu, which browsers now nearly have by themselves. No panes |
| dockview 8.11.1 | through another author's package, downloaded about 40 times a week | December 2026 | 83 KB, or 97 KB with that | All of it, but moving panes by keyboard is only in its paid version |
| golden-layout 2.6.0 | no | September 2022 | 28 KB | Boundaries, tabs and moving, but nothing for keyboards or screen readers |
| Our own | yes | | 9 KB | All of it |

Only dockview does the whole job. It is well looked after, and it would be the right choice for
an app with windows inside windows. For us it has three problems. It keeps its own
layout, so our tree, what differs on an NES and what shows without source would all have to be turned into its form and back.
We would still write the keyboard's part. And it has had four major versions this year, any of which can
break an app.

The others each do one part, and the part that is left is the larger one. Of our 9 KB, little
is about the mouse. Most says what a tree becomes after a change, and any library would leave that to us.

If keeping it up turns out to be a burden, dockview can still replace the drawing. The saved tree
would stay.

### An arrangement is the same tree

**Changing a view gives another tree of the same kind.** `src/lib/arrange.ts` takes one tree and
returns another, and knows nothing of Svelte or the browser. So `viewOn`, which leaves out what
an NES or a program without source doesn't have, works on it unchanged.

**It holds every panel of the view exactly once,** those of the other computer too. That
one rule keeps everything else simple. Nothing can be lost, a jump always finds its panel, and
an arrangement made on a C64 has a place for Cartridge. A test makes 800 changes one after another, at
random, and checks the rule after each.

**What usually differs between the computers still does, until someone decides.** An NES gives its
cartridge more height and opens on it. Once someone has set the sizes in a column, they are the same
on both. Tabs that they reorder on an NES keep the C64's order as it was.

**Code and Source are beside each other only in windows over 80rem wide,** as now. That
still holds after resizing or moving other panes. Once someone moves or folds one of those two, they stay where they were put.

### Resizing

**A boundary moves room from one side to the other.** The nearest pane gives first, then the next. None goes
under 8rem wide or 3.75rem high, which is its title and a row, and the screen keeps 7rem of picture.

**What fits its contents stays that way.** Registers and "What happens next" are as high as what they show.
Dragging either of their boundaries moves them along, and changes the panes around them. So nobody can cut
off a flag, or leave a gap. Where nothing else on that side can change, they do, and scroll.

**A boundary is a separator with a value,** as ARIA describes. The arrow keys move it by a little, Page Up and
Page Down by more, Home and End as far as it goes, and Enter puts it back. Two boundaries that do the same
thing are one stop for the Tab key. Inside has seven.

### Folding, and filling the window

**A folded pane is its row of tabs, and choosing one opens it there.** In a row, the title runs down a narrow
strip, or there would be no room to gain. What is folded isn't drawn, which saves work too.

**Double-clicking a title folds it.** Many editors fill the window instead. Folding was what was asked for, and
it is what people do more often, so it gets the quicker way. Filling the window is in the menu.

**Filling the window isn't kept.** It ends when someone presses **Back to its place**, changes the view, or
follows something to another pane. The strip of memory, the controls and the status line stay.

### Moving

**Every pane has one button in its corner.** Drag it to move the pane, or click it for a small menu: Fold, Fill the window, an
earlier or later tab, and a sentence to fill in, such as "Move *Stack* *to the right of* *Code*". They are
the browser's own lists, so they work with a keyboard, a screen reader or a finger. Right-clicking a title opens it too.

**Dragging a tab moves that panel, and dragging a title moves the whole pane.** An outline shows where it
would go. Escape stops. What happened is also said to screen readers.

**None of it depends on hovering.** The button in the corner always shows, the lines between panes are what
people drag, and the menu says in words what else can be dragged. The explanations being planned for nearly
everything on the page can go on titles and tabs without getting in the way. While something is dragged, they
should stay hidden.

**No new keys.** On macOS, Ctrl with the arrow keys changes desktops, and Option with letters types symbols.
All that could be left would be hard to remember. Tab and the menu reach everything.

**The screen is never in tabs with something else.** A game takes its keys from it, and behind a tab it couldn't.

### Keeping it

**In the browser's storage, for each view,** as the tree itself. It is saved when someone lets go of a
boundary, not on the way.

**Reading it back never fails.** Panels that this version doesn't know are dropped. New ones, such as the graph,
get a tab beside the ones they usually share, or their usual place. If nothing is left that makes sense, the
usual arrangement shows.

**Put panes back** is beside the views, only once there is something to put back, and changes to **Undo** after that.
It is about the view that is open.

**Which tab was open isn't kept,** as now. To have another one first, move it there.

### Links and lessons

`#view=inside&program=turnip-patrol` opens with someone's own arrangement. A link that needs to know what is
where adds `&panes=usual`. Then the usual panes show, changes to them last only until the page
closes, and **Use my panes** goes back to someone's own.

Most lessons shouldn't need it. They name a panel, and `page.show` finds that wherever it is, opens its tab, unfolds it, and
ends another one filling the window. A lesson's own pane can be a panel that is there only with a lesson, as Source is there only with source.

### Speed

Dragging changes only the shares in the page's style. The machine runs on each refresh of the
screen as before. A test drags a boundary for a few seconds, and the game must keep its speed within 5%.

## Risks / Trade-offs

- **We look after it ourselves.** It is about 1,200 lines with its styles. The part that is easy to get wrong
  has no browser in it, and is tested by itself.
- **More stops for the Tab key:** seven boundaries and ten buttons in Inside. Screen reader users can skip by
  region, as now.
- **Dragging a tab a little by accident.** It takes 5 pixels to begin, and putting back can't lose more than one
  arrangement, as it can be undone.
- **Someone asks for help and has other panes.** A link with `panes=usual` gets both to the same place.
- **Moving a pane may draw the screen's canvas anew.** The game goes on, but a key that is held is let go.

## What the prototype lacks

- Nothing in the guide, `docs/architecture.md` or the **Keys** dialog mentions any of this yet.
- It hasn't been tried with a real screen reader or a finger. Playwright's tests cover names, roles and focus.
- Two of the page's tabs open at once don't tell each other, and the last one to change something is kept.
- The menu always offers "to the left of" first, and doesn't show where that is before someone presses Move.
