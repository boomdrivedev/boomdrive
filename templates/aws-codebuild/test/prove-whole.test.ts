// Points 10 to 12 on the stand-in, and the script's exits.
import { afterAll, describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type Changes, Code, NEXT_IMAGE, prove } from "./aws.ts";
import { POOL, text } from "./pool.ts";

const folder = mkdtempSync(join(tmpdir(), "prove-test-"));
afterAll(() => rmSync(folder, { recursive: true }));
const file = (name: string) => {
  writeFileSync(join(folder, name), name);
  return join(folder, name);
};
const RUN = {
  "--repository": "https://github.com/acme/shop",
  "--run-image": text(POOL.RunImage),
  "--tools-image": text(POOL.ToolsImage),
  "--registry-root": "acme",
  "--app-id": "12345",
  "--app-key": file("key"),
};
const DEPLOY = {
  ...RUN,
  "--installation": "shop.staging",
  "--records": file("newest"),
  "--older-records": file("older"),
};
const whole = (
  points: string,
  options: { readonly [name: string]: string },
  changes?: Changes,
  more: readonly string[] = [],
) =>
  prove(
    ["--only", points, "--pool", "acme-pool", ...Object.entries(options).flat(), ...more],
    changes,
  );

test("every point is shown, and the script exits 0", async () => {
  const words = Object.entries({ ...DEPLOY, "--next-image": NEXT_IMAGE }).flat();
  const { exit, lines, secrets } = await prove(words);
  const points = lines.filter((line) => /^[0-9]+\. /.test(line));
  expect(points).toHaveLength(12);
  expect(points.filter((line) => !line.endsWith(": shown"))).toEqual([]);
  expect(exit).toBe(0);
  expect(secrets).toEqual(["key"]);
});

describe("a point with nothing to show it on", () => {
  test("names each option that it lacks, and the script exits 3", async () => {
    const { exit, line } = await prove(["--only", "4,10,11,12"]);
    expect(line(4)).toBe("shown");
    expect(line(10)).toStartWith("not shown, needs --repository");
    expect(line(11)).toStartWith("not shown, needs --repository");
    for (const option of ["--installation", "--records", "--older-records"])
      expect(line(11)).toContain(option);
    expect(line(12)).toBe("not shown, needs --next-image");
    expect(exit).toBe(3);
  });
  test("makes no pool where no other is asked for", async () => {
    const { exit, calls } = await prove(["--only", "10,11"]);
    expect(exit).toBe(3);
    expect(calls.map(({ act }) => act)).toEqual(["sts get-caller-identity"]);
  });
  test("waits for the repository's policy, and says what it has to name", async () => {
    const { exit, line, lines } = await whole("10", RUN, { policy: "" }, ["--wait", "2"]);
    expect(line(10)).toStartWith("not shown, .config/sluice.toml of https://github.com/acme/shop");
    expect(lines.filter((one) => one.startsWith("waiting: "))).toHaveLength(1);
    expect(exit).toBe(3);
  });
  test("exits 1 where another failed", async () => {
    const { exit } = await prove(["--only", "4,10"], {
      answer: ({ who }) => (who.includes("-run-") ? {} : undefined),
    });
    expect(exit).toBe(1);
  });
});

describe("point 10", () => {
  test("hands over 200 checks with names of 128 characters", async () => {
    const { line, builds } = await whole("10", RUN, {
      answer: ({ act, words }, pool) => {
        if (act !== "stepfunctions start-execution") return undefined;
        const { SLUICE_RUN = "", SLUICE_RUN_BUILD } = JSON.parse(words["--input"] ?? "{}");
        if (SLUICE_RUN_BUILD === undefined) return undefined;
        const { checks, branch, base, revision } = JSON.parse(pool.objects.get(SLUICE_RUN) ?? "{}");
        expect(checks).toHaveLength(200);
        expect(new Set(checks).size).toBe(200);
        for (const check of checks) expect(check).toHaveLength(128);
        expect(branch).toBe("main");
        expect(base).toBe(revision);
        return undefined;
      },
    });
    expect(line(10)).toBe("shown");
    expect(builds.size).toBe(2);
  });
  const FAILS: [what: string, changes: Changes, says: string][] = [
    [
      "a run that failed",
      { build: (name) => (name.includes("-run-") ? { buildStatus: "FAILED" } : undefined) },
      "the run ",
    ],
    [
      "a signature that failed",
      { build: (name) => (name.endsWith("-sign") ? { buildStatus: "FAILED" } : undefined) },
      "the signature ",
    ],
    [
      "a result of another key",
      { answer: ({ act }, pool) => (act === "s3api get-object" ? spoil(pool.objects) : undefined) },
      "not of the pool's key",
    ],
  ];
  /** Changes one letter of what was signed, and leaves the call be. */
  const spoil = (objects: Map<string, string>): undefined => {
    for (const [key, value] of objects)
      if (key.endsWith("signed-result.json")) {
        const result = JSON.parse(value);
        result.payload = Buffer.from("{}").toString("base64");
        objects.set(key, JSON.stringify(result));
      }
  };
  for (const [what, changes, says] of FAILS)
    test(`fails at ${what}`, async () => {
      const { exit, line } = await whole("10", RUN, changes);
      expect(line(10)).toStartWith("failed, ");
      expect(line(10)).toContain(says);
      expect(exit).toBe(1);
    });
});

