// The two keys, and the secret that holds the App's key.
import { describe, expect, test } from "bun:test";
import {
  ADMINISTRATOR,
  arn,
  asker,
  at,
  fill,
  load,
  may,
  ofType,
  POOL,
  type Table,
  table,
} from "./pool.ts";

const template = load("pool.yaml");
const pool = fill(template, POOL);
const ROLES = ["run-linux-x64", "sign", "release", "starter"].map((name) => `acme-pool-${name}`);
const DOORS = ["run-linux-x64", "sign", "release"].map((name) => `acme-pool-${name}-door`);
const DIGEST = { "kms:SigningAlgorithm": "ECDSA_SHA_256", "kms:MessageType": "DIGEST" };
const KEYS = [
  { key: "ChecksKey", alias: "alias/acme-pool-checks", signer: "acme-pool-sign" },
  { key: "VersionsKey", alias: "alias/acme-pool-versions", signer: "acme-pool-release" },
] as const;

for (const { key, alias, signer } of KEYS)
  describe(alias, () => {
    const thing = arn.key(key);
    const sign = (who: string, values: { [name: string]: string } = DIGEST) =>
      may(pool, asker(pool, who), { act: "kms:Sign", thing, values });

    test("is a P-256 key that signs, with its alias", () => {
      expect(pool.resources[key]?.properties).toMatchObject({
        KeySpec: "ECC_NIST_P256",
        KeyUsage: "SIGN_VERIFY",
      });
      const aliases = ofType(pool, "AWS::KMS::Alias").map(([, one]) => one.properties);
      expect(aliases).toContainEqual({ AliasName: alias, TargetKeyId: thing.split("/")[1] ?? "" });
    });
    test("lets one role sign, a digest with one algorithm", () => {
      for (const who of [...ROLES, ...DOORS])
        expect({ who, answer: sign(who) }).toEqual({
          who,
          answer: who === signer ? "allowed" : "refused",
        });
      expect(sign(signer, { ...DIGEST, "kms:MessageType": "RAW" })).toBe("refused");
      expect(sign(signer, { ...DIGEST, "kms:SigningAlgorithm": "ECDSA_SHA_384" })).toBe("refused");
    });
    test("lets an administrator manage it, and neither sign nor grant", () => {
      const ask = (act: string) => may(pool, ADMINISTRATOR, { act, thing, values: DIGEST });
      for (const act of ["kms:PutKeyPolicy", "kms:DescribeKey", "kms:ScheduleKeyDeletion"])
        expect(ask(act)).toBe("allowed");
      for (const act of ["kms:Sign", "kms:CreateGrant"]) expect(ask(act)).toBe("refused");
    });
    test("outlives its stack", () => {
      expect(pool.resources[key]?.beside).toMatchObject({
        DeletionPolicy: "Retain",
        UpdateReplacePolicy: "Retain",
      });
    });
    test("that hands the account every act is seen", () => {
      const copy = structuredClone(template);
      const first = at(copy.Resources, key, "Properties", "KeyPolicy", "Statement", 0) as Table;
      first.Action = "kms:*";
      const question = { act: "kms:Sign", thing, values: DIGEST };
      expect(may(fill(copy, POOL), ADMINISTRATOR, question)).toBe("allowed");
    });
  });

describe("the App's secret", () => {
  const read = { act: "secretsmanager:GetSecretValue", thing: arn.secret("acme-pool") };
  test("is read by the sign and the release role alone", () => {
    for (const who of [...ROLES, ...DOORS])
      expect({ who, answer: may(pool, asker(pool, who), read) }).toEqual({
        who,
        answer: ["acme-pool-sign", "acme-pool-release"].includes(who) ? "allowed" : "refused",
      });
    expect(may(pool, ADMINISTRATOR, read)).toBe("refused");
    expect(may(pool, ADMINISTRATOR, { ...read, act: "secretsmanager:PutSecretValue" })).toBe(
      "allowed",
    );
  });
  test("with no policy of its own is seen", () => {
    const copy = structuredClone(template);
    delete copy.Resources.ForgeAppSecretPolicy;
    expect(may(fill(copy, POOL), ADMINISTRATOR, read)).toBe("allowed");
  });
  test("holds no value in the template", () => {
    const secret = table(pool.resources.ForgeAppSecret?.properties);
    expect(Object.keys(secret).sort()).toEqual(["Description", "Name"]);
    for (const [name, rule] of Object.entries(template.Parameters)) {
      expect(rule.NoEcho).toBeUndefined();
      expect(name).not.toMatch(/secret|token|password|privatekey/i);
    }
  });
});
