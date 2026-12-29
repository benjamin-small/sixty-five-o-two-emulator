import type { ButtonsState, JoystickState, KeyName } from "emu6502-wasm";
import { keyForCharacter } from "emu6502-wasm";
import { COMPUTERS } from "./computers";

export type Way = keyof JoystickState;
/** A button on an NES controller. */
export type Button = keyof ButtonsState;
/** What the browser's keys are: a C64's joystick or keyboard, or an NES controller. */
export type Mode = "joystick" | "keyboard" | "controller";

/** The parts of a browser's keyboard event that matter here. */
export type KeyPress = Pick<
  KeyboardEvent,
  "code" | "key" | "ctrlKey" | "metaKey" | "altKey" | "repeat"
>;

/** Where the results go. */
export interface Controls {
  joystick(state: JoystickState): void;
  press(key: KeyName): void;
  release(key: KeyName): void;
  controller?(buttons: ButtonsState): void;
}

/**
 * C64 programs look at the keys once a frame at best, so a quick tap would
 * often be missed. Each one is held for at least this long.
 */
const FRAME = COMPUTERS.c64.pictureCycles;
const SHORTEST_PRESS = 3 * FRAME;
/**
 * How long a change needs before the next key goes down, so the C64 has read
 * all its keys since. It reads them a column at a time, a little more often
 * than once a frame.
 */
const SHORTEST_GAP = 2 * FRAME;
const SHIFT: Target = "key LeftShift";

const JOYSTICK: Record<string, Way> = {
  ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
  KeyW: "up", KeyS: "down", KeyA: "left", KeyD: "right", Space: "fire",
};

/** As most emulators have it: B and A are side by side, under the left hand. */
const CONTROLLER: Record<string, Button> = {
  ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
  KeyW: "up", KeyS: "down", KeyA: "left", KeyD: "right",
  KeyX: "a", Space: "a", KeyZ: "b", Enter: "start", NumpadEnter: "start", ShiftLeft: "select", ShiftRight: "select",
};

/** Keys that don't type a character. The C64 gets some of them with shift. */
const SPECIAL: Record<string, KeyName[]> = {
  Enter: ["Return"], NumpadEnter: ["Return"], Backspace: ["Delete"],
  Insert: ["LeftShift", "Delete"], Escape: ["RunStop"], Home: ["Home"],
  PageUp: ["Restore"],
  ArrowRight: ["CursorRight"], ArrowLeft: ["LeftShift", "CursorRight"],
  ArrowDown: ["CursorDown"], ArrowUp: ["LeftShift", "CursorDown"],
  F1: ["F1"], F2: ["LeftShift", "F1"], F3: ["F3"], F4: ["LeftShift", "F3"],
  F5: ["F5"], F6: ["LeftShift", "F5"], F7: ["F7"], F8: ["LeftShift", "F7"],
};

const OPPOSITE: Partial<Record<Way | Button, Way | Button>> = {
  up: "down", down: "up", left: "right", right: "left",
};

/** The C64 keys that type a character, if it has them. */
function keysFor(character: string): KeyName[] | undefined {
  const typed = keyForCharacter(character);
  return typed && (typed.shift ? ["LeftShift", typed.key] : [typed.key]);
}

/** One thing that can be held: a joystick direction, a C64 key, or a controller's button. */
type Target = `joystick ${Way}` | `key ${KeyName}` | `button ${Button}`;

interface Hold {
  /** The browser keys and touch buttons holding it. */
  by: Set<string>;
  /** When it was last pressed, in clock cycles. */
  since: number;
}

/** A press of a browser key that types something, waiting for its turn. */
interface Press {
  by: string;
  targets: Target[];
  /** Whether the browser key is up again already. */
  over: boolean;
}

/**
 * Turns the browser's keys and the touch buttons into a joystick and C64 keys, or
 * an NES controller. Times are the computer's clock cycles, so this works at any
 * speed.
 *
 * Only one C64 key is down at a time, along with shift if it needs it, as the
 * C64 misses keys that are down together. They can arrive together when someone
 * types fast or the page stalls, so each waits its turn.
 */
export class Input {
  #mode: Mode = "joystick";
  #holds = new Map<Target, Hold>();
  /** What each browser key is holding. It may have changed name since. */
  #holding = new Map<string, Target[]>();
  #controls: Controls;
  #waiting: Press[] = [];
  /** When the last key went down. */
  #typedAt = -Infinity;
  #shiftWentDown = -Infinity;
  /** When it last looked at what to let go of. */
  #settledAt = -Infinity;
  /** When each key last came up. */
  #cameUp = new Map<Target, number>();

