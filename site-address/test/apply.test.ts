// The site-address spec's scenarios on the apply: "The apply's refusals",
// one table of apply-cases/ (wrong-input-is-one-table-of-cases-for-each-input),
// "An apply that runs", "The user's logins", "No GitHub login", "The
// state's folder" and "No XDG_STATE_HOME". Each runs scripts/apply.sh from
// a place of a scratch git repository, with a stub alchemy at the
// project's node_modules/.bin/ and a stub gh first on PATH, each of which
// records what it was given; it reaches neither Alchemy nor GitHub.
import { afterEach, describe, expect, test } from "bun:test";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const here = join(import.meta.dir, "..");
const script = join(here, "scripts", "apply.sh");
const cases = join(here, "apply-cases");

// The stub alchemy: its working folder, its arguments and its environment,
// each run's into a folder of its own under STUB_RECORDS.
const alchemyStub = `#!/bin/sh
run="$STUB_RECORDS/alchemy.$$"
mkdir -p "$run"
pwd -P >"$run/cwd"
for arg; do printf '%s\\n' "$arg"; done >"$run/args"
env >"$run/env"
`;

// The stub gh: `gh auth token` prints STUB_GH_TOKEN, or fails as gh does
// where it holds no login.
const ghStub = `#!/bin/sh
[ "$1 $2" = "auth token" ] || { echo "stub gh: $*" >&2; exit 2; }
[ -n "\${STUB_GH_TOKEN:-}" ] || { echo "no oauth token found for github.com" >&2; exit 1; }
printf '%s\\n' "$STUB_GH_TOKEN"
`;

interface Scratch {
  readonly root: string;
  readonly place: string;
  readonly project: string;
  readonly bin: string;
  readonly records: string;
  readonly home: string;
}

const made: string[] = [];
afterEach(() => {
  for (const root of made.splice(0)) rmSync(root, { recursive: true, force: true });
});

// git with none of the user's own configuration.
const git = (cwd: string, ...args: string[]) => {
  const run = Bun.spawnSync(["git", ...args], {
    cwd,
    env: {
      PATH: process.env.PATH ?? "",
      HOME: cwd,
      GIT_CONFIG_NOSYSTEM: "1",
      GIT_CONFIG_GLOBAL: "/dev/null",
      GIT_AUTHOR_NAME: "test",
      GIT_AUTHOR_EMAIL: "test@example.invalid",
      GIT_COMMITTER_NAME: "test",
      GIT_COMMITTER_EMAIL: "test@example.invalid",
    },
  });
  if (run.exitCode !== 0) throw new Error(`git ${args.join(" ")}: ${run.stderr.toString()}`);
  return run.stdout.toString().trim();
};

const executable = (path: string, text: string) => {
  writeFileSync(path, text);
  chmodSync(path, 0o755);
};

/** A scratch git repository holding the project's apply, a place cut from it, the stubs, and a home. */
const scratch = (): Scratch => {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "site-address-apply-")));
  made.push(root);
  const repository = join(root, "repository");
  mkdirSync(join(repository, "site-address", "scripts"), { recursive: true });
  copyFileSync(script, join(repository, "site-address", "scripts", "apply.sh"));
  writeFileSync(join(repository, "site-address", "alchemy.run.ts"), "export {};\n");
  git(repository, "init", "-q", "-b", "main");
  git(repository, "add", ".");
  git(repository, "commit", "-q", "-m", "the site's address");
  const place = join(root, "place");
  git(repository, "worktree", "add", "-q", "-b", "place", place);
  const project = join(place, "site-address");
  mkdirSync(join(project, "node_modules", ".bin"), { recursive: true });
  executable(join(project, "node_modules", ".bin", "alchemy"), alchemyStub);
  const bin = join(root, "bin");
  mkdirSync(bin);
  executable(join(bin, "gh"), ghStub);
  const records = join(root, "records");
  mkdirSync(records);
  const home = join(root, "home");
  mkdirSync(home);
  return { root, place, project, bin, records, home };
};

type Environment = Readonly<Record<string, string | undefined>>;

// The run's environment: the stubs first on PATH, a scratch home, Alchemy's
// telemetry off, a token from gh and the state under the scratch folder,
// with `env` over it, a variable given as undefined left out.
const environment = (at: Scratch, env: Environment): Record<string, string> => {
  const all: Environment = {
    PATH: `${at.bin}:${process.env.PATH ?? ""}`,
    HOME: at.home,
    ALCHEMY_TELEMETRY_DISABLED: "1",
    STUB_RECORDS: at.records,
    STUB_GH_TOKEN: "ghs_test",
    XDG_STATE_HOME: join(at.root, "state"),
    ...env,
  };
  return Object.fromEntries(
    Object.entries(all).filter((entry): entry is [string, string] => entry[1] !== undefined),
  );
};

const words = (run: { stdout: Buffer; stderr: Buffer; exitCode: number | null }) => ({
  exit: run.exitCode,
  stdout: run.stdout.toString(),
  stderr: run.stderr.toString(),
});

/** Runs the place's apply with `args`, from the place. */
const apply = (at: Scratch, args: readonly string[], env: Environment = {}) =>
  words(
    Bun.spawnSync(["sh", join(at.project, "scripts", "apply.sh"), ...args], {
      cwd: at.place,
      env: environment(at, env),
    }),
  );

