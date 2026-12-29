// The reader of templates, on small templates of its own.
import { describe, expect, test } from "bun:test";
import { ACCOUNT, fill, type Json, type Table, type Template } from "./pool.ts";

const template = (more: Partial<Template>): Template => ({
  Parameters: {
    Name: { Type: "String", AllowedPattern: "[a-z]+", MaxLength: 5 },
    Size: { Type: "String", Default: "small", AllowedValues: ["small", "large"] },
    Days: { Type: "Number", Default: 14, MinValue: 1, MaxValue: 30 },
    Arns: { Type: "CommaDelimitedList", Default: "", AllowedPattern: "^(arn:.+)?$" },
  },
  Conditions: {
    IsLarge: { "Fn::Equals": [{ Ref: "Size" }, "large"] },
    HasArns: { "Fn::Not": [{ "Fn::Equals": [{ "Fn::Join": ["", { Ref: "Arns" }] }, ""] }] },
    Either: { "Fn::Or": [{ Condition: "IsLarge" }, { Condition: "HasArns" }] },
    Both: { "Fn::And": [{ Condition: "IsLarge" }, { Condition: "HasArns" }] },
  },
  Mappings: { Sizes: { small: { Compute: "S" }, large: { Compute: "L" } } },
  Resources: {},
  ...more,
});
const bucket = (properties: Table, more: Table = {}): Template["Resources"] => ({
  Bucket: { Type: "AWS::S3::Bucket", Properties: { BucketName: "b", ...properties }, ...more },
});
const value = (body: Json, given: Table = {}) =>
  fill(template({ Resources: bucket({ Value: body }) }), { Name: "acme", ...given }).resources
    .Bucket?.properties.Value;

describe("a parameter", () => {
  const cases: [string, Table, string][] = [
    ["an unknown name", { Other: "x" }, "no parameter Other"],
    ["a text beside its pattern", { Name: "Acme" }, "the pattern"],
    ["a text that its pattern matches in part", { Name: "a-c" }, "the pattern"],
    ["a text that is too long", { Name: "abcdef" }, "longer than 5"],
    ["a value off its list", { Size: "huge" }, "none of small, large"],
    ["a number below its least", { Days: 0 }, "less than 1"],
    ["a number above its most", { Days: 31 }, "more than 30"],
    ["a text for a number", { Days: "many" }, "no number"],
    ["one item of a list beside its pattern", { Arns: "arn:a,b" }, "the pattern"],
  ];
  for (const [what, given, why] of cases)
    test(`refuses ${what}`, () => {
      expect(() => fill(template({}), { Name: "acme", ...given })).toThrow(why);
    });
  test("with no value and no default is refused", () => {
    expect(() => fill(template({}), {})).toThrow("Name has no value");
  });
});

describe("an intrinsic", () => {
  test("is worked out", () => {
    expect(value({ Ref: "Name" })).toBe("acme");
    expect(value({ "Fn::Sub": "arn:${AWS::Partition}:${AWS::AccountId}:${Name}" })).toBe(
      `arn:aws:${ACCOUNT}:acme`,
    );
    expect(value({ "Fn::Sub": "${!codebuild:buildArn}/${Bucket.Arn}" })).toBe(
      "${codebuild:buildArn}/arn:aws:s3:::b",
    );
    expect(value({ "Fn::Sub": ["${Own}-${Name}", { Own: { Ref: "Size" } }] })).toBe("small-acme");
    expect(value({ "Fn::FindInMap": ["Sizes", { Ref: "Size" }, "Compute"] })).toBe("S");
    expect(value({ "Fn::Split": [",", "a,b"] })).toEqual(["a", "b"]);
    expect(value({ "Fn::Join": ["-", ["a", { Ref: "Name" }]] })).toBe("a-acme");
    expect(value({ "Fn::GetAtt": ["Bucket", "Arn"] })).toBe("arn:aws:s3:::b");
  });
  test("chooses by a condition, and AWS::NoValue leaves nothing", () => {
    const either: Json = { "Fn::If": ["Either", "yes", { Ref: "AWS::NoValue" }] };
    expect(value(either)).toBeUndefined();
    expect(value(either, { Size: "large" })).toBe("yes");
    expect(value(either, { Arns: "arn:a" })).toBe("yes");
    expect(value(["a", either])).toEqual(["a"]);
    const both: Json = { "Fn::If": ["Both", "yes", "no"] };
    expect(value(both, { Size: "large" })).toBe("no");
    expect(value(both, { Size: "large", Arns: "arn:a" })).toBe("yes");
  });
  test("that the reader doesn't know fails", () => {
    expect(() => value({ "Fn::Base64": "x" })).toThrow("doesn't know Fn::Base64");
    expect(() => value({ "Fn::Base64": "x", other: 1 })).toThrow("Fn::Base64");
    expect(() => value({ Ref: "AWS::StackName" })).toThrow("doesn't know AWS::StackName");
    expect(() => value({ "Fn::GetAtt": ["Bucket", "DomainName"] })).toThrow("Bucket.DomainName");
  });
});

describe("a thing that is not made", () => {
  const with_ = (Value: Json, more: Table = {}) =>
    template({
      Resources: {
        ...bucket({ Value }, more),
        Key: {
          Type: "AWS::Logs::LogGroup",
          Condition: "IsLarge",
          Properties: { LogGroupName: "l" },
        },
      },
    });
  test("is left out", () => {
    expect(Object.keys(fill(with_("x"), { Name: "acme" }).resources)).toEqual(["Bucket"]);
  });
  test("fails what refers to it", () => {
    expect(() => fill(with_({ Ref: "Key" }), { Name: "acme" })).toThrow("Key is not made");
    expect(() => fill(with_("x", { DependsOn: "Key" }), { Name: "acme" })).toThrow("not made");
    expect(() => fill(with_({ Ref: "Kye" }), { Name: "acme" })).toThrow("no resource Kye");
    expect(
      fill(with_({ Ref: "Key" }), { Name: "acme", Size: "large" }).resources.Key,
    ).toBeDefined();
  });
});

test("a rule that fails is named", () => {
  const Rules = {
    LargeAlone: {
      Assertions: [
        { Assert: { "Fn::Equals": [{ Ref: "Size" }, "large"] }, AssertDescription: "it is large" },
      ],
    },
  };
  expect(() => fill(template({ Rules }), { Name: "acme" })).toThrow(
    "LargeAlone fails: it is large",
  );
  expect(() => fill(template({ Rules }), { Name: "acme", Size: "large" })).not.toThrow();
});

test("an output is worked out, and left out by its condition", () => {
  const Outputs = {
    Bucket: { Value: { "Fn::GetAtt": ["Bucket", "Arn"] } },
    Large: { Condition: "IsLarge", Value: "x" },
  };
  const filled = fill(template({ Resources: bucket({}), Outputs }), { Name: "acme" });
  expect(filled.outputs).toEqual({ Bucket: "arn:aws:s3:::b" });
});