  constructor(controls: Controls) {
    this.#controls = controls;
  }

  get mode(): Mode {
    return this.#mode;
  }

  /** Choose what the browser's keys are. */
  setMode(mode: Mode): void {
    this.releaseAll();
    this.#mode = mode;
  }

  /** How long to hold something at least, in clock cycles. */
  get #shortest(): number {
    return this.#mode === "controller" ? 3 * COMPUTERS.nes.pictureCycles : SHORTEST_PRESS;
  }

  /** Returns whether the machine took the key, so the browser shouldn't. */
  keyDown(event: KeyPress, cycles: number): boolean {
    if (event.ctrlKey || event.metaKey || event.altKey) return false;
    const targets = this.#targets(event);
    if (targets.length === 0) return false;
    if (event.repeat) return true;
    if (!targets[0].startsWith("key ")) {
      this.#hold(event.code, targets, cycles);
    } else {
      this.#waiting.push({ by: event.code, targets, over: false });
      this.settle(cycles);
    }
    return true;
  }

  keyUp(event: KeyPress, cycles: number): void {
    this.#let(event.code, cycles);
  }

  /** Push a touch button. */
  push(way: Way, cycles: number): void {
    this.#hold(`touch ${way}`, [`joystick ${way}`], cycles);
  }

  letGo(way: Way, cycles: number): void {
    this.#let(`touch ${way}`, cycles);
  }

  /** Push a touch button of the controller. */
  pushButton(button: Button, cycles: number): void {
    this.#hold(`touch ${button}`, [`button ${button}`], cycles);
  }

  letGoButton(button: Button, cycles: number): void {
    this.#let(`touch ${button}`, cycles);
  }

  /** Push a touch button for a C64 key, with shift before it if need be. */
  pushKeys(keys: KeyName[], cycles: number): void {
    this.#wait(`touch ${keys.join()}`, keys, cycles);
  }

  letGoKeys(keys: KeyName[], cycles: number): void {
    this.#let(`touch ${keys.join()}`, cycles);
  }

  /** Type some text, with "\b" for Delete. It joins whatever is waiting. */
  type(text: string, cycles: number): void {
    for (const character of text) {
      const keys = character === "\b" ? (["Delete"] as KeyName[]) : keysFor(character);
      if (!keys) continue;
      this.#wait("text", keys, cycles);
      this.#let("text", cycles);
    }
  }

  /**
   * Let go of whatever has been held long enough, and press the next key that
   * is waiting. Call this regularly.
   */
  settle(cycles: number): void {
    // Someone may have sent the C64 back from the browser's own console.
    if (cycles < this.#settledAt) this.#startAgain(cycles);
    this.#settledAt = cycles;
    for (const [target, hold] of this.#holds) {
      if (hold.by.size > 0 || cycles < hold.since + this.#shortest) continue;
      this.#lift(target, cycles);
    }
    this.#pressNext(cycles);
  }

  /** Let go of the keys, but not the touch buttons. What was typed still arrives. */
  releaseKeys(): void {
    for (const press of this.#waiting) press.over = true;
    for (const [by, targets] of this.#holding) {
      if (by.startsWith("touch ")) continue;
      this.#holding.delete(by);
      for (const target of targets) this.#holds.get(target)?.by.delete(by);
    }
    for (const [target, hold] of this.#holds) {
      if (hold.by.size === 0 && !target.startsWith("key ")) this.#drop(target);
    }
  }

  /** Let go of everything now, and forget what was waiting. */
  releaseAll(): void {
    this.#waiting = [];
    this.#forgetTimes();
    this.#holding.clear();
    for (const target of [...this.#holds.keys()]) this.#drop(target);
  }

  /**
   * The C64 has gone back to an earlier time, and to the keys it had then. This
   * leaves those alone, and remembers only what people still hold.
   */
  goBack(cycles: number): void {
    this.#waiting = [];
    this.#startAgain(cycles);
  }

  /** Press what people hold on a C64 that has nothing pressed. */
  pressAgain(): void {
    for (const target of this.#holds.keys()) this.#apply(target, true);
  }

  /** Forget times that are still to come, and what was only held until one. */
  #startAgain(cycles: number): void {
    this.#settledAt = cycles;
    this.#forgetTimes();
    for (const [target, hold] of this.#holds) {
      if (hold.by.size === 0) this.#holds.delete(target);
      else hold.since = cycles;
    }
  }

  #forgetTimes(): void {
    this.#typedAt = -Infinity;
    this.#shiftWentDown = -Infinity;
    this.#cameUp.clear();
  }

  #targets(event: KeyPress): Target[] {
    if (this.#mode === "controller") {
      const button = CONTROLLER[event.code];
      return button ? [`button ${button}`] : [];
    }
    const way = JOYSTICK[event.code];
    if (way && this.#mode === "joystick") return [`joystick ${way}`];
    const special = SPECIAL[event.code];
    if (special) return special.map((key): Target => `key ${key}`);
    // Names such as "Tab" and "Shift" are longer than one character.
    const typed = [...event.key].length === 1 ? keysFor(event.key) : undefined;
    return typed?.map((key): Target => `key ${key}`) ?? [];
  }

  #wait(by: string, keys: KeyName[], cycles: number): void {
    this.#waiting.push({ by, targets: keys.map((key): Target => `key ${key}`), over: false });
    this.settle(cycles);
  }

  #pressNext(cycles: number): void {
    const next = this.#waiting[0];
    if (!next || cycles < this.#typedAt + SHORTEST_PRESS) return;
    // The last key comes up, even if it is still held. Shift can stay down.
    const key = next.targets.at(-1)!;
    for (const target of [...this.#holds.keys()]) {
      const stays = target !== key && next.targets.includes(target);
      if (target.startsWith("key ") && !stays) this.#lift(target, cycles);
    }
    // Shift changes first, or the C64 could see this key with the last one's.
    if (next.targets.includes(SHIFT) && !this.#holds.has(SHIFT)) {
      this.#holds.set(SHIFT, { by: new Set([next.by]), since: cycles });
      this.#apply(SHIFT, true);
      this.#shiftWentDown = cycles;
    }
    const cameUp = (target: Target) => this.#cameUp.get(target) ?? -Infinity;
    if (cycles < Math.max(cameUp(key), cameUp(SHIFT), this.#shiftWentDown) + SHORTEST_GAP) return;

    this.#waiting.shift();
    this.#typedAt = cycles;
    this.#hold(next.by, next.targets, cycles);
    if (next.over) this.#let(next.by, cycles);
  }

  #hold(by: string, targets: Target[], cycles: number): void {
    this.#holding.set(by, targets);
    for (const target of targets) {
      const [kind, what] = target.split(" ");
      const opposite = kind !== "key" && OPPOSITE[what as Way];
      const other = opposite ? (`${kind} ${opposite}` as Target) : undefined;
      // Only a tap that is over, but still being held, gives way.
      if (other && this.#holds.get(other)?.by.size === 0) this.#drop(other);

      const hold = this.#holds.get(target);
      if (hold) {
        hold.by.add(by);
        hold.since = cycles;
      } else {
        this.#holds.set(target, { by: new Set([by]), since: cycles });
        this.#apply(target, true);
      }
    }
  }

  #let(by: string, cycles: number): void {
    for (const press of this.#waiting) if (press.by === by) press.over = true;
    for (const target of this.#holding.get(by) ?? []) this.#holds.get(target)?.by.delete(by);
    this.#holding.delete(by);
    this.settle(cycles);
  }

  #lift(target: Target, cycles: number): void {
    this.#drop(target);
    this.#cameUp.set(target, cycles);
  }

  #drop(target: Target): void {
    this.#holds.delete(target);
    this.#apply(target, false);
  }

  #apply(target: Target, down: boolean): void {
    if (target.startsWith("key ")) {
      const key = target.slice(4) as KeyName;
      if (down) this.#controls.press(key);
      else this.#controls.release(key);
      return;
    }
    if (target.startsWith("button ")) {
      const held = (button: Button) => this.#holds.has(`button ${button}`);
      this.#controls.controller?.({
        a: held("a"), b: held("b"), select: held("select"), start: held("start"),
        up: held("up"), down: held("down"), left: held("left"), right: held("right"),
      });
      return;
    }
    const pushed = (way: Way) => this.#holds.has(`joystick ${way}`);
    this.#controls.joystick({
      up: pushed("up"),
      down: pushed("down"),
      left: pushed("left"),
      right: pushed("right"),
      fire: pushed("fire"),
    });
  }
}
