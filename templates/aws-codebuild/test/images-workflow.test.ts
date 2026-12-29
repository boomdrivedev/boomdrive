// The job that would publish the images, held to what keeps it off
// (.github/workflows/pool-images.yml).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { SYSTEMS } from "../images.ts";
import { at, list, table, text } from "./pool.ts";

const tree = join(import.meta.dir, "../../..");
const read = (path: string) => readFileSync(join(tree, path), "utf8");
const workflow = read(".github/workflows/pool-images.yml");

const CONDITION = "github.ref == 'refs/heads/main' && vars.POOL_IMAGES_REGISTRY != ''";

const jobOf = (whole: unknown) => {
  const jobs = Object.values(table(at(whole, "jobs"), "jobs"));
  if (jobs.length !== 1) throw new Error(`${jobs.length} jobs`);
  return table(jobs[0], "the job");
};
const stepsOf = (whole: unknown) =>
  list(jobOf(whole).steps, "the steps").map((step) => table(step, "a step"));

/** Each way in which the workflow `source` is not off, or could do more than it may. */
const faults = (source: string): string[] => {
  const whole = table(Bun.YAML.parse(source), "the workflow");
  const job = jobOf(whole);
  const found: string[] = [];
  const hold = (what: string, isSo: boolean) => {
    if (!isSo) found.push(what);
  };
  const same = (one: unknown, other: unknown) => JSON.stringify(one) === JSON.stringify(other);
  hold("its one trigger is by hand", same(whole.on, { workflow_dispatch: null }));
  hold("its job has the condition", job.if === CONDITION);
  hold(
    "it may read the repository alone",
    same(whole.permissions, { contents: "read" }) && job.permissions === undefined,
  );
  hold("it names no environment", job.environment === undefined);
  hold("it reads no secret", !/\bsecrets\b|github\.token/i.test(source));
  hold(
    "it names no registry's address",
    !/amazonaws|\becr\b|\bghcr\b|docker\.io|\bquay\b|pkg\.dev|azurecr|registry\.[a-z]/i.test(
      source,
    ),
  );
  return found;
};

test("the job is off", () => {
  expect(faults(workflow)).toEqual([]);
});

describe("a copy that is on, or may do more, is found", () => {
  const cases: [what: string, from: string, to: string, fault: string][] = [
    [
      "a push trigger",
      "  workflow_dispatch:\n",
      "  workflow_dispatch:\n  push:\n    branches: [main]\n",
      "its one trigger is by hand",
    ],
    ["the condition left out", `    if: ${CONDITION}\n`, "", "its job has the condition"],
    [
      "a secret",
      "          REGISTRY: ${{ vars.POOL_IMAGES_REGISTRY }}\n",
      "          REGISTRY: ${{ secrets.REGISTRY }}\n",
      "it reads no secret",
    ],
    [
      "one more permission",
      "  contents: read\n",
      "  contents: read\n  id-token: write\n",
      "it may read the repository alone",
    ],
  ];
  for (const [what, from, to, fault] of cases)
    test(what, () => {
      const copy = workflow.replace(from, () => to);
      expect(copy).not.toBe(workflow);
      expect(faults(copy)).toEqual([fault]);
    });
});

test("the job runs the one command with a push, once for each system on its own processor", () => {
  const whole = Bun.YAML.parse(workflow);
  const job = jobOf(whole);
  const include = list(at(job, "strategy", "matrix", "include"));
  expect(include).toEqual([
    { system: "linux-x64", runner: "ubuntu-24.04" },
    { system: "linux-arm64", runner: "ubuntu-24.04-arm" },
  ]);
  expect(include.map((one) => text(at(one, "system")))).toEqual(Object.keys(SYSTEMS));
  expect(job["runs-on"]).toBe("${{ matrix.runner }}");
  const builds = stepsOf(whole).filter(({ run }) => `${run ?? ""}`.includes("images.ts"));
  expect(builds).toHaveLength(1);
  expect(builds[0]).toMatchObject({
    "working-directory": "templates/aws-codebuild",
    env: { REGISTRY: "${{ vars.POOL_IMAGES_REGISTRY }}", SYSTEM: "${{ matrix.system }}" },
    run: 'bun images.ts --system "$SYSTEM" --registry "$REGISTRY" --push',
  });
});

test("its tools are the tree's", () => {
  const steps = stepsOf(Bun.YAML.parse(workflow));
  const uses = steps.flatMap(({ uses: action }) => (action === undefined ? [] : [text(action)]));
  for (const action of uses) expect(action).toMatch(/^[\w-]+\/[\w-]+@[0-9a-f]{40}$/);

  const bun = steps.find(({ uses: action }) => `${action}`.startsWith("oven-sh/setup-bun@"));
  expect(at(bun, "with", "bun-version")).toBe(
    text(at(Bun.TOML.parse(read(".prototools")), "bun"), "the pin of bun"),
  );

  const nix = uses.filter((action) => action.startsWith("cachix/install-nix-action@"));
  expect(nix).toHaveLength(1);
  const cache = Bun.YAML.parse(read(".github/workflows/cache.yml"));
  const family = Object.values(table(at(cache, "jobs"))).flatMap((job) =>
    list(at(job, "steps")).map((step) => table(step).uses),
  );
  expect(family).toContain(nix[0] ?? "");

  const timber = steps.filter(({ run }) => `${run ?? ""}`.includes(".#timber"));
  expect(timber).toHaveLength(1);
  expect(text(timber[0]?.run)).toContain('echo "$timber/bin" >>"$GITHUB_PATH"');
});
