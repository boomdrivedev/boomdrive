// prove.ts on a stand-in: its command line, the account, a name that is taken,
// and what it leaves.
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { main } from "../prove.ts";
import { Code, NEEDED, prove, shell, standIn } from "./aws.ts";
import { ACCOUNT, arn } from "./pool.ts";

const acts = ({ calls }: { calls: { act: string }[] }) => calls.map(({ act }) => act);
/** The calls that change something in the account. */
const changing = (all: string[]) =>
  all.filter((act) => /create|put|start|update|delete|schedule|stop| rm$/.test(act));

describe("the command line", () => {
  for (const missing of ["--account", "--region", "--profile"])
    test(`without ${missing} prints the usage, exits 2 and calls nothing`, async () => {
      const { world, pool } = standIn();
      const words = [...NEEDED];
      words.splice(words.indexOf(missing), 2);
      expect(await main(words, world)).toBe(2);
      expect(pool.lines.join("\n")).toContain(`${missing} is missing`);
      expect(pool.lines.join("\n")).toContain("usage: bun prove.ts");
      expect(pool.calls).toEqual([]);
    });
  for (const wrong of [
    ["--only", "13"],
    ["--only", "a"],
    ["--system", "macos-arm64"],
    ["--wait", "soon"],
    ["--app-key", "/no/such/file"],
    ["--other", "x"],
    ["--branch", ""],
    [
      "--registry-root",
      "acme",
      "--run-image",
      `${ACCOUNT}.dkr.ecr.us-west-2.amazonaws.com/acme/run`,
    ],
    ["4"],
  ])
    test(`refuses ${wrong.join(" ")}`, async () => {
      const { exit, calls } = await prove(wrong);
      expect(exit).toBe(2);
      expect(calls).toEqual([]);
    });
});

test("another account is refused after one question", async () => {
  const answer = () => ({ Account: "another", Arn: arn.role("admin") });
  const { exit, lines, calls } = await prove(["--only", "4"], { answer });
  expect(exit).toBe(2);
  expect(lines.join()).toContain("another");
  expect(lines.join()).toContain(ACCOUNT);
  expect(acts({ calls })).toEqual(["sts get-caller-identity"]);
});

describe("a name that is taken", () => {
  for (const [act, name] of [
    ["cloudformation describe-stacks", "the stack acme-pool"],
    ["s3api head-bucket", `the bucket acme-pool-${ACCOUNT}-us-west-2`],
  ] as const)
    test(`stops it at ${name}, and nothing is changed`, async () => {
      const { exit, lines, calls } = await prove(["--only", "4", "--pool", "acme-pool"], {
        answer: (call) => (call.act === act ? {} : undefined),
      });
      expect(exit).toBe(2);
      expect(lines.join()).toContain(name);
      expect(changing(acts({ calls }))).toEqual([]);
    });
  test("by a bucket of another account counts too", async () => {
    const { exit, calls } = await prove(["--only", "4"], {
      answer: ({ act }) => {
        if (act === "s3api head-bucket") throw new Code("403");
      },
    });
    expect(exit).toBe(2);
    expect(changing(acts({ calls }))).toEqual([]);
  });
});

test("it makes a pool of a name of its own and removes it", async () => {
  const { exit, lines, calls, removed, filled, secrets } = await prove(["--only", "4"]);
  expect(lines[0]).toMatch(/^the pool proof-[0-9a-f]{6} in /);
  expect(exit).toBe(0);
  const pool = String(filled?.parameters.PoolName);
  expect(removed).toEqual(["stack", `${pool}-${ACCOUNT}-us-west-2`, "ChecksKey", "VersionsKey"]);
  expect(filled?.parameters.StarterPrincipals).toEqual([arn.role("aws-reserved/admin")]);
  expect(secrets).toEqual(["a throwaway value"]);
  expect(calls.every(({ who }) => who === "administrator" || who.startsWith(pool))).toBe(true);
  const stays = lines.filter((line) => line.startsWith("stays: "));
  expect(stays).toHaveLength(3);
  for (const key of ["ChecksKey", "VersionsKey"] as const)
    expect(stays.join("\n")).toContain(
      `the key ${arn.key(key).split("/")[1]}, until AWS removes it on 2027-01-05`,
    );
  expect(stays.join("\n")).toContain(`the secret ${pool}/forge-app`);
});

test("a stack that a killed run leaves is found by the name and the tag that the usage gives", async () => {
  const { calls } = await prove(["--only", "4"]);
  const created = calls.find(({ act }) => act === "cloudformation create-stack");
  expect(created?.words["--stack-name"]).toStartWith("proof-");
  expect(created?.words["--tags"]).toStartWith("Key=prove,");
  const { world, pool } = standIn();
  await main([], world);
  expect(pool.lines.join("\n")).toContain("named proof-... or by --pool, with the tag prove.");
  const guide = readFileSync(join(import.meta.dir, "../README.md"), "utf8");
  expect(guide).toContain("Stacks[?Tags[?Key=='prove']].StackName");
});

