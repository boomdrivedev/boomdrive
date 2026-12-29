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
    test(`takes the SHA-256 of ${tool}, and gives none`, () => {
      const names = lines.filter((line) => line.startsWith("ARG "));
      expect(names).toEqual(["ARG TARGETARCH", `ARG ${TOOL}_SHA256`]);
      expect(run).toContain(`"\${${TOOL}_SHA256:?`);
    });
    test("binds the build's own folder for its one step, which stops where one part fails", () => {
      expect(run.startsWith("RUN --mount=type=bind,target=/programs set -eu;")).toBe(true);
      expect(run.match(/^RUN /gm)).toHaveLength(1);
    });
    test("checks the archive before it unpacks it", () => {
      const check = run.indexOf(
        `echo "\${${TOOL}_SHA256}  \${archive}" | sha256sum --check --strict -;`,
      );
      expect(check).toBeGreaterThan(0);
      expect(run.indexOf("tar -")).toBeGreaterThan(check);
      expect(run.match(/\btar -/g)).toHaveLength(1);
    });
    test(`takes ${tool} from that folder for each processor`, () => {
      expect(run).toContain(`archive="/programs/${tool}-\${processor}-linux.tar.gz";`);
      expect(run).toContain("amd64) processor=x86_64");
      expect(run).toContain("arm64) processor=aarch64");
    });
  });

test("the run image holds git and no timber", () => {
  expect(stage("run").lines.join("\n")).toContain("git --version");
  expect(stage("run").lines.join("\n")).not.toMatch(/timber/i);
});

test("the recipe names no address but the bases', fetches nothing and copies nothing", () => {
  const rest = stages.flatMap(({ lines }) => lines).join("\n");
  expect(recipe).not.toContain("://");
  expect(rest).not.toMatch(/[a-z0-9-]+\.(?:com|dev|io|aws|org|net)\b/);
  expect(rest).not.toMatch(/\b(?:curl|wget|dnf|yum|pip|npm|aws)\b/);
  // git runs only to say its version.
  expect(rest).not.toMatch(/\bgit (?!--version)/);
  expect(recipe).not.toMatch(/^(?:COPY|ADD) /m);
});

test("the recipe writes no label and no version into an image", () => {
  expect(recipe).not.toMatch(/^(?:LABEL|ENV) /m);
  expect(recipe).not.toContain("_VERSION");
});
