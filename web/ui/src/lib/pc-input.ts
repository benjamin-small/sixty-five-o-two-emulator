import type { KeyName } from "emu6502-wasm-pc";

/** The parts of a browser's keyboard event that matter here. */
export type Press = Pick<KeyboardEvent, "code" | "ctrlKey" | "altKey" | "metaKey" | "shiftKey" | "repeat">;

/** Where the results go. */
export interface Keyboard {
  press(key: KeyName): void;
  release(key: KeyName): void;
}

/** A PC's keys by where they are, which is what it knows them by too. */
const KEYS: Record<string, KeyName> = {
  Escape: "escape", Minus: "-", Equal: "=", Backspace: "backspace", Tab: "tab",
  BracketLeft: "[", BracketRight: "]", Enter: "enter", ControlLeft: "ctrl",
  Semicolon: ";", Quote: "'", Backquote: "`", ShiftLeft: "shift", Backslash: "\\", IntlBackslash: "\\",
  Comma: "comma", Period: ".", Slash: "/", ShiftRight: "right shift",
  NumpadMultiply: "keypad *", AltLeft: "alt", Space: "space", CapsLock: "caps lock",
  NumLock: "num lock", ScrollLock: "scroll lock", NumpadSubtract: "keypad -", NumpadAdd: "keypad plus",
  NumpadDecimal: "keypad .", NumpadEnter: "keypad enter", NumpadDivide: "keypad /",
  ControlRight: "right ctrl", AltRight: "right alt",
  Home: "home", ArrowUp: "up", PageUp: "page up", ArrowLeft: "left", ArrowRight: "right",
  End: "end", ArrowDown: "down", PageDown: "page down", Insert: "insert", Delete: "delete",
  ...Object.fromEntries([..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"].map((letter) => [`Key${letter}`, letter.toLowerCase()])),
  ...Object.fromEntries([..."0123456789"].flatMap((digit) => [[`Digit${digit}`, digit], [`Numpad${digit}`, `keypad ${digit}`]])),
  // F11 fills the screen and F12 opens the browser's own tools.
  ...Object.fromEntries(Array.from({ length: 10 }, (_, index) => [`F${index + 1}`, `f${index + 1}`])),
};

/** With Ctrl these reload, open and close tabs, and zoom. A page shouldn't take that away. */
const BROWSERS = /^(Key[RTWNL]|Tab|Minus|Equal|Digit0)$/;

/** Games that look at the keys once a picture would miss a quick tap, so it takes this many. */
const SHORTEST_PRESS = 3;
/** A PC's keyboard repeats a key about ten times a second, and there are 70 pictures. */
const BETWEEN_REPEATS = 7;

/** Keys that change what the next one means. */
const MODIFIERS: KeyName[] = ["shift", "right shift", "ctrl", "right ctrl", "alt", "right alt"];

/** A key to type, and whether with Shift. */
interface Stroke {
  key: KeyName;
  shift: boolean;
}

interface Hold {
  /** The browser's keys and the touch buttons that hold it. */
  by: Set<string>;
  /** When it was last sent. */
  since: number;
}

/**
 * Turns the browser's keys and the touch buttons into a PC's keys. Times are ticks in the PC, so
 * that this works at any speed.
 */
export class PcInput {
  #keyboard: Keyboard;
  /** How many ticks a picture takes now. */
  #picture: () => number;
  #holds = new Map<KeyName, Hold>();
  /** What is still to be typed, in order. */
  #strokes: Stroke[] = [];
  /** When the last of that was typed. */
  #typedAt = -Infinity;

  constructor(keyboard: Keyboard, picture: () => number) {
    this.#keyboard = keyboard;
    this.#picture = picture;
  }

  /** Returns whether the PC took the key, so the browser shouldn't. */
  keyDown(event: Press, now: number): boolean {
    const key = KEYS[event.code];
    // Shift and Tab is the way out of the screen for those who have no mouse.
    if (!key || event.metaKey || (event.code === "Tab" && event.shiftKey)) return false;
    if (event.ctrlKey && BROWSERS.test(event.code)) return false;
    const hold = this.#holds.get(key);
    if (event.repeat && hold?.by.has(event.code)) {
      if (now >= hold.since + BETWEEN_REPEATS * this.#picture()) this.#send(key, hold, now);
    } else this.#hold(key, event.code, now);
    return true;
  }

  keyUp(event: Press, now: number): void {
    // While Command is down, macOS doesn't say that other keys come up.
    if (event.code.startsWith("Meta")) return this.releaseKeys();
    const key = KEYS[event.code];
    if (key) this.#let(key, event.code, now);
  }

  /** Push a touch button. */
  push(key: KeyName, now: number): void {
    this.#hold(key, "touch", now);
  }

  letGo(key: KeyName, now: number): void {
    this.#let(key, "touch", now);
  }

  /**
   * Type some text, with "\b" for Backspace. That takes a picture for each key, as a PC only has
   * room for a few that its program hasn't read yet.
   */
  type(text: string, now: number, keyFor: (character: string) => Stroke | undefined): void {
    for (const character of text) {
      const stroke = character === "\b" ? { key: "backspace" as const, shift: false } : keyFor(character);
      if (stroke) this.#strokes.push(stroke);
    }
    this.settle(now);
  }

  #typeNext(now: number): void {
    if (this.#strokes.length === 0 || now < this.#typedAt + this.#picture()) return;
    const { key, shift } = this.#strokes.shift()!;
    this.#typedAt = now;
    if (shift) this.#keyboard.press("shift");
    this.#keyboard.press(key);
    this.#keyboard.release(key);
    if (shift) this.#keyboard.release("shift");
  }

  /** Let go of what has been held long enough, and type what is next. Call this regularly. */
  settle(now: number): void {
    for (const [key, { by, since }] of this.#holds) {
      if (by.size === 0 && now >= since + SHORTEST_PRESS * this.#picture()) this.#lift(key);
    }
    this.#typeNext(now);
  }

  /** Let go of the browser's keys, but not the touch buttons. */
  releaseKeys(): void {
    for (const [key, { by }] of this.#holds) {
      const touched = by.has("touch");
      by.clear();
      if (touched) by.add("touch");
      else this.#lift(key);
    }
  }

  /** Let go of everything, and type no more. */
  releaseAll(): void {
    for (const key of this.#holds.keys()) this.#lift(key);
    this.#forgetTyping();
  }

  #forgetTyping(): void {
    this.#strokes = [];
    this.#typedAt = -Infinity;
  }

  /**
   * The PC is at an earlier time now, with the keys that were down then. Nothing waits for what
   * came after that. Call `match` before it runs on.
   */
  goBack(now: number): void {
    for (const [key, hold] of this.#holds) {
      if (hold.by.size === 0) this.#holds.delete(key);
      else hold.since = now;
    }
    this.#forgetTyping();
  }

  /** Make the keys that the PC has down the ones that are down here. */
  match(held: KeyName[]): void {
    for (const key of held) if (!this.#holds.has(key)) this.#keyboard.release(key);
    for (const key of this.#holds.keys()) if (!held.includes(key)) this.#keyboard.press(key);
  }

  #hold(key: KeyName, by: string, now: number): void {
    const hold = this.#holds.get(key);
    if (hold && hold.by.size > 0) {
      hold.by.add(by);
      return;
    }
    // It was only held to be noticed, so this is another tap.
    if (hold) this.#lift(key);
    // Nor may one that came up already change what this key means.
    for (const modifier of MODIFIERS) if (this.#holds.get(modifier)?.by.size === 0) this.#lift(modifier);
    const next = { by: new Set([by]), since: now };
    this.#holds.set(key, next);
    this.#send(key, next, now);
  }

  #send(key: KeyName, hold: Hold, now: number): void {
    hold.since = now;
    this.#keyboard.press(key);
  }

  #let(key: KeyName, by: string, now: number): void {
    this.#holds.get(key)?.by.delete(by);
    this.settle(now);
  }

  #lift(key: KeyName): void {
    this.#holds.delete(key);
    this.#keyboard.release(key);
  }
}