test("an image of the account's registry gets a right to fetch it", async () => {
  const image = `${ACCOUNT}.dkr.ecr.us-west-2.amazonaws.com/images/run@sha256:${"0a".repeat(32)}`;
  const { filled } = await prove(["--only", "4", "--run-image", image]);
  expect(filled?.parameters.ImageRepositoryArns).toEqual([arn.repository("images/run")]);
});

describe("after a failure", () => {
  test("in the middle, it removes what it made and names what stays", async () => {
    const { exit, line, lines, removed } = await prove(["--only", "4,7,8"], {
      answer: ({ act, words }) => {
        if (
          act === "codebuild start-build" &&
          words["--buildspec-override"]?.includes("upload first")
        )
          throw new Code("InternalFailure");
      },
    });
    expect(exit).toBe(1);
    expect(line(4)).toBe("shown");
    expect(line(7)).toContain("failed, AWS answered InternalFailure");
    expect(line(8)).toBe("shown");
    expect(removed).toHaveLength(4);
    expect(lines.filter((one) => one.startsWith("stays: "))).toHaveLength(3);
  });
  test("of the stack, it shows no point and removes what stands", async () => {
    let asked = 0;
    const { exit, line, removed } = await prove(["--only", "4", "--pool", "acme-pool"], {
      answer: ({ act }) =>
        act === "cloudformation describe-stacks" && ++asked === 2
          ? { Stacks: [{ StackStatus: "CREATE_FAILED" }] }
          : undefined,
    });
    expect(exit).toBe(1);
    expect(line(4)).toContain(
      "the pool did not come up: the stack is CREATE_FAILED: Bucket: no room",
    );
    expect(removed).toContain("stack");
    expect(removed).toContain("ChecksKey");
  });
  test("a thing whose making failed is not taken for its own", async () => {
    const { removed, lines } = await prove(["--only", "4", "--pool", "acme-pool"], {
      answer: ({ act }) =>
        act === "cloudformation list-stack-resources"
          ? {
              StackResourceSummaries: [
                {
                  LogicalResourceId: "Bucket",
                  PhysicalResourceId: "a-bucket",
                  ResourceStatus: "CREATE_FAILED",
                },
              ],
            }
          : undefined,
    });
    expect(removed).toEqual(["stack"]);
    expect(lines).toContain("may stay: a-bucket, whose making failed");
  });
  test("of the answer alone, it finds the stack again by its mark", async () => {
    const lost = (Value: string | undefined) => {
      let mark: string | undefined;
      return prove(["--only", "4", "--pool", "acme-pool"], {
        answer: ({ act, words }) => {
          if (act === "cloudformation create-stack") {
            mark = words["--tags"]?.split("Value=")[1];
            throw new Code("RequestTimeout");
          }
          if (act === "cloudformation describe-stacks" && mark !== undefined)
            return {
              Stacks: [
                {
                  StackId: "the-stack",
                  StackStatus: "DELETE_COMPLETE",
                  Tags: [{ Key: "prove", Value: Value ?? mark }],
                },
              ],
            };
          if (act === "cloudformation list-stack-resources") return { StackResourceSummaries: [] };
          return undefined;
        },
      });
    };
    const own = await lost(undefined);
    expect(own.exit).toBe(1);
    expect(own.removed).toEqual(["stack"]);
    expect((await lost("another")).removed).toEqual([]);
  });
  test("of the cleaning, it goes on, names what stays and exits 1", async () => {
    const { exit, line, lines, removed } = await prove(["--only", "4"], {
      answer: ({ act }) => {
        if (act === "s3api delete-bucket") throw new Code("BucketNotEmpty");
      },
    });
    expect(line(4)).toBe("shown");
    expect(exit).toBe(1);
    expect(lines.join("\n")).toMatch(/stays: the bucket \S+\. AWS answered BucketNotEmpty/);
    expect(removed).toEqual(["stack", "ChecksKey", "VersionsKey"]);
  });
});

test("a person who stops it finds the pool taken down", async () => {
  const { line, removed, calls } = await prove(["--only", "4,5"], { stopAfter: 12 });
  expect(line(5)).toContain("not shown, a person stopped it");
  expect(removed).toHaveLength(4);
  expect(calls.length).toBeGreaterThan(12);
});

test("the stand-in fails on a call that it does not know", async () => {
  const { world } = standIn();
  const words = ["--profile", "admin", "--region", "us-west-2", "--output", "json"];
  await expect(world.run("aws", [...words, "ec2", "describe-vpcs"], {})).rejects.toThrow(
    "doesn't know aws ec2 describe-vpcs",
  );
});

test("the stand-in reads a build's line as its shell does", () => {
  expect(shell(`try a aws --key "runs/$X/y" --if-none-match '*' in/$X`, { X: "1 2" })).toEqual([
    "try",
    "a",
    "aws",
    "--key",
    "runs/1 2/y",
    "--if-none-match",
    "*",
    "in/1 2",
  ]);
});
