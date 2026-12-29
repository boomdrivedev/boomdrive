// One more run machine: the pool's first again, under a name of its own, which
// the pool covers with no change.
import { expect, test } from "bun:test";
import {
  arn,
  asker,
  at,
  door,
  type Filled,
  fill,
  load,
  may,
  NETWORK,
  ofType,
  POOL,
  project,
  RUN_MACHINE,
  resource,
  role,
  type Table,
  text,
} from "./pool.ts";

const [template, more] = [load("pool.yaml"), load("run-machine.yaml")];
const JAVA = "acme-pool-run-linux-x64-java";

test("the machine and its door have the pool's name and the runner's", () => {
  const filled = fill(more, RUN_MACHINE);
  expect(project(filled, JAVA).Name).toBe(JAVA);
  expect(door(filled, JAVA).StateMachineName).toBe(JAVA);
  expect(ofType(filled, "AWS::IAM::Role").map(([, one]) => text(one.properties.RoleName))).toEqual([
    JAVA,
    `${JAVA}-door`,
  ]);
  expect(at(project(filled, JAVA), "Environment", "Image")).toBe(text(RUN_MACHINE.RunImage));
});

test("the pool's starter and sign role reach it with no change", () => {
  const pool = fill(template, POOL);
  const [starter, sign] = [asker(pool, "acme-pool-starter"), asker(pool, "acme-pool-sign")];
  for (const [who, act, thing] of [
    [starter, "states:StartExecution", arn.door(JAVA)],
    [starter, "states:DescribeExecution", arn.execution(JAVA, "x")],
    [starter, "codebuild:BatchGetBuilds", arn.project(JAVA)],
    [starter, "codebuild:StopBuild", arn.project(JAVA)],
    [sign, "codebuild:BatchGetBuilds", arn.project(JAVA)],
    [sign, "codebuild:BatchGetProjects", arn.project(JAVA)],
  ] as const)
    expect({ act, answer: may(pool, who, { act, thing }) }).toEqual({ act, answer: "allowed" });
});

test("it is the pool's first run machine where the values are the same", () => {
  const alike: Table = {
    PoolName: "acme-pool",
    System: "linux-arm64",
    RunImage: text(POOL.RunImage),
    RunSize: "large",
    RunMinutes: 33,
    RunsAtOnce: 7,
    RunPrivileged: "yes",
    KeepLogsDays: 7,
    ImageRepositoryArns: arn.repository("pool-run"),
    ...NETWORK,
  };
  const name = "acme-pool-run-linux-arm64";
  const machine = (filled: Filled) => ({
    project: project(filled, name),
    door: door(filled, name),
    role: role(filled, name),
    doorRole: role(filled, `${name}-door`),
    policies: asker(filled, name).policies,
    log: resource(filled, "AWS::Logs::LogGroup", "LogGroupName", `/aws/codebuild/${name}`),
  });
  const first = machine(fill(template, { ...POOL, ...alike }));
  const second = machine(fill(more, { ...alike, Runner: "linux-arm64" }));
  expect(second).toEqual(first);
});

test("the parameters that both templates have are the same", () => {
  for (const [name, rule] of Object.entries(more.Parameters)) {
    if (name === "Runner") continue;
    const { Description: _, ...own } = rule;
    const { Description: __, ...pools } = template.Parameters[name] as Table;
    expect({ name, ...own }).toEqual({ name, ...pools });
  }
});

test("Runner is a name's last part", () => {
  const runner = (Runner: string) => () => fill(more, { ...RUN_MACHINE, Runner });
  for (const wrong of ["Java", "java-", "-java", "a_b", "*", "r".repeat(25)])
    expect(runner(wrong)).toThrow("Runner refuses");
  for (const right of ["linux-x64-java", "r".repeat(24), "a"]) expect(runner(right)).not.toThrow();
});
