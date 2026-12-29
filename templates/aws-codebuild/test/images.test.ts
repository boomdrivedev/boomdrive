// The recipe's text. Nothing here builds an image: the gate has no daemon for it.
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const recipe = readFileSync(join(import.meta.dir, "../images/Dockerfile"), "utf8")
  .replace(/^#.*\n/gm, "")
  .replace(/\\\n\s*/g, "");

interface Stage {
  readonly name: string;
  readonly from: string;
  readonly lines: readonly string[];
}
const stages: Stage[] = recipe
  .split(/^FROM /m)
  .slice(1)
  .map((text) => {
    const [first = "", ...lines] = text.trim().split(/\n+/);
    const [from = "", name = ""] = first.split(" AS ");
    return { name, from, lines };
  });
const stage = (name: string): Stage => {
  const found = stages.find((one) => one.name === name);
  if (found === undefined) throw new Error(`the recipe has no ${name}`);
  return found;
};

test("the bases are AWS's own, each by its digest", () => {
  expect(stages.map(({ name }) => name)).toEqual(["base-amd64", "base-arm64", "run", "tools"]);
  for (const [name, image] of [
    ["base-amd64", "amazonlinux-x86_64-standard"],
    ["base-arm64", "amazonlinux-aarch64-standard"],
  ] as const) {
    const { from, lines } = stage(name);
    expect(from).toMatch(
      new RegExp(`^public\\.ecr\\.aws/codebuild/${image}:[0-9.]+@sha256:[0-9a-f]{64}$`),
    );
    expect(lines).toEqual([]);
  }
  expect(stage("run").from).toBe("base-${TARGETARCH}");
  expect(stage("tools").from).toBe("run");
});

for (const [name, tool] of [
  ["run", "sluice"],
  ["tools", "timber"],
] as const)
  describe(`the image ${name}`, () => {
    const { lines } = stage(name);
    const run = lines.filter((line) => line.startsWith("RUN ")).join("\n");
    const TOOL = tool.toUpperCase();
    test(`takes the version and the SHA-256 of ${tool}, and gives neither`, () => {
      const names = lines.filter((line) => line.startsWith("ARG "));
      expect(names).toEqual(["ARG TARGETARCH", `ARG ${TOOL}_VERSION`, `ARG ${TOOL}_SHA256`]);
    });
    test("checks the archive before it unpacks it, and stops where one step fails", () => {
      expect(run.startsWith("RUN set -eu;")).toBe(true);
      const check = run.indexOf(`echo "\${${TOOL}_SHA256}  \${archive}" | sha256sum --check`);
      expect(run.indexOf("curl ")).toBeGreaterThan(0);
      expect(check).toBeGreaterThan(run.indexOf("curl "));
      expect(run.indexOf("tar ")).toBeGreaterThan(check);
      expect(run.match(/curl |tar /g)).toHaveLength(2);
    });
    test(`takes ${tool} from its release for each processor`, () => {
      expect(run).toContain(
        `https://github.com/boomdrivedev/${tool}/releases/download/v\${${TOOL}_VERSION}/${tool}-\${processor}-linux.tar.gz`,
      );
      expect(run).toContain("amd64) processor=x86_64");
      expect(run).toContain("arm64) processor=aarch64");
    });
  });

test("the run image holds git and no timber", () => {
  expect(stage("run").lines.join("\n")).toContain("git --version");
  expect(stage("run").lines.join("\n")).not.toMatch(/timber/i);
});
