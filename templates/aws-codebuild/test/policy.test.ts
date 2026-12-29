// The reader of policies, on small policies of its own.
import { describe, expect, test } from "bun:test";
import {
  type Asker,
  type Document,
  decide,
  type Named,
  type Statement,
  takes,
  type Values,
} from "./policy.ts";

const ME = "arn:aws:iam::111122223333:role/me";
const document = (...Statement: Statement[]): Document => ({ Version: "2012-10-17", Statement });
const allow = (more: Partial<Statement> = {}): Statement => ({
  Effect: "Allow",
  Action: "s3:GetObject",
  Resource: "arn:aws:s3:::b/*",
  ...more,
});
const deny = (more: Partial<Statement> = {}): Statement => ({ ...allow(more), Effect: "Deny" });
const me = (statements: Statement[], boundary?: Document): Asker => ({
  arn: ME,
  policies: [document(...statements)],
  ...(boundary === undefined ? {} : { boundary }),
});
const read = { act: "s3:GetObject", thing: "arn:aws:s3:::b/x" };
const on = (...statements: Statement[]): Named => ({
  covers: (thing) => thing.startsWith("arn:aws:s3:::b"),
  document: document(...statements),
});

describe("an allowance", () => {
  test("is needed", () => {
    expect(decide(me([]), read, [])).toBe("refused");
    expect(decide(me([allow()]), read, [])).toBe("allowed");
    expect(decide(me([allow()]), { ...read, act: "s3:PutObject" }, [])).toBe("refused");
    expect(decide(me([allow()]), { ...read, thing: "arn:aws:s3:::c/x" }, [])).toBe("refused");
  });
  test("takes an act in any case and by a wildcard, and a thing as it is written", () => {
    expect(decide(me([allow({ Action: "S3:get*" })]), read, [])).toBe("allowed");
    expect(decide(me([allow({ Resource: "arn:aws:s3:::B/*" })]), read, [])).toBe("refused");
    expect(decide(me([allow({ Resource: "arn:aws:s3:::b/?" })]), read, [])).toBe("allowed");
    expect(decide(me([allow({ Resource: "arn:aws:s3:::b/.?" })]), read, [])).toBe("refused");
  });
  test("comes from the thing's own policy too, where that names the role", () => {
    const named = on(allow({ Principal: { AWS: ME } }));
    const other = on(allow({ Principal: { AWS: `${ME}-other` } }));
    const account = on(allow({ Principal: { AWS: "arn:aws:iam::111122223333:root" } }));
    expect(decide(me([]), read, [named])).toBe("allowed");
    expect(decide(me([]), read, [other])).toBe("refused");
    expect(decide(me([]), read, [account])).toBe("refused");
  });
});

describe("a denial", () => {
  const everything = allow({ Action: "*", Resource: "*" });
  test("wins wherever it stands", () => {
    expect(decide(me([everything, deny()]), read, [])).toBe("refused");
    expect(decide(me([deny(), everything]), read, [])).toBe("refused");
    expect(decide(me([everything]), read, [on(deny({ Principal: "*" }))])).toBe("refused");
    expect(decide(me([everything], document(everything, deny())), read, [])).toBe("refused");
  });
  test("of another role's is not mine", () => {
    const other = on(deny({ Principal: { AWS: `${ME}-other` } }));
    expect(decide(me([everything]), read, [other])).toBe("allowed");
  });
  test("by NotAction and NotResource covers all but what it names", () => {
    const { Action: _, ...acts } = deny();
    const { Resource: __, ...things } = deny();
    const notRead = me([everything, { ...acts, NotAction: "s3:GetObject" }]);
    expect(decide(notRead, read, [])).toBe("allowed");
    expect(decide(notRead, { ...read, act: "s3:PutObject" }, [])).toBe("refused");
    const notHere = me([everything, { ...things, NotResource: "arn:aws:s3:::b/*" }]);
    expect(decide(notHere, read, [])).toBe("allowed");
    expect(decide(notHere, { ...read, thing: "arn:aws:s3:::c/x" }, [])).toBe("refused");
  });
});

test("a boundary narrows and gives nothing", () => {
  expect(decide(me([allow()], document()), read, [])).toBe("refused");
  expect(decide(me([allow()], document(allow())), read, [])).toBe("allowed");
  expect(decide(me([], document(allow())), read, [])).toBe("refused");
});

