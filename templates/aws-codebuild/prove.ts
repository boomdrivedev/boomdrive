#!/usr/bin/env bun
// Shows the twelve points of a pool in a real account: makes a pool of a name
// of its own from pool.yaml, asks AWS each one, and takes the pool down.
// README.md says what each point is. A person runs it. No task does but the
// tests, whose `aws` is a stand-in.
import { createHash, createPublicKey, randomBytes, verify } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parseArgs } from "node:util";

export interface Ran {
  readonly code: number;
  readonly out: string;
  readonly err: string;
}
/** What the script needs of the machine that it runs on. */
export interface World {
  /** Runs a program with these words, this environment alone and no shell. */
  readonly run: (
    program: "aws" | "git",
    words: readonly string[],
    environment: { readonly [name: string]: string },
    input?: string,
  ) => Promise<Ran>;
  readonly say: (line: string) => void;
  readonly sleep: (seconds: number) => Promise<void>;
  /** The time in seconds. */
  readonly now: () => number;
  /** So many random bytes, in hex. */
  readonly random: (bytes: number) => string;
  readonly environment: { readonly [name: string]: string | undefined };
  /** Whether a person asked the script to stop. */
  readonly stopped: () => boolean;
}

export const POINTS: readonly string[] = [
  "each door starts its own project, and nothing where a name is missing",
  "more in the input changes nothing",
  "a computer's own StartBuild is refused",
  "a build writes under its own ARN alone",
  "a second write to one name is refused",
  "odd characters reach the build as text",
  "a file of more than one part is written once",
  "a run reads its source by the signed address alone",
  "each key signs for one role, and a run reads no secret",
  "a run of 200 checks with names of 128 characters is signed",
  "of two deploys at once one is refused, and so is an old chain",
  "the pool goes up, takes a new image and comes down, and applied/ and the keys stay",
];

const USAGE = `usage: bun prove.ts --account <id> --region <region> --profile <profile> [options]

Makes a pool in that account, shows the points and takes the pool down. The
profile administers the account. It costs a few builds.

  --only <points>          these points alone, such as 4 or 1,3,4
  --pool <name>            the pool's name, else proof- and six digits
  --system <system>        linux-x64, the default, or linux-arm64
  --next-image <image>     what point 12 updates the pool to, by its digest
What points 10 and 11 need beside each other:
  --run-image <image>      the run image, by its digest
  --tools-image <image>    the tools image, by its digest
  --registry-root <path>   the path in ECR that holds the repository's files
  --app-id <id>            the GitHub App that reads the repository
  --app-key <file>         that App's private key
  --repository <address>   a repository that lets the pool in
  --branch <branch>        its branch that the run is of, and whose policy
                           declares the installation, else main
  --wait <minutes>         how long to wait for its policy to name the pool,
                           else 30
What point 11 needs too:
  --installation <name>    the installation to deploy to, such as shop.staging
  --records <file>         the records of its channel's chain
  --older-records <file>   the same, without the chain's last move

A killed run leaves its stack, named proof-... or by --pool, with the tag prove.
README.md, part 4, gives the commands that find it and remove it.

Exits 0 where each point is shown, 1 where one failed, 2 for a wrong command
line or another account, and 3 where one is not shown.`;

/** A command line or an account that the script does not work with. */
class Refused extends Error {}
/** A point that AWS answered otherwise than it should. */
class Failed extends Error {}
/** A point that nothing was there to show it on. */
class NotShown extends Error {}
class Stopped extends Error {}
/** AWS's own answer that it did not do a thing. */
class Fault extends Error {
  constructor(
    readonly code: string,
    said: string,
  ) {
    super(`AWS answered ${code || "with no code"}: ${said}`);
  }
}

// biome-ignore lint/suspicious/noExplicitAny: what AWS answers has no type here.
type Answered = any;
type Input = { readonly [name: string]: string };
type Machine = "run" | "sign" | "release";

const DOORS: { readonly [machine in Machine]: readonly string[] } = {
  run: ["SLUICE_CLAIM", "SLUICE_RUN", "SLUICE_RUN_SHA256", "SLUICE_SOURCE"],
  sign: [
    "SLUICE_REPOSITORY",
    "SLUICE_CLAIM",
    "SLUICE_RUN",
    "SLUICE_RUN_SHA256",
    "SLUICE_RUN_BUILD",
  ],
  release: [
    "TIMBER_REPOSITORY",
    "TIMBER_ACT",
    "TIMBER_BRANCH",
    "TIMBER_INSTALLATION",
    "TIMBER_RECORDS",
  ],
};
const MACHINES: readonly Machine[] = ["run", "sign", "release"];

// The base of images/Dockerfile, for a pool whose own programs never run, and
// the same image by CodeBuild's name for it, which holds the `aws` program.
const BASES: { readonly [system: string]: { readonly image: string; readonly own: string } } = {
  "linux-x64": {
    image:
      "public.ecr.aws/codebuild/amazonlinux-x86_64-standard:5.0@sha256:832e61b6ad0ba56e58978bae4e7024b80d76e34229279f6f46aaa2b1c4e9a309",
    own: "aws/codebuild/amazonlinux-x86_64-standard:5.0",
  },
  "linux-arm64": {
    image:
      "public.ecr.aws/codebuild/amazonlinux-aarch64-standard:3.0@sha256:463b4cf06b59eac2bca842120fae916a414bbdfbf056c93544d21a427395b345",
    own: "aws/codebuild/amazonlinux-aarch64-standard:3.0",
  },
};

const DENIED = ["AccessDenied", "AccessDeniedException"];
const CONDITION = ["PreconditionFailed"];
const KEY_DAYS = 7;
// AWS ends a build that waits for a machine after 30 minutes, and a run after 90.
const BUILD_MINUTES = 130;
const STACK_MINUTES = 30;

const sha256 = (value: string | Uint8Array) => createHash("sha256").update(value).digest("hex");
const minutes = (count: number) => count * 60;

// ------------------------------------------------------------------ the options

/** Where in ECR `image` lies, or nothing where it lies elsewhere. */
const repositoryOf = (image: string) => {
  const found = /^([0-9]{12})\.dkr\.ecr\.([a-z0-9-]+)\.[a-z.]+\/([^:@]+)/.exec(image);
  if (found === null) return undefined;
  const [, account = "", region = "", path = ""] = found;
  return { account, region, path };
};

