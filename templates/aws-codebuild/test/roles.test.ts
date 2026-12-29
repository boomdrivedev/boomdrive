// What the starter, the run, the sign and the release role may do, and what
// each may never do.
import { describe, expect, test } from "bun:test";
import type { Asker, Document, Values } from "./policy.ts";
import { takes } from "./policy.ts";
import {
  ACCOUNT,
  arn,
  asker,
  at,
  EVERYTHING,
  fill,
  list,
  load,
  may,
  NETWORK,
  ofType,
  POOL,
  RUN_MACHINE,
  role,
  type Table,
  table,
} from "./pool.ts";

const template = load("pool.yaml");
const pool = fill(template, POOL);
const more = fill(load("run-machine.yaml"), RUN_MACHINE);
const [RUN, SIGN, RELEASE, STARTER, JAVA] = [
  "run-linux-x64",
  "sign",
  "release",
  "starter",
  "run-linux-x64-java",
].map((name) => `acme-pool-${name}`) as [string, string, string, string, string];
const MACHINES = [RUN, SIGN, RELEASE];

const bucket = arn.bucket("acme-pool");
const secret = arn.secret("acme-pool");
const [checks, versions] = [arn.key("ChecksKey"), arn.key("VersionsKey")];
const repository = arn.repository("acme/shop");
const DIGEST = { "kms:SigningAlgorithm": "ECDSA_SHA_256", "kms:MessageType": "DIGEST" };
const ONCE = { "s3:ObjectCreationOperation": "true", "s3:if-none-match": "*" };

type Ask = readonly [act: string, thing: string, values?: Values];
/** Holds each of `asks` to `answer`, all at once, so a failure names each. */
const holds = (who: Asker, answer: "allowed" | "refused", asks: readonly Ask[], of = pool) => {
  const answered = asks.map(([act, thing, values]) => ({
    act,
    thing,
    answer: may(of, who, { act, thing, ...(values === undefined ? {} : { values }) }),
  }));
  expect(answered.filter((one) => one.answer !== answer)).toEqual([]);
};
const PULL = ["ecr:BatchCheckLayerAvailability", "ecr:BatchGetImage", "ecr:GetDownloadUrlForLayer"];
const PUSH = [
  "ecr:InitiateLayerUpload",
  "ecr:UploadLayerPart",
  "ecr:CompleteLayerUpload",
  "ecr:PutImage",
];

/** What changes the pool, which no role of it may do. */
const CHANGES: readonly Ask[] = [
  ...[...MACHINES, JAVA].flatMap((name): Ask[] => [
    ["codebuild:UpdateProject", arn.project(name)],
    ["codebuild:DeleteProject", arn.project(name)],
    ["states:UpdateStateMachine", arn.door(name)],
    ["states:DeleteStateMachine", arn.door(name)],
    ["logs:DeleteLogGroup", arn.log(name)],
  ]),
  ...[...MACHINES, STARTER, `${SIGN}-door`].flatMap((name): Ask[] => [
    ["iam:PutRolePolicy", arn.role(name)],
    ["iam:UpdateAssumeRolePolicy", arn.role(name)],
    ["iam:PassRole", arn.role(name)],
    ["sts:AssumeRole", arn.role(name)],
  ]),
  ...[checks, versions].flatMap((key): Ask[] => [
    ["kms:PutKeyPolicy", key],
    ["kms:CreateGrant", key],
    ["kms:ScheduleKeyDeletion", key],
  ]),
  ["s3:PutBucketPolicy", bucket],
  ["s3:DeleteBucketPolicy", bucket],
  ["s3:PutLifecycleConfiguration", bucket],
  ["s3:DeleteObject", `${bucket}/applied/x`],
  ["secretsmanager:PutResourcePolicy", secret],
  ["secretsmanager:PutSecretValue", secret],
];
const STARTS: readonly Ask[] = [...MACHINES, JAVA].flatMap((name): Ask[] => [
  ["codebuild:StartBuild", arn.project(name)],
  ["codebuild:RetryBuild", arn.project(name)],
]);
const DOORS: readonly Ask[] = [...MACHINES, JAVA].map((name) => [
  "states:StartExecution",
  arn.door(name),
]);

