# Tasks

Each step starts with a failing test. Those with a tick are done and reviewed.

## 1. The arrangement

- [x] 1.1 In `src/lib/arrange.ts`: resizing, folding and moving, each from one tree to another, with every panel still there once after any number of changes
- [x] 1.2 The same arrangement on a C64 and an NES, with and without source, and in a narrower window
- [x] 1.3 Keeping it for each view, and making sense of old, new and broken ones
- [x] 1.4 `page.show` and jumps in the code find a panel wherever it is

## 2. On the page

- [x] 2.1 Boundaries, by mouse and by keyboard, that go back on a double click
- [x] 2.2 Folding, along a column and in a row, and filling the window
- [x] 2.3 Moving a tab or a pane by dragging it, and by its menu
- [x] 2.4 **Put panes back**, with **Undo**
- [x] 2.5 `panes=usual` in the address, and **Use my panes**
- [x] 2.6 The game keeps its speed while a boundary is dragged

## 3. Before it is done

- [ ] 3.1 Try it with VoiceOver, and by touch on a real tablet (a test drags a finger in Chromium)
- [x] 3.2 Two of the browser's tabs open at once keep one arrangement between them
- [x] 3.3 `docs/debugging.md` with a new picture, `docs/architecture.md`, `web/ui/README.md`, and the **Keys** dialog
- [x] 3.4 Look at Inside and Split in every browser, light and dark, at 1024, 1280 and 1600 wide, at phone size, and with large text
- [x] 3.5 The slowed-down speed test passes in every view (on a busy Mac, only the four about an NES's sound
  fail, and they fail there without this change too, so GitHub's run decides)
- [x] 3.6 Run the validation commands in `AGENTS.md`
- [ ] 3.7 A person has arranged it for something they were doing
