// The choices of a team: no release machine, a boundary, its own network, and
// images of its own registry.
import { describe, expect, test } from "bun:test";
import type { Document, Values } from "./policy.ts";
import {
  ACCOUNT,
  arn,
  asker,
  EVERYTHING,
  type Filled,
  fill,
  load,
  may,
  NETWORK,
  ofType,
  POOL,
  RUN_MACHINE,
  type Table,
} from "./pool.ts";

const template = load("pool.yaml");
const TEMPLATES = [
  { file: "pool.yaml", template, given: POOL },
  { file: "run-machine.yaml", template: load("run-machine.yaml"), given: RUN_MACHINE },
] as const;
const machines = (filled: Filled) =>
  ofType(filled, "AWS::CodeBuild::Project").map(([, { properties }]) => String(properties.Name));

describe("Release no", () => {
  // `fill` fails on a reference to a thing that is not made.
  const alone = fill(template, { ...POOL, Release: "no" });
  test("makes the run and the sign machine alone", () => {
    const names = ["acme-pool-run-linux-x64", "acme-pool-sign"];
    expect(machines(alone).sort()).toEqual(names);
    const doors = ofType(alone, "AWS::StepFunctions::StateMachine");
    expect(doors.map(([, door]) => String(door.properties.StateMachineName)).sort()).toEqual(names);
    expect(ofType(alone, "AWS::KMS::Key").map(([key]) => key)).toEqual(["ChecksKey"]);
    expect(ofType(alone, "AWS::KMS::Alias")).toHaveLength(1);
    expect(ofType(alone, "AWS::Logs::LogGroup")).toHaveLength(2);
    expect(ofType(alone, "AWS::SecretsManager::Secret")).toHaveLength(1);
  });
  test("leaves no name of a release machine", () => {
    const { parameters: _, ...made } = alone;
    expect(JSON.stringify(made)).not.toMatch(/acme-pool-release|acme-pool-versions|TIMBER_/);
    expect(Object.keys(alone.outputs).filter((name) => name.startsWith("Versions"))).toEqual([]);
  });
});

describe("PermissionsBoundary", () => {
  const boundary = `arn:aws:iam::${ACCOUNT}:policy/boundary`;
  for (const { file, template, given } of TEMPLATES)
    test(`is on every role of ${file}, or on none`, () => {
      const of = (more: Table) =>
        ofType(fill(template, { ...given, ...more }), "AWS::IAM::Role").map(
          ([, { properties }]) => properties.PermissionsBoundary,
        );
      const bound = of({ PermissionsBoundary: boundary });
      expect(bound.length).toBe(file === "pool.yaml" ? 7 : 2);
      expect(new Set(bound)).toEqual(new Set([boundary]));
      expect(of({}).filter((one) => one !== undefined)).toEqual([]);
    });
  test("narrows what a role may do", () => {
    const filled = fill(template, { ...POOL, PermissionsBoundary: boundary });
    const nothingOfStates: Document = {
      Version: "2012-10-17",
      Statement: [{ Effect: "Allow", NotAction: "states:*", Resource: "*" }],
    };
    const start = { act: "states:StartExecution", thing: arn.door("acme-pool-sign") };
    const by = (document: Document) =>
      may(filled, asker(filled, "acme-pool-starter", { [boundary]: document }), start);
    expect(by(EVERYTHING)).toBe("allowed");
    expect(by(nothingOfStates)).toBe("refused");
  });
});

describe("a network of the team's", () => {
  const use = (subnet: string, service = "codebuild.amazonaws.com") => ({
    act: "ec2:CreateNetworkInterfacePermission",
    thing: `arn:aws:ec2:us-west-2:${ACCOUNT}:network-interface/eni-0a1b2c3d`,
    values: {
      "ec2:Subnet": `arn:aws:ec2:us-west-2:${ACCOUNT}:subnet/${subnet}`,
      "ec2:AuthorizedService": service,
    } satisfies Values,
  });
  const make = { act: "ec2:CreateNetworkInterface", thing: "*" };
  for (const { file, template, given } of TEMPLATES) {
    test(`is each machine's of ${file}`, () => {
      const filled = fill(template, { ...given, ...NETWORK });
      for (const [, { properties }] of ofType(filled, "AWS::CodeBuild::Project"))
        expect(properties.VpcConfig).toEqual({
          VpcId: "vpc-0a1b2c3d",
          Subnets: ["subnet-0a1b2c3d", "subnet-0a1b2c3e"],
          SecurityGroupIds: ["sg-0a1b2c3d"],
        });
      for (const name of machines(filled)) {
        const who = asker(filled, name);
        expect(may(filled, who, make)).toBe("allowed");
        expect(may(filled, who, use("subnet-0a1b2c3d"))).toBe("allowed");
        expect(may(filled, who, use("subnet-0a1b2c3e"))).toBe("allowed");
        expect(may(filled, who, use("subnet-0a1b2c3f"))).toBe("refused");
        expect(may(filled, who, use("subnet-0a1b2c3d", "ec2.amazonaws.com"))).toBe("refused");
      }
    });
    test(`is none of ${file} where none is given`, () => {
      const filled = fill(template, given);
      for (const [, { properties }] of ofType(filled, "AWS::CodeBuild::Project"))
        expect(properties.VpcConfig).toBeUndefined();
      for (const name of machines(filled)) {
        expect(may(filled, asker(filled, name), make)).toBe("refused");
        expect(may(filled, asker(filled, name), use("subnet-0a1b2c3d"))).toBe("refused");
      }
    });
    test(`is refused in ${file} where one of the three is missing`, () => {
      for (const name of Object.keys(NETWORK)) {
        const { [name]: one, ...two } = NETWORK;
        for (const some of [two, { [name]: one as string }])
          expect(() => fill(template, { ...given, ...some })).toThrow(
            "VpcSubnetsAndSecurityGroupsGoTogether",
          );
      }
    });
  }
});

describe("ImageRepositoryArns", () => {
  const own = arn.repository("pool-images/run");
  const fetch = (thing: string) => ({ act: "ecr:BatchGetImage", thing });
  for (const { file, template, given } of TEMPLATES)
    test(`gives each machine of ${file} its images and no more`, () => {
      const filled = fill(template, { ...given, ImageRepositoryArns: own });
      const none = fill(template, given);
      for (const name of machines(filled)) {
        const who = asker(filled, name);
        expect(may(filled, who, fetch(own))).toBe("allowed");
        expect(may(filled, who, { act: "ecr:GetAuthorizationToken", thing: "*" })).toBe("allowed");
        expect(may(filled, who, fetch(arn.repository("pool-images/other")))).toBe("refused");
        expect(may(filled, who, { act: "ecr:PutImage", thing: own })).toBe("refused");
        expect(may(none, asker(none, name), fetch(own))).toBe("refused");
      }
    });
  test("says that no such repository may lie under RegistryRoot", () => {
    for (const { template } of TEMPLATES)
      expect(String(template.Parameters.ImageRepositoryArns?.Description)).toMatch(
        /none may lie under (the pool's )?RegistryRoot/,
      );
  });
  test("takes no pattern for a repository", () => {
    for (const wide of ["*", arn.repository("*")])
      expect(() => fill(template, { ...POOL, ImageRepositoryArns: wide })).toThrow(
        "ImageRepositoryArns refuses",
      );
  });
});