describe("a build's own folder", () => {
  for (const [filled, name] of [
    [pool, RUN],
    [pool, SIGN],
    [pool, RELEASE],
    [more, JAVA],
  ] as const) {
    // run-machine.yaml has no bucket, so pool.yaml's policy judges both.
    const who = asker(filled, name);
    const own = arn.build(name);
    const other = arn.build(name, "5f0c1a2b-0000-4000-8000-00000000000b");
    const values = { ...ONCE, "codebuild:buildArn": own };
    test(`is the one place in runs/ where ${name} writes`, () => {
      holds(who, "allowed", [
        ["s3:PutObject", `${bucket}/runs/${own}/x`, values],
        ["s3:AbortMultipartUpload", `${bucket}/runs/${own}/x`, values],
      ]);
      holds(who, "refused", [
        ["s3:PutObject", `${bucket}/runs/${other}/x`, values],
        ["s3:PutObject", `${bucket}/runs/x`, values],
        ["s3:PutObject", `${bucket}/in/x`, values],
      ]);
    });
    test(`is none for ${name} where AWS gives no build's ARN`, () => {
      holds(who, "refused", [
        ["s3:PutObject", `${bucket}/runs/${own}/x`, ONCE],
        ["s3:PutObject", `${bucket}/runs//x`, ONCE],
      ]);
    });
    test(`has a log of its own beside it for ${name}`, () => {
      holds(who, "allowed", [["logs:PutLogEvents", arn.log(name)]]);
      holds(who, "refused", [
        ["logs:PutLogEvents", arn.log(name === SIGN ? RUN : SIGN)],
        ["logs:DeleteLogGroup", arn.log(name)],
      ]);
    });
  }
  test("that a role writes past is seen", () => {
    const copy = structuredClone(template);
    const statements = at(
      copy.Resources,
      "MachinePolicy",
      "Properties",
      "PolicyDocument",
      "Statement",
    );
    const own = table(list(statements)[0]);
    expect(own.Sid).toBe("ItsOwnFolder");
    own.Resource = `${bucket}/runs/*`;
    const changed = fill(copy, POOL);
    const values = { ...ONCE, "codebuild:buildArn": arn.build(RUN) };
    const past: Ask = ["s3:PutObject", `${bucket}/runs/${arn.build(SIGN)}/x`, values];
    holds(asker(changed, RUN), "allowed", [past], changed);
    // The bucket's own policy holds the release role there all the same.
    holds(asker(changed, RELEASE), "refused", [past], changed);
  });
});

test("each machine's role is taken by CodeBuild alone, for its own project", () => {
  for (const [filled, name] of [
    [pool, RUN],
    [pool, SIGN],
    [pool, RELEASE],
    [more, JAVA],
  ] as const) {
    const trust = role(filled, name).AssumeRolePolicyDocument as unknown as Document;
    const by = (service: string, source: string, account = ACCOUNT) =>
      takes(
        trust,
        { kind: "Service", name: service },
        { "aws:SourceArn": source, "aws:SourceAccount": account },
      );
    expect(by("codebuild.amazonaws.com", arn.project(name))).toBe("allowed");
    expect(by("codebuild.amazonaws.com", arn.project("other"))).toBe("refused");
    expect(by("codebuild.amazonaws.com", arn.project(name), "another")).toBe("refused");
    expect(by("states.amazonaws.com", arn.project(name))).toBe("refused");
    expect(takes(trust, { kind: "AWS", name: arn.role("builds") })).toBe("refused");
  }
});