const read = (words: readonly string[]) => {
  const one = { type: "string" } as const;
  let given: { [name: string]: string | undefined };
  try {
    given = parseArgs({
      args: [...words],
      strict: true,
      allowPositionals: false,
      options: {
        account: one,
        region: one,
        profile: one,
        only: one,
        pool: one,
        system: one,
        "next-image": one,
        "run-image": one,
        "tools-image": one,
        "registry-root": one,
        "app-id": one,
        "app-key": one,
        repository: one,
        branch: one,
        wait: one,
        installation: one,
        records: one,
        "older-records": one,
      },
    }).values;
  } catch (fault) {
    throw new Refused(`${(fault as Error).message}\n\n${USAGE}`);
  }
  const need = (name: string, form: RegExp) => {
    const value = given[name];
    if (value === undefined) throw new Refused(`--${name} is missing\n\n${USAGE}`);
    if (!form.test(value)) throw new Refused(`--${name} takes no ${JSON.stringify(value)}`);
    return value;
  };
  const account = need("account", /^[0-9]{12}$/);
  const region = need("region", /^[a-z]{2}(-[a-z]+)+-[0-9]$/);
  const profile = need("profile", /^[^-]/);
  const system = given.system ?? "linux-x64";
  const base = BASES[system];
  if (base === undefined) throw new Refused(`--system takes ${Object.keys(BASES).join(" or ")}`);
  const only = (given.only ?? POINTS.map((_, n) => n + 1).join(",")).split(",").map(Number);
  if (!only.every((point) => Number.isInteger(point) && point >= 1 && point <= POINTS.length))
    throw new Refused(`--only takes numbers from 1 to ${POINTS.length}, with a comma between them`);
  if (given.branch === "") throw new Refused("--branch takes no empty name");
  // A check can read the repository of each image, and none of the pool's files.
  const root = given["registry-root"];
  for (const name of ["run-image", "tools-image", "next-image"])
    if (root !== undefined && repositoryOf(given[name] ?? "")?.path.startsWith(`${root}/`))
      throw new Refused(`--${name} lies under --registry-root, where a check could read the files`);
  const wait = Number(given.wait ?? 30);
  if (!(wait >= 0)) throw new Refused("--wait takes a number of minutes");
  const file = (name: string) => {
    const path = given[name];
    if (path === undefined) return undefined;
    try {
      return readFileSync(path, "utf8");
    } catch (fault) {
      throw new Refused(`--${name}: ${(fault as Error).message}`);
    }
  };
  return {
    account,
    region,
    profile,
    system,
    base,
    wait,
    points: [...new Set(only)].sort((one, other) => one - other),
    pool: given.pool,
    branch: given.branch ?? "main",
    appKey: file("app-key"),
    records: file("records"),
    olderRecords: file("older-records"),
    given,
  };
};
type Options = ReturnType<typeof read>;

const FOR_A_RUN = [
  "repository",
  "run-image",
  "tools-image",
  "registry-root",
  "app-id",
  "app-key",
] as const;
const NEEDS: { readonly [point: number]: readonly string[] } = {
  10: FOR_A_RUN,
  11: [...FOR_A_RUN, "installation", "records", "older-records"],
  12: ["next-image"],
};
/** The options that `point` lacks. */
const lacks = (options: Options, point: number) =>
  (NEEDS[point] ?? []).filter((name) => options.given[name] === undefined);

// ------------------------------------------------------ what a build is made to try

// A build says how each try went in one variable that CodeBuild gives back:
// OK, AWS's code, or `fault` where no code was answered. It holds no value that
// a try read.
const PRELUDE = `
ANSWERS=
answer() { ANSWERS="$ANSWERS $1=$2"; }
code() { sed -n 's/^.*An error occurred (\\([A-Za-z0-9]*\\)).*$/\\1/p' fault | head -n 1; }
try() {
  local name=$1 found; shift
  if "$@" >/dev/null 2>fault; then answer "$name" OK
  else found=$(code); cat fault; answer "$name" "\${found:-fault}"; fi
}
fetch() {
  if curl -fsS -o /dev/null "$2"; then answer "$1" OK; else answer "$1" fault; fi
}
upload() {
  local name=$1 bucket=$2 key=$3 id one two found
  if id=$(aws s3api create-multipart-upload --bucket "$bucket" --key "$key" --query UploadId --output text 2>fault) &&
    one=$(aws s3api upload-part --bucket "$bucket" --key "$key" --upload-id "$id" --part-number 1 --body part --query ETag --output text 2>fault) &&
    two=$(aws s3api upload-part --bucket "$bucket" --key "$key" --upload-id "$id" --part-number 2 --body part --query ETag --output text 2>fault)
  then
    printf '{"Parts":[{"PartNumber":1,"ETag":%s},{"PartNumber":2,"ETag":%s}]}' "$one" "$two" >parts.json
    try "$name" aws s3api complete-multipart-upload --bucket "$bucket" --key "$key" --upload-id "$id" --multipart-upload file://parts.json --if-none-match '*'
    aws s3api abort-multipart-upload --bucket "$bucket" --key "$key" --upload-id "$id" >/dev/null 2>&1 || true
  else found=$(code); cat fault; answer "$name" "\${found:-fault}"; fi
}
cd "$(mktemp -d)"
echo x >small
head -c 6000000 /dev/zero >part
`;

/** The commands of a build that tries each of `tries`, one line each. */
const buildspec = (tries: readonly string[]) =>
  JSON.stringify({
    version: 0.2,
    env: { shell: "bash", "exported-variables": ["ANSWERS"] },
    phases: { build: { commands: [`${PRELUDE}${tries.join("\n")}\nexport ANSWERS\n`] } },
  });

/** Holds each answer to the codes that it may be, and names the ones that differ. */
const hold = (
  answers: { [name: string]: string },
  wanted: { [name: string]: readonly string[] },
) => {
  const wrong = Object.entries(wanted)
    .filter(([name, codes]) => !codes.includes(answers[name] ?? "no answer"))
    .map(([name, codes]) => `${name}: ${answers[name] ?? "no answer"}, not ${codes[0]}`);
  if (wrong.length > 0) throw new Failed(wrong.join("; "));
};
const OK = ["OK"];