/** What the stub alchemy was given, one entry a run. */
const alchemyRuns = (at: Scratch) =>
  readdirSync(at.records)
    .filter((name) => name.startsWith("alchemy."))
    .map((name) => {
      const run = join(at.records, name);
      const env = new Map(
        readFileSync(join(run, "env"), "utf8")
          .split("\n")
          .filter((line) => line.includes("="))
          .map((line) => [line.slice(0, line.indexOf("=")), line.slice(line.indexOf("=") + 1)]),
      );
      return {
        cwd: readFileSync(join(run, "cwd"), "utf8").trim(),
        args: readFileSync(join(run, "args"), "utf8").split("\n").slice(0, -1),
        env,
      };
    });

// Every file under `dir`, but those under `skip`.
const files = (dir: string, skip: string): string[] =>
  readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (path === skip) return [];
    return statSync(path).isDirectory() ? files(path, skip) : [path];
  });

// The case's first line read as sh reads a command's words: its leading
// assignments the run's environment, the rest the apply's arguments.
const runner = `script=$2
eval "set -- $1"
while [ $# -gt 0 ]; do
  case $1 in
  [A-Za-z_]*=*) export "$1"; shift ;;
  *) break ;;
  esac
done
exec sh "$script" "$@"
`;

describe("The apply's refusals", () => {
  const names = readdirSync(cases).sort();

  test("apply-cases/ holds a case for each kind of refusal", () => {
    expect(names.length).toBeGreaterThanOrEqual(8);
  });

  for (const name of names) {
    test(`apply-cases/${name}: it answers with the case's exit and words, and runs no alchemy`, () => {
      const [line = "", exit = "", ...said] = readFileSync(join(cases, name), "utf8").split("\n");
      const at = scratch();
      const run = words(
        Bun.spawnSync(
          ["sh", "-c", runner, "runner", line, join(at.project, "scripts", "apply.sh")],
          { cwd: at.place, env: environment(at, {}) },
        ),
      );
      expect(run).toEqual({ exit: Number(exit), stdout: "", stderr: said.join("\n") });
      expect(alchemyRuns(at)).toEqual([]);
    });
  }
});

describe("The apply is the user's alone", () => {
  test("An apply that runs: alchemy deploy --stage boomdrive-dev on the project's alchemy.run.ts, with what follows --", () => {
    const at = scratch();
    expect(apply(at, ["--", "--dry-run"])).toEqual({ exit: 0, stdout: "", stderr: "" });
    expect(alchemyRuns(at).map((run) => run.args)).toEqual([
      [
        "deploy",
        "--stage",
        "boomdrive-dev",
        "--config",
        join(at.project, "alchemy.run.ts"),
        "--dry-run",
      ],
    ]);
  });

  test("An apply that names its stage: --stage boomdrive-dev is the apply's own, and not passed on twice", () => {
    const at = scratch();
    expect(apply(at, ["--stage", "boomdrive-dev", "--", "--adopt"]).exit).toBe(0);
    expect(alchemyRuns(at).map((run) => run.args)).toEqual([
      [
        "deploy",
        "--stage",
        "boomdrive-dev",
        "--config",
        join(at.project, "alchemy.run.ts"),
        "--adopt",
      ],
    ]);
  });
});

describe("The apply signs in by the user's own logins", () => {
  test("The user's logins: alchemy sees no Cloudflare credential and no CI, and GITHUB_TOKEN from gh, which no file holds", () => {
    const at = scratch();
    const run = apply(at, [], {
      CLOUDFLARE_API_TOKEN: "cf_test",
      CLOUDFLARE_ACCOUNT_ID: "account_test",
      CI: "true",
    });
    expect(run.exit).toBe(0);
    const [seen] = alchemyRuns(at);
    expect(seen?.env.has("CLOUDFLARE_API_TOKEN")).toBe(false);
    expect(seen?.env.has("CLOUDFLARE_ACCOUNT_ID")).toBe(false);
    expect(seen?.env.has("CI")).toBe(false);
    expect(seen?.env.get("GITHUB_TOKEN")).toBe("ghs_test");
    // The stub's own records aside, no file the run leaves holds the token.
    const left = files(at.root, at.records).filter((path) =>
      readFileSync(path).toString("latin1").includes("ghs_test"),
    );
    expect(left).toEqual([]);
  });

  test("No GitHub login: it exits 1 naming gh auth login, and runs no alchemy", () => {
    const at = scratch();
    const run = apply(at, [], { STUB_GH_TOKEN: "" });
    expect(run.exit).toBe(1);
    expect(run.stderr).toContain("gh auth login");
    expect(alchemyRuns(at)).toEqual([]);
  });
});

describe("The program's state is outside every tree and clone", () => {
  test("The state's folder: alchemy runs in <XDG_STATE_HOME>/boomdrive/site-address, which the run made, and not in the place or the git common dir", () => {
    const at = scratch();
    const state = join(at.root, "state");
    expect(existsSync(state)).toBe(false);
    expect(apply(at, [], { XDG_STATE_HOME: state }).exit).toBe(0);
    const [seen] = alchemyRuns(at);
    expect(seen?.cwd).toBe(join(state, "boomdrive", "site-address"));
    const common = git(at.place, "rev-parse", "--path-format=absolute", "--git-common-dir");
    expect(seen?.cwd.startsWith(`${at.place}/`)).toBe(false);
    expect(seen?.cwd.startsWith(`${realpathSync(common)}/`)).toBe(false);
  });

  for (const [what, value] of [
    ["unset", undefined],
    ["empty", ""],
  ] as const) {
    test(`No XDG_STATE_HOME, ${what}: alchemy runs in <home>/.local/state/boomdrive/site-address`, () => {
      const at = scratch();
      expect(apply(at, [], { XDG_STATE_HOME: value }).exit).toBe(0);
      const [seen] = alchemyRuns(at);
      expect(seen?.cwd).toBe(join(at.home, ".local", "state", "boomdrive", "site-address"));
    });
  }
});
