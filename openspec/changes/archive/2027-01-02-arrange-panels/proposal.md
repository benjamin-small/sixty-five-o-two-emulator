# Proposal

## Why

Inside shows ten panes at once, and which of them matters depends on what someone is doing.
Following a pointer needs a wide Memory. Reading a routine needs Code and little else. On a
small laptop, everything is as small as it can usefully be. People who know a debugger expect
to put its panes where they want them, and the new window was made so that this could come later.

## What Changes

In Inside and Split:

- **Every boundary between panes can be dragged,** or moved with the arrow keys. A double click
  puts it back.
- **Any pane folds to its title,** which gives its room to its neighbors. One pane can also fill
  the window for a while.
- **Panes and tabs can be moved:** into another pane's tabs, to another place among them, beside or
  above or below another pane, or along an edge of the window. Drag them, or use the
  small menu that each pane has, which needs no mouse.
- **It all stays as someone left it,** for each view, in their browser. **Put panes back** appears
  once something has changed, and can be undone.
- **A link can ask for the usual panes** with `panes=usual`, for lessons. It leaves someone's own
  arrangement alone.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `web-debugger`: panes that people can resize, fold, move and put back

## Impact

- **Nobody has to do anything.** Until someone changes something, Inside and Split look as they do
  now, except for a small button in the corner of each pane.
- **Play and phones stay as they are.** One column always has the usual panes, all open.
- **No new dependency.** The page is already made with Svelte, and no library for it does
  this. The page's own code for it adds about 9 KB to the download. `design.md` has the comparison.
- **Nothing in the Rust crates changes.**
- **Not included:** closing a pane for good, panes in windows of their own, more than one saved
  arrangement, and sending an arrangement to someone else.
