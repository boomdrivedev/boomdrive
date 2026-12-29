// A stand-in for the `aws` and `git` that prove.ts runs. It makes the pool of
// pool.yaml by the reader of pool.ts, and answers each right as the reader of
// policy.ts does. It fails on a call that it does not know. It shows nothing
// of AWS.
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { main, type Ran, type World } from "../prove.ts";
import type { Asker, Values } from "./policy.ts";
import {
  ACCOUNT,
  ADMINISTRATOR,
  arn,
  asker,
  at,
  DIGEST,
  door,
  type Filled,
  fill,
  given,
  type Json,
  load,
  may,
  project,
  REGION,
  type Table,
  table,
  text,
} from "./pool.ts";

/** AWS's answer that it did not do a thing. */
export class Code extends Error {
  constructor(readonly code: string) {
    super(`An error occurred (${code}) when calling the operation: no`);
  }
}

export type Words = { readonly [option: string]: string };
export interface Call {
  /** The service and the act, such as `kms sign`. */
  readonly act: string;
  readonly words: Words;
  /** Who asks: the administrator, the starter, or a machine of the pool by its project. */
  readonly who: string;
}
export interface Changes {
  /** Answers a call otherwise, throws a Code, or gives nothing to leave it be. */
  readonly answer?: (call: Call, pool: Pool) => unknown;
  /** The file of the repository's default branch, where it is not one that lets the pool in. */
  readonly policy?: string;
  /** What the build of a door comes to. */
  readonly build?: (machine: string, variables: Words) => Partial<Build> | undefined;
  /** Whether a person asks to stop, once this many calls were made. */
  readonly stopAfter?: number;
}

interface Build {
  id: string;
  arn: string;
  projectName: string;
  buildStatus: string;
  buildComplete: boolean;
  startTime: number;
  endTime: number;
  serviceRole: Json;
  source: Json;
  environment: Table;
  phases: { phaseType: string; phaseStatus: string }[];
  exportedEnvironmentVariables: { name: string; value: string }[];
}
export interface Pool {
  readonly calls: Call[];
  readonly lines: string[];
  readonly objects: Map<string, string>;
  readonly builds: Map<string, Build>;
  readonly removed: string[];
  readonly secrets: string[];
  filled: Filled | undefined;
}

const RIGHTS: { readonly [act: string]: string } = {
  "s3api put-object": "s3:PutObject",
  "s3api get-object": "s3:GetObject",
  "s3api list-objects-v2": "s3:ListBucket",
  "s3 presign": "s3:GetObject",
  "kms sign": "kms:Sign",
  "kms get-public-key": "kms:GetPublicKey",
  "kms describe-key": "kms:DescribeKey",
  "kms schedule-key-deletion": "kms:ScheduleKeyDeletion",
  "secretsmanager get-secret-value": "secretsmanager:GetSecretValue",
  "secretsmanager put-secret-value": "secretsmanager:PutSecretValue",
  "stepfunctions start-execution": "states:StartExecution",
  "stepfunctions describe-execution": "states:DescribeExecution",
  "codebuild start-build": "codebuild:StartBuild",
};
const FLAGS = ["--recursive", "--only-show-errors", "--use-previous-template"];

/** The words of one line of a build's commands, as its shell takes them. */
export const shell = (line: string, variables: Words): string[] => {
  const found: string[] = [];
  for (const [word] of line.matchAll(/(?:'[^']*'|"[^"]*"|[^\s'"]+)+/g))
    found.push(
      word.replace(/'([^']*)'|"([^"]*)"|([^'"]+)/g, (_, quoted, double, bare) =>
        quoted !== undefined
          ? quoted
          : String(double ?? bare).replace(/\$([A-Z_]+)/g, (_whole, name: string) => {
              const value = variables[name];
              if (value === undefined) throw new Error(`the build has no variable ${name}`);
              return value;
            }),
      ),
    );
  return found;
};