describe("the starter role", () => {
  const who = asker(pool, STARTER);
  test("is taken by StarterPrincipals alone, for an hour at most", () => {
    const trust = role(pool, STARTER).AssumeRolePolicyDocument as unknown as Document;
    expect(takes(trust, { kind: "AWS", name: arn.role("builds") })).toBe("allowed");
    expect(takes(trust, { kind: "AWS", name: arn.role("other") })).toBe("refused");
    expect(takes(trust, { kind: "Service", name: "codebuild.amazonaws.com" })).toBe("refused");
    expect(role(pool, STARTER).MaxSessionDuration).toBe(3600);
  });
  test("starts the doors and reads how a start went", () => {
    holds(who, "allowed", [
      ...DOORS,
      ...[...MACHINES, JAVA].flatMap((name): Ask[] => [
        ["states:DescribeExecution", arn.execution(name, "x")],
        ["codebuild:BatchGetBuilds", arn.project(name)],
        ["codebuild:BatchGetProjects", arn.project(name)],
      ]),
      ["codebuild:StopBuild", arn.project(RUN)],
      ["codebuild:StopBuild", arn.project(JAVA)],
      ["s3:PutObject", `${bucket}/in/x`, ONCE],
      ["s3:GetObject", `${bucket}/in/x`],
      ["s3:GetObject", `${bucket}/runs/${arn.build(SIGN)}/signed-result.json`],
      ...[checks, versions].flatMap((key): Ask[] => [
        ["kms:GetPublicKey", key],
        ["kms:DescribeKey", key],
      ]),
    ]);
  });
  test("does nothing else", () => {
    holds(who, "refused", [
      ...STARTS,
      ...CHANGES,
      ["codebuild:StopBuild", arn.project(SIGN)],
      ["codebuild:StopBuild", arn.project(RELEASE)],
      ["s3:PutObject", `${bucket}/runs/x`, ONCE],
      ["s3:PutObject", `${bucket}/applied/x`, ONCE],
      ["s3:GetObject", `${bucket}/applied/x`],
      ["s3:ListBucket", bucket],
      ["kms:Sign", checks, DIGEST],
      ["kms:Sign", versions, DIGEST],
      ["secretsmanager:GetSecretValue", secret],
      ["states:StartExecution", arn.door("acme-pool-b-sign")],
      ["states:StopExecution", arn.execution(RUN, "x")],
      ["ecr:PutImage", repository],
    ]);
  });
});

describe("a run machine's role", () => {
  for (const [filled, name] of [
    [pool, RUN],
    [more, JAVA],
  ] as const)
    test(`${name} reaches its own run and no other`, () => {
      const values = { "codebuild:buildArn": arn.build(name) };
      holds(asker(filled, name), "refused", [
        ["s3:GetObject", `${bucket}/in/x`, values],
        ["s3:GetObject", `${bucket}/runs/${arn.build(name)}/x`, values],
        ["s3:GetObject", `${bucket}/applied/x`, values],
        ["s3:ListBucket", bucket, values],
        ["kms:Sign", checks, DIGEST],
        ["kms:Sign", versions, DIGEST],
        ["kms:GetPublicKey", checks],
        ["secretsmanager:GetSecretValue", secret],
        ...[...PULL, ...PUSH].map((act): Ask => [act, repository]),
        ["ecr:GetAuthorizationToken", "*"],
        ["codebuild:BatchGetBuilds", arn.project(name)],
        ["codebuild:StopBuild", arn.project(name)],
        ...STARTS,
        ...DOORS,
        ...CHANGES,
      ]);
    });
});

/** What the sign and the release role may alike. */
const REGISTRY: readonly Ask[] = [
  ["ecr:GetAuthorizationToken", "*"],
  ...[...PULL, ...PUSH].map((act): Ask => [act, repository]),
];
const NOT_THIS_REGISTRY: readonly Ask[] = [...PULL, ...PUSH].flatMap((act): Ask[] => [
  [act, arn.repository("acme-other/files")],
  [act, arn.repository("acme")],
  [act, arn.repository("acme/shop", "another")],
]);

describe("the sign machine's role", () => {
  const who = asker(pool, SIGN);
  const values = { ...ONCE, "codebuild:buildArn": arn.build(SIGN) };
  test("reads a run, signs with the key for checks and writes the registry", () => {
    holds(who, "allowed", [
      ["s3:GetObject", `${bucket}/in/x`],
      ["s3:GetObject", `${bucket}/runs/${arn.build(RUN)}/sluice-run.zip`],
      ...[RUN, JAVA].flatMap((name): Ask[] => [
        ["codebuild:BatchGetBuilds", arn.project(name)],
        ["codebuild:BatchGetProjects", arn.project(name)],
      ]),
      ["kms:Sign", checks, DIGEST],
      ["kms:GetPublicKey", checks],
      ["kms:DescribeKey", checks],
      ["secretsmanager:GetSecretValue", secret],
      ...REGISTRY,
    ]);
  });
  test("deploys nothing and changes nothing", () => {
    holds(who, "refused", [
      ["kms:Sign", versions, DIGEST],
      ["kms:Sign", checks, { ...DIGEST, "kms:MessageType": "RAW" }],
      ["s3:GetObject", `${bucket}/applied/x`],
      ["s3:PutObject", `${bucket}/applied/x`, values],
      ["s3:ListBucket", bucket],
      ["ecr:DeleteRepository", repository],
      ["codebuild:StopBuild", arn.project(RUN)],
      ...NOT_THIS_REGISTRY,
      ...STARTS,
      ...DOORS,
      ...CHANGES,
    ]);
  });
});