test("a key's own policy is needed beside the role's", () => {
  const sign = { act: "kms:Sign", thing: "k" };
  const mine = me([allow({ Action: "kms:Sign", Resource: "*" })]);
  const key = (...statements: Statement[]): Named => ({
    covers: (thing) => thing === "k",
    document: document(...statements),
    alone: true,
  });
  const by = (AWS: string) => key(allow({ Action: "kms:Sign", Resource: "*", Principal: { AWS } }));
  expect(decide(mine, sign, [key()])).toBe("refused");
  expect(decide(mine, sign, [by(ME)])).toBe("allowed");
  expect(decide(mine, sign, [by("arn:aws:iam::111122223333:root")])).toBe("allowed");
  expect(decide(me([]), sign, [by("arn:aws:iam::111122223333:root")])).toBe("refused");
  expect(decide(mine, sign, [by("arn:aws:iam::111122223333:role/other")])).toBe("refused");
});

describe("a variable", () => {
  const own = me([allow({ Resource: "arn:aws:s3:::b/${codebuild:buildArn}/*" })]);
  const ask = (thing: string, values: Values) =>
    decide(own, { ...read, thing: `arn:aws:s3:::b/${thing}`, values }, []);
  test("takes its value", () => {
    expect(ask("one/x", { "codebuild:buildArn": "one" })).toBe("allowed");
    expect(ask("two/x", { "codebuild:buildArn": "one" })).toBe("refused");
  });
  test("with no value matches nothing", () => {
    expect(ask("/x", {})).toBe("refused");
    expect(ask("${codebuild:buildArn}/x", {})).toBe("refused");
    const { Resource: _, ...rest } = deny();
    const denied = me([
      allow(),
      { ...rest, NotResource: "arn:aws:s3:::b/${codebuild:buildArn}/*" },
    ]);
    expect(decide(denied, read, [])).toBe("refused");
  });
  test("whose value holds a wildcard is that text alone", () => {
    expect(ask("two/x", { "codebuild:buildArn": "*" })).toBe("refused");
  });
});

describe("a condition", () => {
  const cases: [string, Statement["Condition"], Values, "allowed" | "refused"][] = [
    ["StringEquals of its value", { StringEquals: { k: ["a", "b"] } }, { k: "b" }, "allowed"],
    ["StringEquals of another", { StringEquals: { k: "a" } }, { k: "b" }, "refused"],
    ["StringEquals of none", { StringEquals: { k: "a" } }, {}, "refused"],
    ["StringNotEquals of none", { StringNotEquals: { k: "a" } }, {}, "allowed"],
    ["StringLike", { StringLike: { k: "a/*" } }, { k: "a/b" }, "allowed"],
    ["StringNotLike", { StringNotLike: { k: "a/*" } }, { k: "a/b" }, "refused"],
    ["ArnLike by parts", { ArnLike: { k: "arn:*:s3:*:*:b" } }, { k: "arn:aws:s3:::b" }, "allowed"],
    ["ArnLike past a part", { ArnLike: { k: "arn:*:b" } }, { k: "arn:aws:s3:::b" }, "refused"],
    ["ArnNotEquals of its own", { ArnNotEquals: { "aws:PrincipalArn": ME } }, {}, "refused"],
    ["Bool", { Bool: { k: "true" } }, { k: "true" }, "allowed"],
    ["Bool of none", { Bool: { k: "false" } }, {}, "refused"],
    ["Null of none", { Null: { k: "true" } }, {}, "allowed"],
    ["Null of a value", { Null: { k: "true" } }, { k: "a" }, "refused"],
    ["two keys, one of which fails", { Bool: { k: "true", l: "true" } }, { k: "true" }, "refused"],
  ];
  for (const [what, Condition, values, answer] of cases)
    test(`${what} is ${answer}`, () => {
      const asking = me([allow({ Condition: Condition ?? {} })]);
      expect(decide(asking, { ...read, values }, [])).toBe(answer);
    });
  test("with an operator that the reader doesn't know fails", () => {
    const asking = me([allow({ Condition: { "ForAnyValue:StringEquals": { k: "a" } } })]);
    expect(() => decide(asking, read, [])).toThrow("ForAnyValue:StringEquals");
  });
});

test("a trust policy names who takes the role, and for what", () => {
  const trust = document({
    Effect: "Allow",
    Principal: { Service: "codebuild.amazonaws.com" },
    Action: "sts:AssumeRole",
    Condition: { ArnEquals: { "aws:SourceArn": "arn:aws:codebuild:r:a:project/p" } },
  });
  const by = (name: string, project: string) =>
    takes(
      trust,
      { kind: "Service", name },
      { "aws:SourceArn": `arn:aws:codebuild:r:a:project/${project}` },
    );
  expect(by("codebuild.amazonaws.com", "p")).toBe("allowed");
  expect(by("codebuild.amazonaws.com", "q")).toBe("refused");
  expect(by("states.amazonaws.com", "p")).toBe("refused");
});
