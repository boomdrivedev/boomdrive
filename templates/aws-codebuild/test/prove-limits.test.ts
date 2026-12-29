// Points 1 to 9 on the stand-in, each shown and each failed.
import { describe, expect, test } from "bun:test";
import { type Call, type Changes, Code, prove } from "./aws.ts";
import { ACCOUNT } from "./pool.ts";

const alone = (point: number, changes?: Changes) =>
  prove(["--only", String(point), "--pool", "acme-pool"], changes);
const isMachine = ({ who }: Call) => who === "acme-pool-run-linux-x64";
const tries = ({ calls }: { calls: Call[] }) => calls.filter(isMachine).length;

test("points 1 to 9 are shown", async () => {
  const { exit, line, lines } = await prove(["--only", "1,2,3,4,5,6,7,8,9"]);
  for (const point of [1, 2, 3, 4, 5, 6, 7, 8, 9])
    expect({ point, is: line(point) }).toEqual({ point, is: "shown" });
  expect(lines.filter((one) => /^[0-9]+\. /.test(one))).toHaveLength(9);
  expect(exit).toBe(0);
});

/** The executions that a door got with a name missing. */
const short = new Set<string>();

/** Each case changes one answer, and names what the point then says. */
const FAILS: [point: number, what: string, changes: Changes, says: string][] = [
  [
    1,
    "a door that starts a build with a name missing",
    {
      answer: ({ act, words }) => {
        const name = words["--name"] ?? words["--execution-arn"]?.split(":").at(-1) ?? "";
        const input = JSON.parse(words["--input"] ?? "{}");
        const isShort = Object.keys(input).length === 4 && "SLUICE_RUN_BUILD" in input;
        if (act === "stepfunctions start-execution" && isShort) short.add(name);
        if (act !== "stepfunctions describe-execution" || !short.has(name)) return undefined;
        const Arn = `arn:aws:codebuild:us-west-2:${ACCOUNT}:build/acme-pool-sign:1`;
        return { status: "SUCCEEDED", output: JSON.stringify({ Build: { Arn } }) };
      },
    },
    "acme-pool-sign without SLUICE_REPOSITORY ended SUCCEEDED, with the build",
  ],
  [
    1,
    "a build with another variable than its start gave",
    {
      build: () => ({ environment: { image: "x", environmentVariables: [] } }),
    },
    "the variable SLUICE_CLAIM is undefined",
  ],
  [2, "a build of another role", { build: () => ({ serviceRole: "another" }) }, "the role is"],
  [
    3,
    "a starter that starts a build",
    {
      answer: ({ act, who }, pool) =>
        act === "codebuild start-build" && who.endsWith("-starter")
          ? { build: { arn: [...pool.builds.values()][0]?.arn ?? "x:build/y" } }
          : undefined,
    },
    "acme-pool-sign: OK, not AccessDenied",
  ],
  [
    3,
    "a throttle, which is no refusal",
    {
      answer: ({ act, who }) => {
        if (act === "codebuild start-build" && who.endsWith("-starter"))
          throw new Code("ThrottlingException");
      },
    },
    "ThrottlingException, not AccessDenied",
  ],
  [
    4,
    "a write under another build's ARN",
    { answer: (call) => (isMachine(call) ? {} : undefined) },
    "another-builds: OK, not AccessDenied",
  ],
  [
    4,
    "a build that may not write its own folder",
    {
      answer: (call) => {
        if (isMachine(call)) throw new Code("AccessDenied");
      },
    },
    "own: AccessDenied, not OK",
  ],
  [
    5,
    "a second write",
    { answer: (call) => (isMachine(call) ? {} : undefined) },
    "second: OK, not PreconditionFailed",
  ],
  [
    5,
    "a computer's second write",
    {
      answer: ({ act, who }) =>
        act === "s3api put-object" && who.endsWith("-starter") ? {} : undefined,
    },
    "computer-second: OK, not PreconditionFailed",
  ],
  [
    6,
    "a name that reaches the build changed",
    {
      build: (_, variables) => ({
        environment: {
          image: "x",
          environmentVariables: Object.keys(variables).map((name) => ({
            name,
            value: "x",
            type: "PLAINTEXT",
          })),
        },
      }),
    },
    `the variable SLUICE_CLAIM is "PLAINTEXT x"`,
  ],
  [
    7,
    "a large file that is written twice",
    { answer: (call) => (isMachine(call) ? {} : undefined) },
    "second: OK, not PreconditionFailed",
  ],
  [
    8,
    "a run that reads the bucket by its role",
    { answer: (call) => (isMachine(call) ? {} : undefined) },
    "read: OK, not AccessDenied; list: OK, not AccessDenied",
  ],
  [
    9,
    "a run that signs and reads the secret",
    { answer: (call) => (isMachine(call) ? {} : undefined) },
    "run and checks: OK, not AccessDenied; run and versions: OK, not AccessDenied; run and secret: OK",
  ],
  [
    9,
    "a sign machine that can't sign",
    {
      answer: ({ act, who }) => {
        if (act === "kms sign" && who === "acme-pool-sign") throw new Code("AccessDeniedException");
      },
    },
    "sign and checks: AccessDeniedException, not OK",
  ],
];

for (const [point, what, changes, says] of FAILS)
  test(`point ${point} fails at ${what}`, async () => {
    const { exit, line } = await alone(point, changes);
    expect(line(point)).toStartWith("failed, ");
    expect(line(point)).toContain(says);
    expect(exit).toBe(1);
  });

describe("a refusal", () => {
  for (const point of [4, 5, 7, 8, 9])
    test(`of point ${point} counts by AWS's code for it alone`, async () => {
      const found = await alone(point, {
        answer: (call) => {
          if (isMachine(call)) throw new Code("InternalError");
        },
      });
      expect(tries(found)).toBeGreaterThan(0);
      expect(found.line(point)).toContain("InternalError");
      expect(found.exit).toBe(1);
    });
});

test("point 1 leaves out each name of each door once", async () => {
  const { calls } = await alone(1);
  const starts = calls.filter(({ act }) => act === "stepfunctions start-execution");
  // Three whole starts, then 4, 5 and 5 names.
  expect(starts).toHaveLength(3 + 4 + 5 + 5);
});

test("no builds of the script's go on after a point", async () => {
  const { builds } = await alone(6);
  expect([...builds.values()].map(({ buildStatus }) => buildStatus)).toEqual([
    "STOPPED",
    "STOPPED",
    "STOPPED",
  ]);
});
