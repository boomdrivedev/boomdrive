// The check of each template's size, on this folder and on scratch ones.
import { afterEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { judge } from "../size.ts";

const made: string[] = [];
const folder = (files: { readonly [name: string]: string }) => {
  const path = mkdtempSync(join(tmpdir(), "size-"));
  made.push(path);
  for (const [name, text] of Object.entries(files)) writeFileSync(join(path, name), text);
  return path;
};
afterEach(() => {
  for (const path of made.splice(0)) rmSync(path, { recursive: true, force: true });
});

test("both templates fit in one call, with room", () => {
  const { lines, isGood } = judge(join(import.meta.dir, ".."));
  expect(isGood).toBe(true);
  expect(lines.map((line) => line.split(" ")[0])).toEqual(["pool.yaml", "run-machine.yaml"]);
});

test("50,000 bytes pass", () => {
  expect(judge(folder({ "pool.yaml": "x".repeat(50_000) })).isGood).toBe(true);
});

for (const [bytes, said] of [
  [50_001, "pool.yaml has 50,001 bytes, over the 50,000"],
  [51_200, "pool.yaml has 51,200 bytes, over the 50,000"],
  [51_201, "pool.yaml has 51,201 bytes, and CloudFormation takes 51,200"],
] as const)
  test(`${bytes} bytes fail with the size, the limit and what to do`, () => {
    const { lines, isGood } = judge(folder({ "pool.yaml": "x".repeat(bytes) }));
    expect(isGood).toBe(false);
    expect(lines).toHaveLength(1);
    expect(lines[0]).toContain(said);
    expect(lines[0]).toContain("CloudFormation takes 51,200 in a call");
    expect(lines[0]).toContain("Shorten its descriptions and comments");
  });

test("the size is counted in bytes, not in characters", () => {
  expect(judge(folder({ "pool.yaml": "é".repeat(25_001) })).isGood).toBe(false);
});

test("a template that can't be read fails by its name, and the others are still judged", () => {
  const path = folder({ "run-machine.yaml": "x" });
  mkdirSync(join(path, "pool.yaml"));
  const { lines, isGood } = judge(path);
  expect(isGood).toBe(false);
  expect(lines[0]).toStartWith("pool.yaml can't be read: ");
  expect(lines[1]).toBe("run-machine.yaml has 1 bytes of 50,000");
});

test("an empty template and a folder with none fail", () => {
  expect(judge(folder({ "pool.yaml": "" }))).toEqual({
    lines: ["pool.yaml is empty, so there is no template to judge."],
    isGood: false,
  });
  expect(judge(folder({ "moon.yml": "x" })).isGood).toBe(false);
});
