// The three projects: what each fixes, so that no start may change it.
import { describe, expect, test } from "bun:test";
import {
  ACCOUNT,
  arn,
  at,
  fill,
  load,
  ofType,
  POOL,
  project,
  RUN_MACHINE,
  type Table,
  table,
  text,
  variables,
} from "./pool.ts";

const template = load("pool.yaml");
const more = load("run-machine.yaml");
const pool = fill(template, POOL);
const [RUN, SIGN, RELEASE] = ["run-linux-x64", "sign", "release"].map(
  (name) => `acme-pool-${name}`,
) as [string, string, string];
const every = [pool, fill(more, RUN_MACHINE)].flatMap((filled) =>
  ofType(filled, "AWS::CodeBuild::Project").map(([, { properties }]) => properties),
);

test("each project fixes its variables and no other", () => {
  const both = { POOL_NAME: "acme-pool", POOL_BUCKET: `acme-pool-${ACCOUNT}-us-west-2` };
  const signing = {
    ...both,
    POOL_APP_ID: "12345",
    POOL_APP_SECRET: arn.secret("acme-pool"),
    POOL_REGISTRY: `${ACCOUNT}.dkr.ecr.us-west-2.amazonaws.com/acme`,
  };
  expect(variables(project(pool, RUN))).toEqual(both);
  expect(variables(project(pool, SIGN))).toEqual({
    ...signing,
    POOL_KEY: arn.key("ChecksKey"),
    POOL_PUSH: "timber push {folder}",
  });
  expect(variables(project(pool, RELEASE))).toEqual({
    ...signing,
    POOL_KEY: arn.key("VersionsKey"),
  });
});

test("each project has no source and one command that holds no variable", () => {
  const command = (properties: Table) => {
    expect(at(properties, "Source", "Type")).toBe("NO_SOURCE");
    const specification = table(Bun.YAML.parse(text(at(properties, "Source", "BuildSpec"))));
    // CodeBuild reads the version as a number.
    expect(Object.keys(specification)).toEqual(["version", "phases"]);
    expect(specification.version).toBe(0.2);
    expect(Object.keys(table(specification.phases))).toEqual(["build"]);
    const build = table(at(specification, "phases", "build"));
    expect(Object.keys(build)).toEqual(["commands"]);
    expect(at(build, "commands")).toHaveLength(1);
    return at(build, "commands", 0);
  };
  expect(command(project(pool, RUN))).toBe("sluice job run --codebuild");
  expect(command(project(pool, SIGN))).toBe("sluice job sign --codebuild");
  expect(command(project(pool, RELEASE))).toBe("timber job --codebuild");
  for (const properties of every) expect(String(command(properties))).not.toContain("$");
});

test("each build has a machine of its own, and waits 30 minutes for it", () => {
  expect(every).toHaveLength(4);
  for (const properties of every) {
    expect(properties.Cache).toBeUndefined();
    expect(table(properties.Environment).Fleet).toBeUndefined();
    expect(properties.QueuedTimeoutInMinutes).toBe(30);
    expect(properties.Artifacts).toEqual({ Type: "NO_ARTIFACTS" });
  }
});

test("each project's image is the one of its parameter", () => {
  const image = (name: string) => at(project(pool, name), "Environment", "Image");
  expect(image(RUN)).toBe(text(POOL.RunImage));
  expect(image(SIGN)).toBe(text(POOL.ToolsImage));
  expect(image(RELEASE)).toBe(text(POOL.ToolsImage));
});

describe("the processor", () => {
  for (const [System, type] of [
    ["linux-x64", "LINUX_CONTAINER"],
    ["linux-arm64", "ARM_CONTAINER"],
  ])
    test(`of ${System} is of each project`, () => {
      const filled = fill(template, { ...POOL, System: text(System) });
      const types = ofType(filled, "AWS::CodeBuild::Project").map(([, { properties }]) =>
        at(properties, "Environment", "Type"),
      );
      expect(types).toEqual([type, type, type] as string[]);
    });
});

describe("the sizes and the limits", () => {
  const read = (given: Table) => {
    const filled = fill(template, { ...POOL, ...given });
    return [RUN, SIGN, RELEASE].map((name) => {
      const properties = project(filled, name);
      return [
        at(properties, "Environment", "ComputeType"),
        properties.TimeoutInMinutes,
        properties.ConcurrentBuildLimit,
        at(properties, "Environment", "PrivilegedMode"),
      ];
    });
  };
  const [small, medium] = ["BUILD_GENERAL1_SMALL", "BUILD_GENERAL1_MEDIUM"];
  test("with none given", () => {
    expect(read({}) as unknown).toEqual([
      [medium, 90, 4, false],
      [small, 30, undefined, false],
      [medium, 90, undefined, false],
    ]);
  });
  test("as they are given, on the run machine alone", () => {
    const given = { RunSize: "2xlarge", RunMinutes: 20, RunsAtOnce: 9, RunPrivileged: "yes" };
    expect(read(given) as unknown).toEqual([
      ["BUILD_GENERAL1_2XLARGE", 20, 9, true],
      [small, 30, undefined, false],
      [medium, 90, undefined, false],
    ]);
  });
  test("of a release", () => {
    expect(read({ ReleaseMinutes: 240 })[2]?.[1]).toBe(240);
  });
});

test("each project writes the log group of its name", () => {
  for (const name of [RUN, SIGN, RELEASE]) {
    expect(at(project(pool, name), "LogsConfig")).toEqual({
      CloudWatchLogs: { Status: "ENABLED", GroupName: `/aws/codebuild/${name}` },
      S3Logs: { Status: "DISABLED" },
    });
    const groups = ofType(pool, "AWS::Logs::LogGroup").map(([, log]) => log.properties);
    expect(groups.map((log) => log.LogGroupName)).toContain(`/aws/codebuild/${name}`);
  }
});
