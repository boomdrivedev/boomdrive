// The parameters, the names that follow from the pool's, and what no file of
// this project may name.
import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import {
  ACCOUNT,
  arn,
  at,
  DIGEST,
  fill,
  isTable,
  type Json,
  load,
  ofType,
  POOL,
  parameter,
  type Table,
  type Template,
  table,
  text,
} from "./pool.ts";

const FILES = ["pool.yaml", "run-machine.yaml"] as const;
const pool = load("pool.yaml");
const takes = (name: string, value: string) => () =>
  parameter(name, table(pool.Parameters[name]), value);

const names = (type: string, key: string) =>
  ofType(fill(pool, POOL), type)
    .map(([, { properties }]) => text(properties[key]))
    .sort();

test("every name of acme-pool follows from its own", () => {
  const machines = ["acme-pool-release", "acme-pool-run-linux-x64", "acme-pool-sign"];
  expect(names("AWS::CodeBuild::Project", "Name")).toEqual(machines);
  expect(names("AWS::StepFunctions::StateMachine", "StateMachineName")).toEqual(machines);
  expect(names("AWS::S3::Bucket", "BucketName")).toEqual([`acme-pool-${ACCOUNT}-us-west-2`]);
  expect(names("AWS::KMS::Alias", "AliasName")).toEqual([
    "alias/acme-pool-checks",
    "alias/acme-pool-versions",
  ]);
  expect(names("AWS::SecretsManager::Secret", "Name")).toEqual(["acme-pool/forge-app"]);
  expect(names("AWS::IAM::Role", "RoleName")).toEqual(
    [...machines, ...machines.map((name) => `${name}-door`), "acme-pool-starter"].sort(),
  );
});

test("a role's name has 64 characters at most", () => {
  const PoolName = "a".repeat(30);
  const more = fill(load("run-machine.yaml"), {
    PoolName,
    Runner: "r".repeat(24),
    System: "linux-x64",
    RunImage: text(POOL.RunImage),
  });
  for (const filled of [fill(pool, { ...POOL, PoolName }), more])
    for (const [, { properties }] of ofType(filled, "AWS::IAM::Role"))
      expect(text(properties.RoleName).length).toBeLessThanOrEqual(64);
});

describe("PoolName", () => {
  const refused = ["Acme", "1acme", "acme_pool", "acme-", "acme-run", "acme-run-b", "run", ""];
  for (const name of [...refused, "a".repeat(31)])
    test(`refuses ${JSON.stringify(name)}`, () => {
      expect(takes("PoolName", name)).toThrow("PoolName refuses");
    });
  for (const name of ["acme", "acme-pool", "acme-runner", "a".repeat(30)])
    test(`takes ${name}`, () => {
      expect(takes("PoolName", name)).not.toThrow();
    });
  test("is held alike in both templates", () => {
    const { Description: _, ...own } = table(pool.Parameters.PoolName);
    const { Description: __, ...other } = table(load("run-machine.yaml").Parameters.PoolName);
    expect(other).toEqual(own);
  });
});

describe("RegistryRoot", () => {
  const address = `${ACCOUNT}.dkr.ecr.us-west-2.amazonaws.com/acme`;
  // Between two words ECR takes one of `.`, `_` and `__`, or a run of `-`.
  const separators = ["acme___x", "acme_-x", "acme-_x", "acme/a..b", "acme/a.-b", "acme/a._b"];
  const refused = ["acme/", "/acme", "Acme", "*", "acme/*", "acme//x", "acme.x", address];
  for (const root of [...refused, ...separators])
    test(`refuses ${root}`, () => {
      expect(takes("RegistryRoot", root)).toThrow("RegistryRoot refuses");
    });
  for (const root of ["acme", "acme/pool", "a_b", "a__b", "a---b", "acme/a.b_c__d--e"])
    test(`takes ${root}`, () => {
      expect(takes("RegistryRoot", root)).not.toThrow();
    });
});

for (const image of ["RunImage", "ToolsImage"])
  test(`${image} is named by its digest`, () => {
    expect(takes(image, "registry.example/pool-run:latest")).toThrow("the pattern");
    expect(takes(image, `registry.example/pool-run:latest@${DIGEST}`)).not.toThrow();
    expect(takes(image, `registry.example/pool-run@${DIGEST}`)).not.toThrow();
  });

test("StarterPrincipals names roles and users, and never everyone", () => {
  for (const who of ["*", arn.role("*"), `arn:aws:iam::${ACCOUNT}:root`])
    expect(takes("StarterPrincipals", who)).toThrow("StarterPrincipals refuses");
  expect(takes("StarterPrincipals", `${arn.role("a")},${arn.role("b")}`)).not.toThrow();
});

test("the parameters with no default are the ones that a team has to give", () => {
  const without = Object.entries(pool.Parameters)
    .filter(([, rule]) => rule.Default === undefined)
    .map(([name]) => name)
    .sort();
  expect(without).toEqual(
    ["ForgeAppId", "PoolName", "RegistryRoot", "RunImage", "StarterPrincipals"]
      .concat("System", "ToolsImage")
      .sort(),
  );
});

test("no parameter asks for a repository of the team", () => {
  // The one that names the images' repositories in ECR.
  for (const file of FILES)
    for (const name of Object.keys(load(file).Parameters))
      if (name !== "ImageRepositoryArns") expect(name).not.toMatch(/repositor|team|owner/i);
});

// A template that a call carries holds 51,200 bytes at most. A larger one
// needs a bucket before the pool has one.
test("each template fits in one call", () => {
  for (const file of FILES)
    expect(statSync(join(import.meta.dir, "..", file)).size).toBeLessThanOrEqual(51_200);
});

test("each file names the account 111122223333 alone", () => {
  const folder = join(import.meta.dir, "..");
  const read = readdirSync(folder, { recursive: true, encoding: "utf8" }).filter(
    (file) =>
      !file.startsWith("node_modules") &&
      !file.endsWith(".md") &&
      statSync(join(folder, file)).isFile(),
  );
  expect(read).toContain("pool.yaml");
  for (const file of read)
    for (const [number] of readFileSync(join(folder, file), "utf8").matchAll(/\b[0-9]{12}\b/g))
      expect({ file, number }).toEqual({ file, number: ACCOUNT });
});

/** Each rule of cfn-nag that a resource leaves out with no reason. */
const unexplained = (template: Template): string[] =>
  Object.entries(template.Resources).flatMap(([logical, resource]) => {
    const nag = isTable(resource.Metadata) ? resource.Metadata.cfn_nag : undefined;
    if (nag === undefined) return [];
    const rules = at(nag, "rules_to_suppress") as Json[];
    return rules
      .map((rule) => table(rule))
      .filter(({ reason }) => typeof reason !== "string" || reason.trim().length < 10)
      .map(({ id }) => `${logical} leaves out ${id} with no reason`);
  });

test("a rule of cfn-nag that a resource leaves out has its reason", () => {
  for (const file of FILES) expect(unexplained(load(file))).toEqual([]);
  const copy = structuredClone(pool);
  const rule = at(copy.Resources, "Bucket", "Metadata", "cfn_nag", "rules_to_suppress", 0) as Table;
  const id = rule.id;
  delete rule.reason;
  expect(unexplained(copy)).toEqual([`Bucket leaves out ${id} with no reason`]);
});
