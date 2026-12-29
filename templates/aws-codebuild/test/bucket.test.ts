// The bucket: its settings, how long each folder is kept, and what its policy
// refuses everyone.
import { describe, expect, test } from "bun:test";
import {
  ADMINISTRATOR,
  arn,
  asker,
  at,
  fill,
  list,
  load,
  may,
  ofType,
  POOL,
  type Table,
  table,
} from "./pool.ts";

const template = load("pool.yaml");
const pool = fill(template, POOL);
const bucket = arn.bucket("acme-pool");
const properties = pool.resources.Bucket?.properties as Table;
const build = arn.build("acme-pool-release");

test("the bucket is closed and encrypted", () => {
  expect(properties.PublicAccessBlockConfiguration).toEqual({
    BlockPublicAcls: true,
    BlockPublicPolicy: true,
    IgnorePublicAcls: true,
    RestrictPublicBuckets: true,
  });
  expect(at(properties, "OwnershipControls", "Rules", 0, "ObjectOwnership")).toBe(
    "BucketOwnerEnforced",
  );
  const encryption = at(properties, "BucketEncryption", "ServerSideEncryptionConfiguration", 0);
  expect(at(encryption, "ServerSideEncryptionByDefault", "SSEAlgorithm")).toBe("AES256");
});

test("each folder is kept for its own time, and applied/ for good", () => {
  const rules = (given: Table) =>
    list(at(fill(template, given).resources.Bucket?.properties, "LifecycleConfiguration", "Rules"));
  expect(rules(POOL)).toEqual([
    { Id: "in", Status: "Enabled", Prefix: "in/", ExpirationInDays: 1 },
    { Id: "runs", Status: "Enabled", Prefix: "runs/", ExpirationInDays: 14 },
    {
      Id: "unfinished-uploads",
      Status: "Enabled",
      AbortIncompleteMultipartUpload: { DaysAfterInitiation: 1 },
    },
  ]);
  expect(table(rules({ ...POOL, KeepRunsDays: 3 })[1]).ExpirationInDays).toBe(3);
});

test("each log is kept for 30 days", () => {
  const logs = ofType(pool, "AWS::Logs::LogGroup");
  expect(logs.length).toBe(3);
  for (const [, log] of logs) expect(log.properties.RetentionInDays).toBe(30);
});

test("a call over a plain connection is refused", () => {
  const starter = asker(pool, "acme-pool-starter");
  const read = { act: "s3:GetObject", thing: `${bucket}/in/x` };
  expect(may(pool, starter, read)).toBe("allowed");
  const plain = { "aws:SecureTransport": "false" };
  for (const act of ["s3:GetObject", "s3:PutObject"])
    for (const folder of ["in", "runs"])
      expect(may(pool, starter, { act, thing: `${bucket}/${folder}/x`, values: plain })).toBe(
        "refused",
      );
  const everyone = { act: "s3:ListBucket", thing: bucket, values: plain };
  expect(may(pool, ADMINISTRATOR, everyone)).toBe("refused");
});

describe("a write", () => {
  const whole = { "s3:ObjectCreationOperation": "true" };
  const once = { ...whole, "s3:if-none-match": "*" };
  const put = (thing: string, values: { [key: string]: string }, of = pool) =>
    may(of, ADMINISTRATOR, { act: "s3:PutObject", thing: `${bucket}/${thing}`, values });
  test("under in/ and runs/ needs its condition", () => {
    for (const folder of ["in", "runs"]) {
      expect(put(`${folder}/x`, whole)).toBe("refused");
      expect(put(`${folder}/x`, once)).toBe("allowed");
    }
  });
  test("of an upload's part needs none", () => {
    for (const folder of ["in", "runs"])
      expect(put(`${folder}/x`, { "s3:ObjectCreationOperation": "false" })).toBe("allowed");
  });
  test("of an installation's line is let through with If-Match", () => {
    const release = asker(pool, "acme-pool-release");
    const line = { act: "s3:PutObject", thing: `${bucket}/applied/r/shop.staging.json` };
    const values = { ...whole, "s3:if-match": '"etag"', "codebuild:buildArn": build };
    expect(may(pool, release, { ...line, values })).toBe("allowed");
  });
  test("with no denial of the bucket's would pass, which the test sees", () => {
    const copy = structuredClone(template);
    const document = table(at(copy.Resources, "BucketPolicy", "Properties", "PolicyDocument"));
    document.Statement = list(document.Statement).filter(
      (one) => table(one).Sid !== "EachFileOnce",
    );
    expect(put("in/x", whole, fill(copy, POOL))).toBe("allowed");
  });
});

test("the bucket outlives its stack", () => {
  expect(pool.resources.Bucket?.beside).toMatchObject({
    DeletionPolicy: "Retain",
    UpdateReplacePolicy: "Retain",
  });
});
