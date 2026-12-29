// What the stack tells whoever lets a repository into the pool.
import { expect, test } from "bun:test";
import { arn, fill, load, POOL } from "./pool.ts";

const command = (key: string) =>
  `aws kms get-public-key --region us-west-2 --key-id ${key} --query PublicKey --output text`;
const checks = {
  ChecksKeyArn: arn.key("ChecksKey"),
  ChecksKeyPublicHalf: command(arn.key("ChecksKey")),
  StarterRoleArn: arn.role("acme-pool-starter"),
  ForgeAppSecretName: "acme-pool/forge-app",
};

test("the outputs of acme-pool", () => {
  expect(fill(load("pool.yaml"), POOL).outputs).toEqual({
    ...checks,
    VersionsKeyArn: arn.key("VersionsKey"),
    VersionsKeyPublicHalf: command(arn.key("VersionsKey")),
  });
});

test("the outputs of a pool that releases nothing", () => {
  expect(fill(load("pool.yaml"), { ...POOL, Release: "no" }).outputs).toEqual(checks);
});
