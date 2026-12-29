// The doors: each starts its own project with names, and hands on nothing else.
import { describe, expect, test } from "bun:test";
import type { Document } from "./policy.ts";
import { takes } from "./policy.ts";
import {
  ACCOUNT,
  arn,
  asker,
  at,
  door,
  fill,
  given,
  load,
  may,
  ofType,
  POOL,
  RUN_MACHINE,
  role,
  start,
} from "./pool.ts";

const pool = fill(load("pool.yaml"), POOL);
const more = fill(load("run-machine.yaml"), RUN_MACHINE);

const RUN = ["SLUICE_CLAIM", "SLUICE_RUN", "SLUICE_RUN_SHA256", "SLUICE_SOURCE"];
const DOORS = [
  { filled: pool, name: "acme-pool-run-linux-x64", takes: RUN },
  { filled: more, name: "acme-pool-run-linux-x64-java", takes: RUN },
  {
    filled: pool,
    name: "acme-pool-sign",
    takes: ["SLUICE_REPOSITORY", "SLUICE_CLAIM", "SLUICE_RUN", "SLUICE_RUN_SHA256"].concat(
      "SLUICE_RUN_BUILD",
    ),
  },
  {
    filled: pool,
    name: "acme-pool-release",
    takes: ["TIMBER_REPOSITORY", "TIMBER_ACT", "TIMBER_BRANCH", "TIMBER_INSTALLATION"].concat(
      "TIMBER_RECORDS",
    ),
  },
];

test("the templates have these doors and no other", () => {
  const names = [pool, more].flatMap((filled) =>
    ofType(filled, "AWS::StepFunctions::StateMachine").map(
      ([, { properties }]) => properties.StateMachineName,
    ),
  );
  expect(names.sort() as unknown).toEqual(DOORS.map(({ name }) => name).sort());
});

for (const { filled, name, takes: variables } of DOORS)
  describe(name, () => {
    const properties = door(filled, name);
    const input = Object.fromEntries(variables.map((key) => [key, `the ${key}`]));

    test("is Standard, logs nothing, and has one state with no retry and no catch", () => {
      expect(properties.StateMachineType).toBe("STANDARD");
      expect(properties.LoggingConfiguration).toEqual({ Level: "OFF" });
      expect(properties.TracingConfiguration).toBeUndefined();
      expect(properties.RoleArn).toBe(arn.role(`${name}-door`));
      const state = start(properties);
      expect(Object.keys(state).sort()).toEqual(["End", "Parameters", "Resource", "Type"]);
      expect(state).toMatchObject({
        Type: "Task",
        End: true,
        Resource: "arn:aws:states:::codebuild:startBuild",
      });
    });
    test("hands on its project and its machine's names", () => {
      expect(given(properties, input)).toEqual({
        ProjectName: name,
        EnvironmentVariablesOverride: variables.map((key) => ({
          Name: key,
          Type: "PLAINTEXT",
          Value: `the ${key}`,
        })),
      });
    });
    for (const key of variables)
      test(`starts nothing without ${key}`, () => {
        const { [key]: _, ...rest } = input;
        expect(() => given(properties, rest)).toThrow(`$.${key} finds nothing`);
      });
    test("passes over a key more", () => {
      const extra = {
        ImageOverride: "registry.example/other",
        BuildspecOverride: "version: 0.2",
        ServiceRoleOverride: arn.role("administrator"),
        POOL_KEY: "another",
      };
      expect(given(properties, { ...input, ...extra })).toEqual(given(properties, input));
    });

    const who = asker(filled, `${name}-door`);
    const ask = (act: string, thing: string) => may(filled, who, { act, thing });
    test("may start its own project and do nothing else", () => {
      expect(ask("codebuild:StartBuild", arn.project(name))).toBe("allowed");
      for (const other of DOORS.filter((one) => one.name !== name))
        expect(ask("codebuild:StartBuild", arn.project(other.name))).toBe("refused");
      expect(ask("codebuild:UpdateProject", arn.project(name))).toBe("refused");
      expect(ask("codebuild:StopBuild", arn.project(name))).toBe("refused");
      expect(ask("s3:GetObject", `${arn.bucket("acme-pool")}/in/x`)).toBe("refused");
      expect(ask("iam:PassRole", arn.role(name))).toBe("refused");
    });
    test("is taken by Step Functions alone, for this door", () => {
      const trust = role(filled, `${name}-door`).AssumeRolePolicyDocument as unknown as Document;
      const by = (service: string, source: string, account = ACCOUNT) =>
        takes(
          trust,
          { kind: "Service", name: service },
          { "aws:SourceArn": source, "aws:SourceAccount": account },
        );
      expect(by("states.amazonaws.com", arn.door(name))).toBe("allowed");
      expect(by("states.amazonaws.com", arn.door("other"))).toBe("refused");
      expect(by("states.amazonaws.com", arn.door(name), "another")).toBe("refused");
      expect(by("codebuild.amazonaws.com", arn.door(name))).toBe("refused");
    });
  });

test("a door that sets one thing more is seen", () => {
  const copy = structuredClone(load("pool.yaml"));
  const parameters = at(copy.Resources, "SignDoor", "Properties", "Definition", "States", "Start");
  (at(parameters, "Parameters") as { [key: string]: string })["ImageOverride.$"] = "$.Image";
  const changed = door(fill(copy, POOL), "acme-pool-sign");
  expect(() => given(changed, {})).toThrow("finds nothing");
  expect(Object.keys(at(start(changed), "Parameters") as object)).toContain("ImageOverride.$");
});