const parse = (words: readonly string[]) => {
  const [service, act, ...rest] = words;
  const options: { [option: string]: string } = {};
  let last = 0;
  for (let n = 0; n < rest.length; n++) {
    const word = rest[n] as string;
    if (FLAGS.includes(word)) options[word] = "yes";
    else if (word.startsWith("--")) options[word] = rest[++n] ?? "";
    else options[`${last++}`] = word;
  }
  return { act: `${service} ${act}`, words: options };
};

/** A stand-in's world, and what came of the calls. */
export const standIn = (changes: Changes = {}): { world: World; pool: Pool } => {
  const keys = {
    ChecksKey: generateKeyPairSync("ec", { namedCurve: "P-256" }),
    VersionsKey: generateKeyPairSync("ec", { namedCurve: "P-256" }),
  };
  const pool: Pool = {
    calls: [],
    lines: [],
    objects: new Map(),
    builds: new Map(),
    removed: [],
    secrets: [],
    filled: undefined,
  };
  const executions = new Map<string, Table>();
  const stack = { id: "", status: "", tags: [] as Json[], parameters: {} as Table };
  let [clock, count, sessions] = [1_797_000_000, 0, 0];

  const filled = (): Filled => {
    if (pool.filled === undefined) throw new Error("no pool stands");
    return pool.filled;
  };
  const poolName = () => text(filled().parameters.PoolName);
  const bucketName = () => `${poolName()}-${ACCOUNT}-${REGION}`;
  const logicalOf = (id: string) => {
    const found = (["ChecksKey", "VersionsKey"] as const).find((name) =>
      arn.key(name).endsWith(id.split("/").at(-1) as string),
    );
    if (found === undefined) throw new Error(`no key ${id}`);
    return found;
  };

  const begin = (name: string, variables: Words, more: Partial<Build> = {}): Build => {
    const own = project(filled(), name);
    const id = `${name}:5f0c1a2b-0000-4000-8000-${String(pool.builds.size).padStart(12, "0")}`;
    const environment = table(own.Environment);
    const build: Build = {
      id,
      arn: `arn:aws:codebuild:${REGION}:${ACCOUNT}:build/${id}`,
      projectName: name,
      buildStatus: "IN_PROGRESS",
      buildComplete: false,
      startTime: clock,
      endTime: clock + 60,
      serviceRole: own.ServiceRole as Json,
      source: { type: at(own, "Source", "Type"), buildspec: at(own, "Source", "BuildSpec") },
      environment: {
        image: environment.Image as Json,
        environmentVariables: [
          ...(environment.EnvironmentVariables as Table[]).map(({ Name, Value, Type }) => ({
            name: Name as Json,
            value: Value as Json,
            type: Type as Json,
          })),
          ...Object.entries(variables).map(([name, value]) => ({ name, value, type: "PLAINTEXT" })),
        ],
      },
      phases: [],
      exportedEnvironmentVariables: [],
      ...more,
    };
    pool.builds.set(id, build);
    return build;
  };
  const finish = (build: Build, buildStatus: string) => {
    build.buildStatus = buildStatus;
    build.phases = [{ phaseType: "BUILD", phaseStatus: buildStatus }];
  };

  /** What sluice and timber would do in a build that a door started. */
  const work = (build: Build, variables: Words) => {
    const { SLUICE_RUN = "", SLUICE_RUN_BUILD, TIMBER_RECORDS = "" } = variables;
    if (SLUICE_RUN_BUILD?.startsWith("arn:")) {
      const run = JSON.parse(pool.objects.get(SLUICE_RUN) ?? "null");
      const statement = {
        predicate: {
          configuration: [
            { name: "combination" },
            {
              name: "executor",
              annotations: {
                claim: variables.SLUICE_CLAIM,
                checks: run.checks,
                repository: variables.SLUICE_REPOSITORY,
              },
            },
          ],
        },
      };
      const body = Buffer.from(JSON.stringify(statement));
      const payloadType = "application/vnd.in-toto+json";
      const encoded = `DSSEv1 ${payloadType.length} ${payloadType} ${body.length} ${body}`;
      const sig = sign("sha256", Buffer.from(encoded), keys.ChecksKey.privateKey);
      pool.objects.set(
        `runs/${build.arn}/signed-result.json`,
        JSON.stringify({
          payload: body.toString("base64"),
          payloadType,
          signatures: [{ sig: sig.toString("base64"), signer: "aws" }],
        }),
      );
      finish(build, "SUCCEEDED");
    } else if (SLUICE_RUN.startsWith("https://")) finish(build, "SUCCEEDED");
    else if (pool.objects.has(TIMBER_RECORDS)) {
      const place = `applied/0123456789abcdef/${variables.TIMBER_INSTALLATION}.json`;
      const line = JSON.parse(pool.objects.get(place) ?? "null");
      const isBusy =
        line !== null && !pool.builds.get(line.build.split(":build/")[1])?.buildComplete;
      if (isBusy || pool.objects.get(TIMBER_RECORDS) === "older") return finish(build, "FAILED");
      const move = createHash("sha256").update("newest").digest("hex");
      pool.objects.set(place, JSON.stringify({ move: `sha256:${move}`, build: build.arn }));
      finish(build, "SUCCEEDED");
    }
  };

  /** What the tries of a build with other commands answer, each asked as its role. */
  const attempts = (build: Build, buildspec: string, variables: Words) => {
    const commands = text(at(JSON.parse(buildspec), "phases", "build", "commands", 0));
    const known = { ...variables, CODEBUILD_BUILD_ARN: build.arn };
    const answers = commands
      .split("\n")
      .filter((line) => /^(try|fetch|upload) /.test(line))
      .map((line) => {
        const [kind, name, ...words] = shell(line, known);
        const said = (act: () => unknown) => {
          try {
            act();
            return `${name}=OK`;
          } catch (fault) {
            if (fault instanceof Code) return `${name}=${fault.code}`;
            throw fault;
          }
        };
        if (kind === "fetch") {
          const key = new URL(words[0] as string).pathname.slice(1);
          return `${name}=${pool.objects.has(key) ? "OK" : "fault"}`;
        }
        if (kind === "upload") {
          const [bucket = "", key = ""] = words;
          const whole = { "--bucket": bucket, "--key": key, "--if-none-match": "*" };
          const last = { act: "s3api put-object", words: whole, who: build.projectName };
          return said(() => ask(last, build.arn));
        }
        if (words[0] !== "aws") throw new Error(`a build tries ${words[0]}`);
        return said(() => ask({ ...parse(words.slice(1)), who: build.projectName }, build.arn));
      });
    build.exportedEnvironmentVariables = [{ name: "ANSWERS", value: ` ${answers.join(" ")}` }];
    finish(build, "SUCCEEDED");
  };

  const holdRight = ({ act, words, who }: Call, build?: string) => {
    const right = RIGHTS[act];
    if (right === undefined || pool.filled === undefined) return;
    const values: { [key: string]: string } = {};
    if (build !== undefined) values["codebuild:buildArn"] = build;
    let thing = `arn:aws:s3:::${words["--bucket"]}`;
    if (act === "s3 presign") thing = `arn:aws:s3:::${words["0"]?.slice("s3://".length)}`;
    else if (act.startsWith("kms ")) {
      thing = arn.key(logicalOf(words["--key-id"] ?? ""));
      if (words["--message-type"]) values["kms:MessageType"] = words["--message-type"];
      if (words["--signing-algorithm"])
        values["kms:SigningAlgorithm"] = words["--signing-algorithm"];
    } else if (act.startsWith("secretsmanager ")) thing = arn.secret(poolName());
    else if (act.startsWith("stepfunctions "))
      thing = words["--state-machine-arn"] ?? words["--execution-arn"] ?? "";
    else if (act.startsWith("codebuild ")) thing = arn.project(words["--project-name"] ?? "");
    else if (words["--key"] !== undefined) {
      thing += `/${words["--key"]}`;
      if (act === "s3api put-object") {
        values["s3:ObjectCreationOperation"] = "true";
        if (words["--if-none-match"]) values["s3:if-none-match"] = words["--if-none-match"];
      }
    }
    const asking: Asker = who === "administrator" ? ADMINISTRATOR : asker(filled(), who);
    if (may(filled(), asking, { act: right, thing, values: values as Values }) === "refused")
      throw new Code(right.startsWith("s3:") ? "AccessDenied" : "AccessDeniedException");
  };

  /** Fills the template in, as a create or an update of the stack does. */
  const make = (words: Words) => {
    const listed = JSON.parse(words["--parameters"] ?? "[]") as Table[];
    stack.parameters = Object.fromEntries(
      listed.map(({ ParameterKey, ParameterValue }) => [
        text(ParameterKey),
        ParameterValue as Json,
      ]),
    );
    pool.filled = fill(load("pool.yaml"), stack.parameters);
  };

  /** Answers `call`, which the build `build` makes where a machine asks. */
  const ask = (call: Call, build?: string): unknown => {
    pool.calls.push(call);
    const { act, words } = call;
    const changed = changes.answer?.(call, pool);
    if (changed !== undefined) return changed;
    holdRight(call, build);
    switch (act) {
      case "sts get-caller-identity":
        return { Account: ACCOUNT, Arn: `arn:aws:sts::${ACCOUNT}:assumed-role/admin/me` };
      case "sts assume-role":
        // IAM knows a new role only after some seconds.
        if (sessions++ === 0) throw new Code("AccessDenied");
        return {
          Credentials: { AccessKeyId: "STARTER", SecretAccessKey: "x", SessionToken: "x" },
        };
      case "iam get-role":
        return { Role: { Arn: arn.role("aws-reserved/admin") } };
      case "cloudformation create-stack":
        make(words);
        stack.id = `arn:aws:cloudformation:${REGION}:${ACCOUNT}:stack/${words["--stack-name"]}/1`;
        stack.status = "CREATE_COMPLETE";
        stack.tags = [
          Object.fromEntries((words["--tags"] ?? "").split(",").map((one) => one.split("="))),
        ];
        return { StackId: stack.id };
      case "cloudformation describe-stacks": {
        const isId = words["--stack-name"] === stack.id && stack.id !== "";
        if (!isId && (stack.status === "" || stack.status === "DELETE_COMPLETE"))
          throw new Code("ValidationError");
        return { Stacks: [{ StackId: stack.id, StackStatus: stack.status, Tags: stack.tags }] };
      }
      case "cloudformation describe-stack-events":
        return {
          StackEvents: [
            {
              ResourceStatus: "CREATE_FAILED",
              LogicalResourceId: "Bucket",
              ResourceStatusReason: "no room",
            },
          ],
        };
      case "cloudformation list-stack-resources":
        return {
          StackResourceSummaries: Object.entries({
            Bucket: bucketName(),
            ChecksKey: arn.key("ChecksKey").split("/")[1],
            VersionsKey: arn.key("VersionsKey").split("/")[1],
            ForgeAppSecret: arn.secret(poolName()),
          }).map(([LogicalResourceId, PhysicalResourceId]) => ({
            LogicalResourceId,
            PhysicalResourceId,
            ResourceStatus: "CREATE_COMPLETE",
          })),
        };
      case "cloudformation update-stack":
        make(words);
        stack.status = "UPDATE_COMPLETE";
        return { StackId: stack.id };
      case "cloudformation delete-stack":
        stack.status = "DELETE_COMPLETE";
        pool.removed.push("stack");
        return {};
      case "s3api head-bucket":
        throw new Code("404");
      case "s3api put-object": {
        const key = words["--key"] as string;
        if (words["--if-none-match"] && pool.objects.has(key)) throw new Code("PreconditionFailed");
        const body = words["--body"] ?? "";
        pool.objects.set(key, body.startsWith("/") ? readFileSync(body, "utf8") : "x");
        return { ETag: '"x"' };
      }
      case "s3api get-object": {
        const found = pool.objects.get(words["--key"] as string);
        if (found === undefined) throw new Code("NoSuchKey");
        writeFileSync(words["0"] as string, found);
        return {};
      }
      case "s3api head-object":
        if (!pool.objects.has(words["--key"] as string)) throw new Code("404");
        return {};
      case "s3api list-objects-v2":
        return {
          Contents: [...pool.objects.keys()]
            .filter((key) => key.startsWith(words["--prefix"] ?? ""))
            .map((Key) => ({ Key })),
        };
      case "s3 presign":
        return `https://${words["0"]?.slice("s3://".length).replace("/", ".s3.amazonaws.com/")}?x=1`;
      case "s3 rm":
        pool.objects.clear();
        return {};
      case "s3api delete-bucket":
        if (pool.objects.size > 0) throw new Code("BucketNotEmpty");
        pool.removed.push(words["--bucket"] as string);
        return {};
      case "kms sign":
        return { Signature: "x" };
      case "kms get-public-key":
        return {
          PublicKey: keys[logicalOf(words["--key-id"] ?? "")].publicKey
            .export({ format: "der", type: "spki" })
            .toString("base64"),
        };
      case "kms describe-key":
        return { KeyMetadata: { KeyState: "Enabled" } };
      case "kms schedule-key-deletion":
        pool.removed.push(logicalOf(words["--key-id"] ?? ""));
        return { DeletionDate: "2027-01-05T00:00:00+00:00" };
      case "secretsmanager put-secret-value":
        pool.secrets.push(
          readFileSync((words["--secret-string"] ?? "").slice("file://".length), "utf8"),
        );
        return {};
      case "secretsmanager get-secret-value":
        return "version";
      case "secretsmanager describe-secret":
        return { DeletedDate: "2026-12-29T00:00:00+00:00" };
      case "stepfunctions start-execution": {
        const name = (words["--state-machine-arn"] ?? "").split(":").at(-1) as string;
        const executionArn = arn.execution(name, words["--name"] as string);
        if (executions.has(executionArn)) throw new Code("ExecutionAlreadyExists");
        let parameters: Table;
        try {
          parameters = given(door(filled(), name), JSON.parse(words["--input"] as string));
        } catch (fault) {
          executions.set(executionArn, { status: "FAILED", cause: (fault as Error).message });
          return { executionArn };
        }
        const variables = Object.fromEntries(
          (parameters.EnvironmentVariablesOverride as Table[]).map((one) => [
            text(one.Name),
            text(one.Value),
          ]),
        );
        const more = changes.build?.(name, variables);
        const built = begin(text(parameters.ProjectName), variables);
        work(built, variables);
        Object.assign(built, more);
        executions.set(executionArn, {
          status: "SUCCEEDED",
          output: JSON.stringify({ Build: { Arn: built.arn } }),
        });
        return { executionArn };
      }
      case "stepfunctions describe-execution":
        return executions.get(words["--execution-arn"] as string);
      case "codebuild start-build": {
        const variables = Object.fromEntries(
          (JSON.parse(words["--environment-variables-override"] ?? "[]") as Table[]).map((one) => [
            text(one.name),
            text(one.value),
          ]),
        );
        const built = begin(words["--project-name"] as string, variables);
        const buildspec = words["--buildspec-override"];
        if (buildspec !== undefined) attempts(built, buildspec, variables);
        return { build: built };
      }
      case "codebuild batch-get-builds": {
        const found = pool.builds.get(words["--ids"] as string);
        if (found !== undefined && found.buildStatus !== "IN_PROGRESS") found.buildComplete = true;
        return { builds: found === undefined ? [] : [found] };
      }
      case "codebuild batch-get-projects": {
        const own = project(filled(), words["--names"] as string);
        const { image, environmentVariables } = begunAs(own);
        return {
          projects: [
            {
              serviceRole: own.ServiceRole,
              source: {
                type: at(own, "Source", "Type"),
                buildspec: at(own, "Source", "BuildSpec"),
              },
              environment: { image, environmentVariables },
            },
          ],
        };
      }
      case "codebuild list-builds-for-project":
        return {
          ids: [...pool.builds.values()]
            .filter(({ projectName }) => projectName === words["--project-name"])
            .map(({ id }) => id),
        };
      case "codebuild stop-build": {
        const found = pool.builds.get(words["--id"] as string);
        if (found === undefined) throw new Code("InvalidInputException");
        finish(found, "STOPPED");
        return {};
      }
      default:
        throw new Error(`the stand-in doesn't know aws ${act}`);
    }
  };
  const begunAs = (own: Table) => ({
    image: at(own, "Environment", "Image"),
    environmentVariables: (at(own, "Environment", "EnvironmentVariables") as Table[]).map(
      ({ Name, Value, Type }) => ({ name: Name, value: Value, type: Type }),
    ),
  });

  const git = (words: readonly string[], input: string | undefined): string => {
    const [, folder = "", act, ...rest] = words;
    switch (act) {
      case "init":
      case "fetch":
        return "";
      case "show":
        return (
          changes.policy ??
          `${poolName()} ${poolName()}-release ${arn.key("ChecksKey")} ${arn.key("VersionsKey")}`
        );
      case "rev-parse":
        return "4f2c9e1b7a30d5c86e0f1a2b3c4d5e6f70819203";
      case "rev-list":
        return `${rest.at(-1)}\n0d6a1c37e95b4f8820c1d3e5f7a9b1c3d5e7f901 a file`;
      case "pack-objects":
        if (input?.split("\n").length !== 3) throw new Error("git got no objects");
        writeFileSync(join(folder, `${rest.at(-1)}-abc.pack`), "pack");
        return "abc";
      default:
        throw new Error(`the stand-in doesn't know git ${act}`);
    }
  };

  const world: World = {
    run: async (program, words, environment, input): Promise<Ran> => {
      if (program === "git") return { code: 0, out: git(words, input), err: "" };
      const own = [...words];
      const isProfile = own[0] === "--profile";
      if (environment.AWS_ACCESS_KEY_ID !== (isProfile ? undefined : "STARTER"))
        throw new Error("a call saw the keys of another");
      if (isProfile) own.splice(0, 2);
      const who = isProfile ? "administrator" : `${poolName()}-starter`;
      const [region, name, output, form] = own.splice(0, 4);
      if (`${region} ${name} ${output} ${form}` !== `--region ${REGION} --output json`)
        throw new Error("a call names no region");
      try {
        const answered = ask({ ...parse(own), who });
        const out = typeof answered === "string" ? answered : JSON.stringify(answered);
        return { code: 0, out, err: "" };
      } catch (fault) {
        if (fault instanceof Code) return { code: 254, out: "", err: `\n${fault.message}\n` };
        throw fault;
      }
    },
    say: (line) => {
      pool.lines.push(line);
    },
    sleep: async (seconds) => {
      clock += seconds;
    },
    now: () => clock,
    random: (bytes) => (++count).toString(16).padStart(bytes * 2, "0"),
    environment: { HOME: "/home/me", AWS_ACCESS_KEY_ID: "mine", AWS_PROFILE: "another" },
    stopped: () => pool.calls.length > (changes.stopAfter ?? Number.POSITIVE_INFINITY),
  };
  return { world, pool };
};

export const NEEDED = ["--account", ACCOUNT, "--region", REGION, "--profile", "admin"];
export const NEXT_IMAGE = `registry.example/pool-run@${DIGEST.replace("0a", "0b")}`;

/** Runs prove.ts on the stand-in, and gives its exit and what came of it. */
export const prove = async (words: readonly string[], changes?: Changes) => {
  const { world, pool } = standIn(changes);
  const exit = await main([...NEEDED, ...words], world);
  return { exit, ...pool, line: (point: number) => lineOf(pool.lines, point) };
};
const lineOf = (lines: readonly string[], point: number) =>
  lines.find((line) => line.startsWith(`${point}. `))?.replace(/^.*?: /, "");