describe("point 11", () => {
  test("names the installation and the branch in each start, and spells the address anew", async () => {
    const { line, calls } = await whole("11", DEPLOY, undefined, ["--branch", "release"]);
    expect(line(11)).toBe("shown");
    const starts = calls
      .filter(({ act }) => act === "stepfunctions start-execution")
      .map(({ words }) => JSON.parse(words["--input"] ?? "{}"));
    expect(starts).toHaveLength(5);
    for (const start of starts)
      expect(start).toMatchObject({
        TIMBER_ACT: "apply",
        TIMBER_BRANCH: "release",
        TIMBER_INSTALLATION: "shop.staging",
      });
    expect(new Set(starts.map((start) => start.TIMBER_REPOSITORY))).toEqual(
      new Set(["https://github.com/acme/shop", "https://github.com/ACME/SHOP.git"]),
    );
  });
  const release = (more: object): Changes => ({
    build: (name) => (name.endsWith("-release") ? more : undefined),
  });
  test("fails where both of two at once deploy", async () => {
    const { exit, line } = await whole("11", DEPLOY, release({ buildStatus: "SUCCEEDED" }));
    expect(line(11)).toBe("failed, 2 of two deploys at once succeeded, not 1");
    expect(exit).toBe(1);
  });
  test("is not shown where the two did not run at once", async () => {
    let start = 0;
    const { exit, line } = await whole("11", DEPLOY, {
      build: () => ({
        buildStatus: "SUCCEEDED",
        startTime: ++start * 100,
        endTime: start * 100 + 1,
      }),
    });
    expect(line(11)).toStartWith("not shown, the two deploys did not run at once");
    expect(exit).toBe(3);
  });
  test("fails where an older chain deploys", async () => {
    let count = 0;
    const { exit, line } = await whole("11", DEPLOY, {
      build: () => (++count === 3 ? { buildStatus: "SUCCEEDED", phases: [] } : undefined),
    });
    expect(line(11)).toContain("an older chain of https://github.com/acme/shop ended SUCCEEDED");
    expect(exit).toBe(1);
  });
});

describe("point 12", () => {
  const next = { "--next-image": NEXT_IMAGE };
  test("takes the pool down once, and removes what stayed", async () => {
    const { exit, line, removed } = await whole("12", next);
    expect(line(12)).toBe("shown");
    expect(exit).toBe(0);
    expect(removed.filter((one) => one === "stack")).toHaveLength(1);
    expect(removed).toHaveLength(4);
  });
  test("fails where applied/ is gone, and the keys are still removed", async () => {
    const { exit, line, removed } = await whole("12", next, {
      answer: ({ act }) => {
        if (act === "s3api head-object") throw new Code("404");
      },
    });
    expect(line(12)).toContain("failed, AWS answered 404");
    expect(exit).toBe(1);
    expect(removed).toContain("VersionsKey");
  });
  test("fails where a key is gone", async () => {
    const { line } = await whole("12", next, {
      answer: ({ act }) =>
        act === "kms describe-key" ? { KeyMetadata: { KeyState: "PendingDeletion" } } : undefined,
    });
    expect(line(12)).toContain("is PendingDeletion");
  });
  test("fails where the image is still the first", async () => {
    const { line } = await whole("12", next, {
      answer: ({ act }) =>
        act === "codebuild batch-get-projects"
          ? { projects: [{ environment: { image: "the first" } }] }
          : undefined,
    });
    expect(line(12)).toContain("the run machine's image is the first");
  });
});
