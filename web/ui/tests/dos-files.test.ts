import { dosName } from "emu6502-wasm-pc";
import { expect, test } from "vitest";
import { clashing, leftOut, sortOut } from "../src/lib/dos-files";

const files = (...paths: string[]) => paths.map((path) => ({ path, file: new File(["x"], path.split("/").at(-1)!) }));

test("finds the program, and gives every file its DOS name", () => {
  const { programs, files: found, others } = sortOut(files("game/game.exe", "game/level1.dat"), dosName);
  expect(programs).toEqual(["GAME.EXE"]);
  expect(found.map(({ name }) => name)).toEqual(["GAME.EXE", "LEVEL1.DAT"]);
  expect(others).toEqual([]);
});

test("lists every program there is, in order", () => {
  expect(sortOut(files("setup.exe", "play.com", "readme.txt"), dosName).programs).toEqual(["PLAY.COM", "SETUP.EXE"]);
});

test("leaves out names that DOS can't have, and folders in the folder", () => {
  const { files: found, others } = sortOut(files("game/go.com", "game/a long name.txt", "game/maps/one.map"), dosName);
  expect(found.map(({ name }) => name)).toEqual(["GO.COM"]);
  expect(others).toEqual(["a long name.txt", "maps/one.map"]);
});

test("says nothing about what computers put in folders by themselves", () => {
  const { others } = sortOut(files("game/go.com", "game/.DS_Store", "game/Thumbs.db", "game/desktop.ini"), dosName);
  expect(others).toEqual([]);
});

test("sets files aside that would have the same name", () => {
  const { programs, files: found, clashes } = sortOut(files("a/Play.com", "a/level.dat", "b/PLAY.COM", "a/go.exe"), dosName);
  expect([programs, found.map(({ name }) => name)]).toEqual([["GO.EXE"], ["LEVEL.DAT", "GO.EXE"]]);
  expect(clashes).toEqual([{ name: "PLAY.COM", paths: ["a/Play.com", "b/PLAY.COM"] }]);
  expect(clashing([])).toBe("");
});

test("says what was left out, and why", () => {
  expect(leftOut([])).toBe("");
  expect(leftOut(["a long name.txt"])).toBe(
    "Left out: a long name.txt. DOS names have up to 8 letters and 3 after a dot, and folders inside a folder don't work here yet.",
  );
  expect(leftOut(["1", "2", "3", "4", "5", "6"])).toContain("Left out: 1, 2, 3, 4 and 2 more.");
});