describe("the release machine's role", () => {
  const deploy = `arn:aws:iam::${ACCOUNT}:policy/deploy`;
  const wide = fill(template, { ...POOL, DeployPolicies: deploy });
  const values = { ...ONCE, "codebuild:buildArn": arn.build(RELEASE) };
  const may_: readonly Ask[] = [
    ["s3:GetObject", `${bucket}/in/x`],
    ["s3:GetObject", `${bucket}/applied/x`],
    ["s3:PutObject", `${bucket}/applied/x`, values],
    ["s3:ListBucket", bucket, { "s3:prefix": "applied/x" }],
    ["codebuild:BatchGetBuilds", arn.project(RELEASE)],
    ["kms:Sign", versions, DIGEST],
    ["kms:GetPublicKey", versions],
    ["kms:DescribeKey", versions],
    ["secretsmanager:GetSecretValue", secret],
    ...REGISTRY,
  ];
  const never: readonly Ask[] = [
    ["kms:Sign", checks, DIGEST],
    ["s3:PutObject", `${bucket}/runs/${arn.build(RUN)}/x`, values],
    ["s3:PutObject", `${bucket}/runs/${arn.build(RELEASE)}/x`, ONCE],
    ["s3:PutObject", `${bucket}/in/x`, values],
    ...STARTS,
    ...DOORS,
    ...CHANGES,
  ];
  test("reads the records, signs versions and writes the last moves", () => {
    holds(asker(pool, RELEASE), "allowed", may_);
  });
  test("changes nothing of the pool", () => {
    holds(asker(pool, RELEASE), "refused", [
      ...never,
      ...NOT_THIS_REGISTRY,
      ["s3:GetObject", `${bucket}/runs/x`],
      ["s3:ListBucket", bucket, { "s3:prefix": "runs/" }],
      ["codebuild:BatchGetBuilds", arn.project(RUN)],
      ["ecs:UpdateService", "arn:aws:ecs:us-west-2:another:service/shop"],
    ]);
  });
  test("deploys by DeployPolicies, and changes nothing of the pool whatever they allow", () => {
    const who = asker(wide, RELEASE, { [deploy]: EVERYTHING });
    holds(
      who,
      "allowed",
      [
        ...may_,
        ["ecs:UpdateService", "arn:aws:ecs:us-west-2:another:service/shop"],
        ["s3:PutObject", "arn:aws:s3:::the-teams-site/index.html", values],
      ],
      wide,
    );
    holds(who, "refused", never, wide);
    holds(
      who,
      "refused",
      [
        [
          "cloudformation:UpdateStack",
          `arn:aws:cloudformation:us-west-2:${ACCOUNT}:stack/acme/1234abcd-12ab-34cd-56ef-1234567890ab`,
        ],
        ["states:AnActOfNextYear", arn.door(SIGN)],
        ["codebuild:AnActOfNextYear", arn.project(SIGN)],
      ],
      wide,
    );
  });
  test("with no denial is seen", () => {
    const copy = structuredClone(template);
    delete copy.Resources.ReleaseNever;
    delete (table(copy.Resources.ReleaseProject) as Table).DependsOn;
    const open = fill(copy, { ...POOL, DeployPolicies: deploy });
    const who = asker(open, RELEASE, { [deploy]: EVERYTHING });
    holds(who, "allowed", [...STARTS, ...DOORS], open);
  });
});

// AWS takes 10,240 characters of policies that stand in one role.
test("the policies of each role fit in it", () => {
  const filled = fill(template, {
    ...POOL,
    ...NETWORK,
    PoolName: "a".repeat(30),
    ImageRepositoryArns: arn.repository("pool-run"),
  });
  for (const [, { properties }] of ofType(filled, "AWS::IAM::Role")) {
    const name = String(properties.RoleName);
    const size = asker(filled, name)
      .policies.map((one) => JSON.stringify(one))
      .join("").length;
    expect({ name, fits: size <= 10_000 }).toEqual({ name, fits: true });
  }
});