// ------------------------------------------------------------------ the script

export const main = async (words: readonly string[], world: World): Promise<number> => {
  let options: Options;
  try {
    options = read(words);
  } catch (fault) {
    if (!(fault instanceof Refused)) throw fault;
    world.say(fault.message);
    return 2;
  }
  const scratch = mkdtempSync(join(tmpdir(), "prove-"));
  try {
    return await proof(options, world, scratch);
  } catch (fault) {
    if (fault instanceof Refused) {
      world.say(fault.message);
      return 2;
    }
    world.say(`stopped: ${(fault as Error).message}`);
    return 1;
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
};

const proof = async (options: Options, world: World, scratch: string): Promise<number> => {
  const { account, region, system } = options;

  // ---------------------------------------------------------------- calls to AWS

  // A caller's own settings of AWS would win over the profile, or over the
  // starter's session, so neither call sees them.
  const plain: { [name: string]: string } = { AWS_PAGER: "" };
  for (const [name, value] of Object.entries(world.environment))
    if (
      value !== undefined &&
      name !== "AWS_PAGER" &&
      !/^AWS_(DEFAULT_)?(PROFILE|REGION|OUTPUT)$|^AWS_(ACCESS_KEY_ID|SECRET_ACCESS_KEY|SESSION_TOKEN|SECURITY_TOKEN|ROLE_ARN|WEB_IDENTITY_TOKEN_FILE)$/.test(
        name,
      )
    )
      plain[name] = value;

  let cleaning = false;
  const halt = () => {
    if (world.stopped() && !cleaning) throw new Stopped("a person stopped it");
  };
  type Caller = { readonly words: readonly string[]; readonly environment: Input };
  const administrator: Caller = { words: ["--profile", options.profile], environment: plain };
  const call = async (who: Caller, ...words: string[]): Promise<Answered> => {
    halt();
    const ran = await world.run(
      "aws",
      [...who.words, "--region", region, "--output", "json", ...words],
      who.environment,
    );
    if (ran.code !== 0) {
      const code = /An error occurred \(([A-Za-z0-9.]+)\)/.exec(ran.err)?.[1] ?? "";
      throw new Fault(code, ran.err.trim().split("\n").at(-1) ?? "");
    }
    try {
      return ran.out.trim() === "" ? {} : JSON.parse(ran.out);
    } catch {
      return ran.out.trim();
    }
  };
  const admin = (...words: string[]) => call(administrator, ...words);
  /** AWS's code for `asking`, or OK. */
  const answer = async (asking: Promise<unknown>): Promise<string> => {
    try {
      await asking;
      return "OK";
    } catch (fault) {
      if (fault instanceof Fault) return fault.code || "fault";
      throw fault;
    }
  };
  /** Asks until `ready` gives something. */
  const until = async <T>(
    what: string,
    limit: number,
    ready: () => Promise<T | undefined>,
    every = 5,
  ): Promise<T> => {
    const end = world.now() + limit;
    for (;;) {
      halt();
      const found = await ready();
      if (found !== undefined) return found;
      if (world.now() >= end) throw new Failed(`${what} took more than ${limit / 60} minutes`);
      await world.sleep(every);
    }
  };

  // ------------------------------------------------- the account, and a free name

  const caller = await admin("sts", "get-caller-identity");
  if (caller.Account !== account)
    throw new Refused(`the profile reaches the account ${caller.Account}, not ${account}`);
  const partition = String(caller.Arn).split(":")[1];

  const pool = options.pool ?? `proof-${world.random(3)}`;
  const bucket = `${pool}-${account}-${region}`;
  const project = {
    run: `${pool}-run-${system}`,
    sign: `${pool}-sign`,
    release: `${pool}-release`,
  };
  const secret = `${pool}/forge-app`;
  const door = (machine: Machine) =>
    `arn:${partition}:states:${region}:${account}:stateMachine:${project[machine]}`;

  const outcomes = new Map<number, string>();
  const report = (point: number, outcome: string) => {
    outcomes.set(point, outcome);
    world.say(`${point}. ${POINTS[point - 1]}: ${outcome}`);
  };
  const wanted = options.points.filter((point) => {
    const missing = lacks(options, point);
    if (missing.length > 0)
      report(point, `not shown, needs ${missing.map((name) => `--${name}`).join(", ")}`);
    return missing.length === 0;
  });
  if (wanted.length === 0) return 3;

  const stands = await answer(admin("cloudformation", "describe-stacks", "--stack-name", pool));
  if (stands === "OK")
    throw new Refused(`the stack ${pool} stands already. Nothing was changed. Name another pool.`);
  if (stands !== "ValidationError") throw new Error(`AWS answered ${stands} for the stack ${pool}`);
  const there = await answer(admin("s3api", "head-bucket", "--bucket", bucket));
  if (there === "OK" || there === "403")
    throw new Refused(
      `the bucket ${bucket} stands already. Nothing was changed. Name another pool.`,
    );
  if (there !== "404") throw new Error(`AWS answered ${there} for the bucket ${bucket}`);

  // Whoever runs the script takes the starter role, by its own ARN: a session
  // names its role without the role's path.
  const starterPrincipal = async (): Promise<string> => {
    const session = /^arn:[^:]+:sts::[0-9]+:assumed-role\/([^/]+)\//.exec(caller.Arn);
    if (session !== null)
      return (await admin("iam", "get-role", "--role-name", session[1] as string)).Role.Arn;
    if (/:user\//.test(caller.Arn)) return caller.Arn;
    throw new Refused(`${caller.Arn} can take no role. Name a profile of a role or a user.`);
  };
  const principal = await starterPrincipal();

  // ------------------------------------------------------------ the pool, and its end

  const parameters = (): { [name: string]: string } => {
    const runImage = options.given["run-image"] ?? options.base.image;
    const toolsImage = options.given["tools-image"] ?? options.base.image;
    // An image that lies in this account's registry needs a right to fetch it.
    const own = [runImage, toolsImage, options.given["next-image"] ?? ""].flatMap((image) => {
      const found = repositoryOf(image);
      return found === undefined
        ? []
        : [`arn:${partition}:ecr:${found.region}:${found.account}:repository/${found.path}`];
    });
    return {
      PoolName: pool,
      System: system,
      StarterPrincipals: principal,
      ForgeAppId: options.given["app-id"] ?? "1",
      RegistryRoot: options.given["registry-root"] ?? pool,
      RunImage: runImage,
      ToolsImage: toolsImage,
      ImageRepositoryArns: [...new Set(own)].join(","),
    };
  };
  const listed = (values: { [name: string]: string }) =>
    JSON.stringify(
      Object.entries(values).map(([ParameterKey, ParameterValue]) => ({
        ParameterKey,
        ParameterValue,
      })),
    );

  const mark = world.random(16);
  let isAsked = false;
  let stack: string | undefined;
  let isDown = false;
  /** Each thing of the stack, AWS's name for it by the template's. */
  const made: { [logical: string]: string } = {};
  const learn = async () => {
    const { StackResourceSummaries } = await admin(
      "cloudformation",
      "list-stack-resources",
      "--stack-name",
      stack as string,
    );
    for (const one of StackResourceSummaries) {
      if (!one.PhysicalResourceId) continue;
      // A thing whose making failed can be another's, under the same name.
      if (one.ResourceStatus !== "CREATE_FAILED")
        made[one.LogicalResourceId] = one.PhysicalResourceId;
      else if (cleaning) world.say(`may stay: ${one.PhysicalResourceId}, whose making failed`);
    }
  };
  /** Waits until the stack ends in one of `ends`, and says why where it doesn't. */
  const settled = async (...ends: string[]) => {
    const status = await until("the stack", minutes(STACK_MINUTES), async () => {
      const { Stacks } = await admin(
        "cloudformation",
        "describe-stacks",
        "--stack-name",
        stack as string,
      );
      const now: string = Stacks[0].StackStatus;
      return now.endsWith("_IN_PROGRESS") ? undefined : now;
    });
    if (ends.includes(status)) return;
    const { StackEvents } = await admin(
      "cloudformation",
      "describe-stack-events",
      "--stack-name",
      stack as string,
    );
    // The newest stands first, and the first failure is the cause.
    const cause = StackEvents.filter((event: Answered) =>
      event.ResourceStatus.endsWith("_FAILED"),
    ).at(-1);
    throw new Failed(
      `the stack is ${status}${cause === undefined ? "" : `: ${cause.LogicalResourceId}: ${cause.ResourceStatusReason}`}`,
    );
  };
  const up = async () => {
    isAsked = true;
    const { StackId } = await admin(
      "cloudformation",
      "create-stack",
      "--stack-name",
      pool,
      "--template-body",
      `file://${join(import.meta.dir, "pool.yaml")}`,
      "--parameters",
      listed(parameters()),
      "--capabilities",
      "CAPABILITY_NAMED_IAM",
      "--on-failure",
      "DO_NOTHING",
      "--tags",
      `Key=prove,Value=${mark}`,
    );
    stack = StackId;
    await settled("CREATE_COMPLETE");
    await learn();
    const value = join(scratch, "app-key");
    writeFileSync(value, options.appKey ?? "a throwaway value", { mode: 0o600 });
    await admin(
      "secretsmanager",
      "put-secret-value",
      "--secret-id",
      secret,
      "--secret-string",
      `file://${value}`,
    );
  };
  const down = async () => {
    await admin("cloudformation", "delete-stack", "--stack-name", stack as string);
    await settled("DELETE_COMPLETE");
    isDown = true;
  };

  const running = new Set<string>();
  /** Removes what the script made, names what stays, and says whether each step went. */
  const clean = async (): Promise<boolean> => {
    cleaning = true;
    let went = true;
    const step = async (what: string, act: () => Promise<unknown>) => {
      try {
        await act();
      } catch (fault) {
        went = false;
        world.say(`stays: ${what}. ${(fault as Error).message}`);
      }
    };
    // AWS can have made the stack though its answer was lost.
    if (stack === undefined && isAsked)
      await step(`the stack ${pool}, where AWS made it`, async () => {
        try {
          const { Stacks } = await admin("cloudformation", "describe-stacks", "--stack-name", pool);
          if (Stacks[0].Tags?.some((tag: Answered) => tag.Value === mark))
            stack = Stacks[0].StackId;
        } catch (fault) {
          if (!(fault instanceof Fault && fault.code === "ValidationError")) throw fault;
        }
      });
    if (stack === undefined) return went;
    for (const build of running)
      await step(`the build ${build}`, () => admin("codebuild", "stop-build", "--id", build));
    if (!isDown) {
      await step("a thing of the stack that AWS did not list", learn);
      await step(`the stack ${pool}`, down);
    }
    if (made.Bucket !== undefined)
      await step(`the bucket ${made.Bucket}`, async () => {
        await admin("s3", "rm", `s3://${made.Bucket}`, "--recursive", "--only-show-errors");
        await admin("s3api", "delete-bucket", "--bucket", made.Bucket as string);
      });
    for (const key of [made.ChecksKey, made.VersionsKey])
      if (key !== undefined)
        await step(`the key ${key}`, async () => {
          const { DeletionDate } = await admin(
            "kms",
            "schedule-key-deletion",
            "--key-id",
            key,
            "--pending-window-in-days",
            String(KEY_DAYS),
          );
          world.say(`stays: the key ${key}, until AWS removes it on ${day(DeletionDate)}`);
        });
    if (made.ForgeAppSecret !== undefined)
      await step(`the secret ${secret}`, async () => {
        try {
          const { DeletedDate } = await admin(
            "secretsmanager",
            "describe-secret",
            "--secret-id",
            made.ForgeAppSecret as string,
          );
          world.say(
            DeletedDate === undefined
              ? `stays: the secret ${secret}`
              : `stays: the secret ${secret}, until its recovery time ends. AWS marked it removed on ${day(DeletedDate)}`,
          );
        } catch (fault) {
          if (!(fault instanceof Fault && fault.code === "ResourceNotFoundException")) throw fault;
        }
      });
    return went;
  };

  // --------------------------------------------------- starts, builds and the starter

  let session: { readonly caller: Caller; readonly at: number } | undefined;
  /** The starter role, by a session of an hour that is `age` minutes old at most. */
  const starter = async (age = 30): Promise<Caller> => {
    if (session !== undefined && world.now() - session.at <= minutes(age)) return session.caller;
    // IAM takes some seconds to know a new role everywhere.
    const { Credentials } = await until("the starter role", minutes(2), async () => {
      try {
        return await admin(
          "sts",
          "assume-role",
          "--role-arn",
          `arn:${partition}:iam::${account}:role/${pool}-starter`,
          "--role-session-name",
          "prove",
          "--duration-seconds",
          "3600",
        );
      } catch (fault) {
        if (fault instanceof Fault && DENIED.includes(fault.code)) return undefined;
        throw fault;
      }
    });
    const environment = {
      ...plain,
      AWS_ACCESS_KEY_ID: Credentials.AccessKeyId,
      AWS_SECRET_ACCESS_KEY: Credentials.SecretAccessKey,
      AWS_SESSION_TOKEN: Credentials.SessionToken,
    };
    session = { caller: { words: [], environment }, at: world.now() };
    return session.caller;
  };

  const idOf = (arn: string) => arn.split(":build/")[1] ?? arn;
  const build = async (arn: string): Promise<Answered> => {
    const { builds } = await admin("codebuild", "batch-get-builds", "--ids", idOf(arn));
    if (builds?.[0] === undefined) throw new Failed(`AWS knows no build ${arn}`);
    return builds[0];
  };
  const ended = async (arn: string): Promise<Answered> => {
    const done = await until(
      `the build ${arn}`,
      minutes(BUILD_MINUTES),
      async () => {
        const now = await build(arn);
        return now.buildComplete ? now : undefined;
      },
      10,
    );
    running.delete(idOf(arn));
    return done;
  };
  const stop = async (arn: string) => {
    await admin("codebuild", "stop-build", "--id", idOf(arn));
    running.delete(idOf(arn));
  };
  /** Starts a door as a computer does, and gives how the execution ended. */
  const start = async (machine: Machine, input: Input, name = world.random(16)) => {
    const as = await starter();
    const { executionArn } = await call(
      as,
      "stepfunctions",
      "start-execution",
      "--state-machine-arn",
      door(machine),
      "--name",
      name,
      "--input",
      JSON.stringify(input),
    );
    const execution = await until(
      `the door ${project[machine]}`,
      minutes(5),
      async () => {
        const now = await call(
          as,
          "stepfunctions",
          "describe-execution",
          "--execution-arn",
          executionArn,
        );
        return now.status === "RUNNING" ? undefined : now;
      },
      2,
    );
    const arn: string | undefined =
      execution.output === undefined ? undefined : JSON.parse(execution.output).Build?.Arn;
    if (arn !== undefined) running.add(idOf(arn));
    return { status: execution.status as string, cause: String(execution.cause ?? ""), arn };
  };
  /** The ARN of the build that a door started. */
  const begun = async (machine: Machine, input: Input, name?: string): Promise<string> => {
    const { status, cause, arn } = await start(machine, input, name);
    if (arn === undefined)
      throw new Failed(`the door ${project[machine]} ended ${status} with no build: ${cause}`);
    return arn;
  };

  /** What a build of `machine`, with its own role, answers for each of `tries`. */
  const tried = async (machine: Machine, tries: readonly string[], given: Input = {}) => {
    const { build: begun } = await admin(
      "codebuild",
      "start-build",
      "--project-name",
      project[machine],
      "--image-override",
      options.base.own,
      "--image-pull-credentials-type-override",
      "CODEBUILD",
      "--buildspec-override",
      buildspec(tries),
      "--environment-variables-override",
      JSON.stringify(
        Object.entries(given).map(([name, value]) => ({ name, value, type: "PLAINTEXT" })),
      ),
    );
    running.add(idOf(begun.arn));
    const done = await ended(begun.arn);
    const said = done.exportedEnvironmentVariables?.find(
      ({ name }: { name: string }) => name === "ANSWERS",
    );
    if (done.buildStatus !== "SUCCEEDED" || said === undefined)
      throw new Failed(`the build ${begun.arn} ended ${done.buildStatus} with no answers`);
    return Object.fromEntries(
      String(said.value)
        .trim()
        .split(/\s+/)
        .map((one) => one.split("=")),
    ) as { [name: string]: string };
  };

  /** Puts a file under in/ as a computer does. */
  const put = async (key: string, body: string | Uint8Array) => {
    const file = join(scratch, `body-${sha256(key).slice(0, 16)}`);
    writeFileSync(file, body);
    return call(
      await starter(),
      "s3api",
      "put-object",
      "--bucket",
      bucket,
      "--key",
      key,
      "--body",
      file,
      "--if-none-match",
      "*",
    );
  };
  const signedAddress = async (key: string): Promise<string> =>
    call(await starter(), "s3", "presign", `s3://${bucket}/${key}`, "--expires-in", "3600");

  const names = (machine: Machine, value: (name: string) => string): Input =>
    Object.fromEntries(DOORS[machine].map((name) => [name, value(name)]));
  const variablesOf = (environment: Answered): Input =>
    Object.fromEntries(
      environment.environmentVariables.map((one: Answered) => [
        one.name,
        `${one.type} ${one.value}`,
      ]),
    );
  /** Holds a build to its project, but for the names that its start gave. */
  const asItsProject = async (machine: Machine, arn: string, input: Input) => {
    const ran = await build(arn);
    const { projects } = await admin(
      "codebuild",
      "batch-get-projects",
      "--names",
      project[machine],
    );
    const own = projects[0];
    const wrong: string[] = [];
    const same = (what: string, one: unknown, other: unknown) => {
      if (JSON.stringify(one) !== JSON.stringify(other))
        wrong.push(`${what} is ${JSON.stringify(one)}, not ${JSON.stringify(other)}`);
    };
    same("the project", ran.projectName, project[machine]);
    same("the image", ran.environment.image, own.environment.image);
    same("the role", ran.serviceRole, own.serviceRole);
    same("the command", ran.source.buildspec, own.source.buildspec);
    same("the source", ran.source.type, own.source.type);
    const expected = {
      ...variablesOf(own.environment),
      ...Object.fromEntries(DOORS[machine].map((name) => [name, `PLAINTEXT ${input[name]}`])),
    } as { [name: string]: string };
    const found = variablesOf(ran.environment);
    for (const name of new Set([...Object.keys(expected), ...Object.keys(found)]))
      same(`the variable ${name}`, found[name], expected[name]);
    if (wrong.length > 0) throw new Failed(`${project[machine]}: ${wrong.join("; ")}`);
  };
  /** Starts each door with `input` and `more`, and holds each build to its project. */
  const doorsHold = async (value: (name: string) => string, more: Input = {}) => {
    for (const machine of MACHINES) {
      const input = names(machine, value);
      const arn = await begun(machine, { ...input, ...more });
      await asItsProject(machine, arn, input);
      await stop(arn);
    }
  };

  // ------------------------------------------------------- the repository of 10 and 11

  const repository = (options.given.repository ?? "").replace(/\/+$/, "").replace(/\.git$/, "");
  const git = async (words: readonly string[], input?: string): Promise<string> => {
    halt();
    const environment = { ...plain, GIT_TERMINAL_PROMPT: "0" };
    const ran = await world.run("git", ["-C", scratch, ...words], environment, input);
    if (ran.code !== 0) throw new Error(`git ${words[0]}: ${ran.err.trim()}`);
    return ran.out.trim();
  };
  const publicHalf = async (key: string): Promise<string> =>
    (await admin("kms", "get-public-key", "--key-id", key)).PublicKey;
  const arnOfKey = (id: string | undefined) =>
    `arn:${partition}:kms:${region}:${account}:key/${id}`;
  let isRepository = false;
  /** Waits until the default branch's `file` names each of `texts`. */
  const letIn = async (file: string, texts: readonly string[], help: string) => {
    if (!isRepository) await git(["init", "--quiet", "--bare"]);
    isRepository = true;
    let isSaid = false;
    const isIn = async () => {
      await git(["fetch", "--quiet", "--depth", "1", repository, "HEAD"]);
      const policy = await git(["show", `FETCH_HEAD:${file}`]).catch(() => "");
      if (texts.every((text) => policy.includes(text))) return true;
      if (!isSaid) world.say(`waiting: ${file} on the default branch of ${repository} ${help}`);
      isSaid = true;
      return undefined;
    };
    try {
      await until(file, minutes(options.wait), isIn, 30);
    } catch (fault) {
      if (!(fault instanceof Failed)) throw fault;
      throw new NotShown(
        `${file} of ${repository} does not name the pool after ${options.wait} minutes`,
      );
    }
  };

  // --------------------------------------------------------------------- the points

  const DIGEST = Buffer.from(sha256("prove"), "hex").toString("base64");
  const signs = (key: string) =>
    `kms sign --key-id ${key} --message ${DIGEST} --message-type DIGEST --signing-algorithm ECDSA_SHA_256`;
  const reads = `secretsmanager get-secret-value --secret-id ${secret} --query VersionId`;
  const own = '"runs/$CODEBUILD_BUILD_ARN';
  const once = "--if-none-match '*'";
  const writes = (key: string) =>
    `aws s3api put-object --bucket ${bucket} --key ${key} --body small`;

  const points: { readonly [point: number]: () => Promise<void> } = {
    1: async () => {
      await doorsHold((name) => `proof-${name.toLowerCase()}`);
      for (const machine of MACHINES) {
        const builds = async () =>
          (
            await admin(
              "codebuild",
              "list-builds-for-project",
              "--project-name",
              project[machine],
              "--max-items",
              "100",
            )
          ).ids as string[];
        const before = await builds();
        const input = names(machine, () => "proof");
        for (const missing of DOORS[machine]) {
          const { [missing]: _, ...rest } = input;
          const { status, cause, arn } = await start(machine, rest);
          if (arn !== undefined || status !== "FAILED" || !cause.includes(missing))
            throw new Failed(
              `${project[machine]} without ${missing} ended ${status}, ${arn === undefined ? "with no build" : `with the build ${arn}`}: ${cause}`,
            );
        }
        const more = (await builds()).filter((id) => !before.includes(id));
        if (more.length > 0) throw new Failed(`${project[machine]} built ${more.join(", ")}`);
      }
    },
    2: () =>
      doorsHold((name) => `proof-${name.toLowerCase()}`, {
        ProjectName: "another",
        ImageOverride: options.base.own,
        BuildspecOverride: buildspec(["true"]),
        ServiceRoleOverride: principal,
        POOL_NAME: "another",
        POOL_KEY: "another",
        MORE: "another",
      }),
    3: async () => {
      const answers: { [name: string]: string } = {};
      for (const machine of MACHINES) {
        const asked = call(
          await starter(),
          "codebuild",
          "start-build",
          "--project-name",
          project[machine],
        );
        answers[project[machine]] = await answer(
          asked.then(({ build }) => running.add(idOf(build.arn))),
        );
      }
      hold(answers, Object.fromEntries(Object.keys(answers).map((name) => [name, DENIED])));
    },
    4: async () => {
      const other = `arn:${partition}:codebuild:${region}:${account}:build/${project.run}:00000000-0000-4000-8000-00000000000a`;
      hold(
        await tried("run", [
          `try own ${writes(`${own}/x"`)} ${once}`,
          `try another-builds ${writes(`runs/${other}/x`)} ${once}`,
        ]),
        { own: OK, "another-builds": DENIED },
      );
    },
    5: async () => {
      hold(
        await tried("run", [
          `try first ${writes(`${own}/x"`)} ${once}`,
          `try second ${writes(`${own}/x"`)} ${once}`,
          `try no-condition ${writes(`${own}/x"`)}`,
        ]),
        { first: OK, second: CONDITION, "no-condition": DENIED },
      );
      const key = `in/${world.random(16)}/x`;
      hold(
        {
          "computer-first": await answer(put(key, "x")),
          "computer-second": await answer(put(key, "y")),
        },
        { "computer-first": OK, "computer-second": CONDITION },
      );
    },
    6: () => doorsHold((name) => `-'";$(id) ${name}`),
    7: async () => {
      const target = `${bucket} ${own}/large"`;
      hold(await tried("run", [`upload first ${target}`, `upload second ${target}`]), {
        first: OK,
        second: CONDITION,
      });
    },
    8: async () => {
      const key = `in/${world.random(16)}/x`;
      await put(key, "x");
      hold(
        await tried(
          "run",
          [
            'fetch address "$SOURCE"',
            `try read aws s3api get-object --bucket ${bucket} --key ${key} got`,
            `try list aws s3api list-objects-v2 --bucket ${bucket}`,
          ],
          { SOURCE: await signedAddress(key) },
        ),
        { address: OK, read: DENIED, list: DENIED },
      );
    },
    9: async () => {
      const asks = {
        checks: signs(made.ChecksKey as string),
        versions: signs(made.VersionsKey as string),
        secret: reads,
      };
      const may: { readonly [who: string]: readonly string[] } = {
        run: [],
        sign: ["checks", "secret"],
        release: ["versions", "secret"],
        starter: [],
      };
      const answers: { [name: string]: string } = {};
      const right: { [name: string]: readonly string[] } = {};
      for (const [who, rights] of Object.entries(may)) {
        const found: { [name: string]: string } = {};
        if (who === "starter")
          for (const [ask, words] of Object.entries(asks))
            found[ask] = await answer(call(await starter(), ...words.split(" ")));
        else
          Object.assign(
            found,
            await tried(
              who as Machine,
              Object.entries(asks).map(([ask, words]) => `try ${ask} aws ${words}`),
            ),
          );
        for (const ask of Object.keys(asks)) {
          answers[`${who} and ${ask}`] = found[ask] ?? "no answer";
          right[`${who} and ${ask}`] = rights.includes(ask) ? OK : DENIED;
        }
      }
      hold(answers, right);
    },
    10: async () => {
      const key = arnOfKey(made.ChecksKey);
      const half = await publicHalf(key);
      await letIn(
        ".config/sluice.toml",
        [pool, key],
        `has to name the pool ${pool} in ${region}, with a signer whose kms is ${key} and whose public is ${half}`,
      );
      await git(["fetch", "--quiet", "--depth", "1", repository, options.branch]);
      const revision = await git(["rev-parse", "FETCH_HEAD^{commit}"]);
      const objects = await git(["rev-list", "--objects", "--no-walk", revision]);
      // git writes the pack to a file and prints the name that it gave it.
      const pack = await git(["pack-objects", "--quiet", "source"], `${objects}\n`);
      const checks = Array.from({ length: 200 }, (_, n) => `proof:${n}-`.padEnd(128, "x"));
      const claim = `pool/${pool}/1-${world.random(6)}`;
      const begin = sha256(`${pool}\n${repository.toLowerCase()}\n${claim}`).slice(0, 32);
      const run = JSON.stringify({
        branch: options.branch,
        base: revision,
        combination: null,
        revision,
        checks,
        since: null,
        system,
        no_replay: false,
      });
      // The signed addresses live as long as the session that signs them.
      await starter(0);
      await put(`in/${begin}/run.json`, run);
      await put(`in/${begin}/source.pack`, readFileSync(join(scratch, `source-${pack}.pack`)));
      const ran = await begun(
        "run",
        {
          SLUICE_CLAIM: claim,
          SLUICE_RUN: await signedAddress(`in/${begin}/run.json`),
          SLUICE_RUN_SHA256: sha256(run),
          SLUICE_SOURCE: await signedAddress(`in/${begin}/source.pack`),
        },
        begin,
      );
      const done = await ended(ran);
      if (done.buildStatus !== "SUCCEEDED") throw new Failed(`the run ${ran} ${done.buildStatus}`);
      const signing = await begun(
        "sign",
        {
          SLUICE_REPOSITORY: repository,
          SLUICE_CLAIM: claim,
          SLUICE_RUN: `in/${begin}/run.json`,
          SLUICE_RUN_SHA256: sha256(run),
          SLUICE_RUN_BUILD: ran,
        },
        `${begin}-sign-1`,
      );
      const signed = await ended(signing);
      if (signed.buildStatus !== "SUCCEEDED")
        throw new Failed(`the signature ${signing} ${signed.buildStatus}`);
      const file = join(scratch, "signed-result.json");
      await call(
        await starter(),
        "s3api",
        "get-object",
        "--bucket",
        bucket,
        "--key",
        `runs/${signing}/signed-result.json`,
        file,
      );
      isSigned(JSON.parse(readFileSync(file, "utf8")), half, { claim, checks, repository });
    },
    11: async () => {
      const installation = options.given.installation as string;
      await letIn(
        ".config/timber.toml",
        [project.release, arnOfKey(made.VersionsKey)],
        `has to name the project ${project.release} in ${region}, with a signer whose kms is ${arnOfKey(made.VersionsKey)}`,
      );
      const apply = async (records: string, address = repository) => {
        const id = world.random(16);
        const begin = sha256(`${pool}\n${repository.toLowerCase()}\n${id}`).slice(0, 32);
        await put(`in/${begin}/records.json`, records);
        return begun(
          "release",
          {
            TIMBER_REPOSITORY: address,
            TIMBER_ACT: "apply",
            TIMBER_BRANCH: options.branch,
            TIMBER_INSTALLATION: installation,
            TIMBER_RECORDS: `in/${begin}/records.json`,
          },
          begin,
        );
      };
      const line = async () => {
        const { Contents = [] } = await admin(
          "s3api",
          "list-objects-v2",
          "--bucket",
          bucket,
          "--prefix",
          "applied/",
        );
        const keys = Contents.map((one: Answered) => one.Key as string).filter((key: string) =>
          key.endsWith(`/${installation}.json`),
        );
        if (keys.length !== 1)
          throw new Failed(`applied/ holds ${keys.length} lines of ${installation}, not 1`);
        const file = join(scratch, "applied.json");
        await admin("s3api", "get-object", "--bucket", bucket, "--key", keys[0], file);
        return readFileSync(file, "utf8");
      };
      const newest = options.records as string;
      const two = await Promise.all([apply(newest), apply(newest)]);
      const [one, other] = (await Promise.all(two.map(ended))) as [Answered, Answered];
      const winners = [one, other].filter(({ buildStatus }) => buildStatus === "SUCCEEDED");
      if (winners.length === 2 && !overlap(one, other))
        throw new NotShown("the two deploys did not run at once. Run the point again.");
      if (winners.length !== 1)
        throw new Failed(`${winners.length} of two deploys at once succeeded, not 1`);
      const after = await line();
      if (JSON.parse(after).build !== winners[0].arn)
        throw new Failed(`the line of ${installation} names ${JSON.parse(after).build}`);

      const spelled = `${repository.replace(/^(https:\/\/[^/]+)(.*)$/, (_, host, path) => `${host}${path.toUpperCase()}`)}.git`;
      for (const address of [repository, spelled]) {
        const old = await ended(await apply(options.olderRecords as string, address));
        const phase = old.phases?.find(({ phaseType }: Answered) => phaseType === "BUILD");
        if (old.buildStatus !== "FAILED" || phase?.phaseStatus !== "FAILED")
          throw new Failed(`an older chain of ${address} ended ${old.buildStatus}`);
        if ((await line()) !== after)
          throw new Failed(`an older chain of ${address} changed the line of ${installation}`);
      }
      // So the older chain was refused for its age, and not for a fault of the pool.
      const again = await ended(await apply(newest));
      if (again.buildStatus !== "SUCCEEDED")
        throw new Failed(`the same move, applied again, ended ${again.buildStatus}`);
    },
    12: async () => {
      const image = options.given["next-image"] as string;
      const marker = join(scratch, "marker");
      writeFileSync(marker, "x");
      const kept = ["--bucket", bucket, "--key", "applied/prove"];
      await admin("s3api", "put-object", ...kept, "--body", marker);
      await admin(
        "cloudformation",
        "update-stack",
        "--stack-name",
        stack as string,
        "--use-previous-template",
        "--parameters",
        listed({ ...parameters(), RunImage: image }),
        "--capabilities",
        "CAPABILITY_NAMED_IAM",
      );
      await settled("UPDATE_COMPLETE");
      const { projects } = await admin("codebuild", "batch-get-projects", "--names", project.run);
      if (projects[0].environment.image !== image)
        throw new Failed(`the run machine's image is ${projects[0].environment.image}`);
      await down();
      await admin("s3api", "head-object", ...kept);
      for (const key of [made.ChecksKey, made.VersionsKey]) {
        const { KeyMetadata } = await admin("kms", "describe-key", "--key-id", key as string);
        if (KeyMetadata.KeyState !== "Enabled")
          throw new Failed(`the key ${key} is ${KeyMetadata.KeyState}`);
      }
    },
  };

  // --------------------------------------------------------------------------- the run

  world.say(`the pool ${pool} in ${account}, ${region}`);
  let isUp = false;
  try {
    await up();
    isUp = true;
    for (const point of wanted) {
      try {
        await (points[point] as () => Promise<void>)();
        report(point, "shown");
      } catch (fault) {
        if (fault instanceof Stopped) throw fault;
        report(
          point,
          fault instanceof NotShown
            ? `not shown, ${fault.message}`
            : `failed, ${(fault as Error).message}`,
        );
      }
    }
  } catch (fault) {
    const why = `${isUp ? "" : "the pool did not come up: "}${(fault as Error).message}`;
    for (const point of wanted) if (!outcomes.has(point)) report(point, `not shown, ${why}`);
  }
  const went = await clean();

  const told = options.points.map((point) => outcomes.get(point));
  if (!isUp || !went || told.some((one) => one?.startsWith("failed"))) return 1;
  return told.every((one) => one === "shown") ? 0 : 3;
};

/** The day of a time that AWS gives as a text or as seconds. */
const day = (time: string | number): string =>
  new Date(typeof time === "number" ? time * 1000 : time).toISOString().slice(0, 10);

/** Whether two builds ran at one time. */
const overlap = (one: Answered, other: Answered): boolean => {
  const at = (time: string | number) => new Date(typeof time === "number" ? time * 1000 : time);
  return at(one.startTime) < at(other.endTime) && at(other.startTime) < at(one.endTime);
};

/** Holds a signed result to its key, its run and its repository. */
const isSigned = (
  result: Answered,
  half: string,
  run: { readonly claim: string; readonly checks: readonly string[]; readonly repository: string },
) => {
  const { payload, payloadType, signatures } = result;
  const body = Buffer.from(payload, "base64");
  // DSSE's encoding, which the key signs.
  const encoded = Buffer.concat([
    Buffer.from(`DSSEv1 ${Buffer.byteLength(payloadType)} ${payloadType} ${body.length} `),
    body,
  ]);
  const key = createPublicKey({ key: Buffer.from(half, "base64"), format: "der", type: "spki" });
  if (!verify("sha256", encoded, key, Buffer.from(signatures[0].sig, "base64")))
    throw new Failed("the signed result is not of the pool's key");
  const { annotations } = JSON.parse(body.toString()).predicate.configuration.find(
    ({ name }: Answered) => name === "executor",
  );
  const said = JSON.stringify([annotations.claim, annotations.checks, annotations.repository]);
  if (said !== JSON.stringify([run.claim, run.checks, run.repository]))
    throw new Failed("the signed result is of another run");
};

if (import.meta.main) {
  let isStopped = false;
  process.on("SIGINT", () => {
    isStopped = true;
    console.log("stopping: the pool is taken down first");
  });
  process.exitCode = await main(process.argv.slice(2), {
    run: async (program, words, environment, input) => {
      const child = Bun.spawn([program, ...words], {
        env: { ...environment },
        stdin: input === undefined ? "ignore" : Buffer.from(input),
        stdout: "pipe",
        stderr: "pipe",
        // So Ctrl-C reaches the script alone, which then takes the pool down.
        detached: true,
      });
      const [out, err, code] = await Promise.all([
        new Response(child.stdout).text(),
        new Response(child.stderr).text(),
        child.exited,
      ]);
      return { code, out, err };
    },
    say: (line) => console.log(line),
    sleep: (seconds) => Bun.sleep(seconds * 1000),
    now: () => Date.now() / 1000,
    random: (bytes) => randomBytes(bytes).toString("hex"),
    environment: process.env,
    stopped: () => isStopped,
  });
}
