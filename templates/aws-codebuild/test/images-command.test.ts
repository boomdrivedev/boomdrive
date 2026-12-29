// images.ts on stand-ins for docker, for timber and for the fetch, with archives
// made up here. images-try.ts runs the same code with the real docker.
import { afterEach, describe, expect, test } from "bun:test";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { archiveOf, main, type Ran, type System, type Tool, USAGE } from "../images.ts";
import { addressOf, release, sha256, systems, VERSIONS } from "./images.ts";
import { at, load, text } from "./pool.ts";

const made: string[] = [];
afterEach(() => {
  for (const path of made.splice(0)) rmSync(path, { recursive: true, force: true });
});
const scratch = () => {
  const path = mkdtempSync(join(tmpdir(), "images-command-"));
  made.push(path);
  return path;
};

const archive = (tool: Tool, system: System) => Buffer.from(`the ${tool} of ${system}`);
const good = () => release(archive);

interface Call {
  readonly program: string;
  readonly words: readonly string[];
}
interface Changes {
  /** The text of the file of programs, null for no file. */
  readonly programs?: string | null;
  /** What the server has at an address, in place of the release's file: an error fails the fetch. */
  readonly served?: { readonly [address: string]: Uint8Array | undefined | Error };
  readonly timber?: (tool: string) => Ran | undefined;
  readonly docker?: (tag: string) => Ran | undefined;
  /** What buildx writes for a push, null for nothing. */
  readonly metadata?: string | null;
}

/** The value that follows `name`, each time that it stands in `words`. */
const after = (words: readonly string[], name: string) =>
  words.flatMap((word, place) => (word === name ? [words[place + 1] ?? ""] : []));
const only = (words: readonly string[], name: string) => {
  const [value, ...more] = after(words, name);
  if (value === undefined || more.length > 0) throw new Error(`${name} stands not once`);
  return value;
};

/** The digest that the stand-in gives an image, of its name. */
const digestOf = (tag: string) => `sha256:${sha256(Buffer.from(tag))}`;
const FINE: Ran = { code: 0, out: "", err: "" };

/** Runs the command on the stand-ins, and tells all that it asked for. */
const command = async (given: readonly string[], changes: Changes = {}) => {
  const { files, programs } = good();
  const file = join(scratch(), "programs.json");
  const named = changes.programs === undefined ? programs : changes.programs;
  if (named !== null) writeFileSync(file, named);
  const calls: Call[] = [];
  const addresses: string[] = [];
  const lines: string[] = [];
  /** What each build saw in its folder: each file's name and bytes. */
  const seen: { [tag: string]: { [name: string]: string } } = {};
  /** The command's own scratch folders, by what it hands to a program. */
  const folders = new Set<string>();

  const exit = await main(given, {
    run: async (program, words) => {
      calls.push({ program, words });
      if (program === "timber") {
        folders.add(dirname(only(words, "--proof")));
        for (const path of [only(words, "--proof"), ...after(words, "--file")])
          if (!existsSync(path)) throw new Error(`${path} is not there for timber`);
        return changes.timber?.(only(words, "--component")) ?? FINE;
      }
      const tag = only(words, "--tag");
      const folder = words.at(-1) ?? "";
      folders.add(dirname(folder));
      seen[tag] = Object.fromEntries(
        readdirSync(folder).map((name) => [name, readFileSync(join(folder, name), "utf8")]),
      );
      const ran = changes.docker?.(tag) ?? FINE;
      const [metadata] = after(words, "--metadata-file");
      if (ran.code === 0 && metadata !== undefined && changes.metadata !== null)
        writeFileSync(
          metadata,
          changes.metadata ?? JSON.stringify({ "containerimage.digest": digestOf(tag) }),
        );
      return ran;
    },
    fetch: async (address) => {
      addresses.push(address);
      const { served = {} } = changes;
      const answer = Object.hasOwn(served, address) ? served[address] : files.get(address);
      if (answer instanceof Error) throw answer;
      return answer;
    },
    say: (line) => lines.push(line),
    programs: file,
  });
  const builds = calls.filter(({ program }) => program === "docker").map(({ words }) => words);
  return { exit, lines, said: lines.join("\n"), calls, builds, addresses, seen, folders, file };
};

const TAGS = systems.flatMap((system) => [
  `pool-run:${VERSIONS.sluice}-${system}`,
  `pool-tools:${VERSIONS.timber}-${system}`,
]);

// ------------------------------------------------------------- what is wrong at once

/** Each kind of wrong input, with the answer's first line. `<file>` is the file's path. */
const refusals: {
  readonly "command line": { what: string; words: string[]; says: string }[];
  readonly file: { what: string; file: unknown; words?: string[]; says: string }[];
} = JSON.parse(readFileSync(join(import.meta.dir, "images-refusals.json"), "utf8"));

/** The good file of programs, with `file` laid over it. A null takes a key away. */
const over = (base: unknown, change: unknown): unknown => {
  const isTable = (value: unknown): value is { [key: string]: unknown } =>
    typeof value === "object" && value !== null && !Array.isArray(value);
  if (!isTable(base) || !isTable(change)) return change;
  const laid = { ...base };
  for (const [key, value] of Object.entries(change))
    if (value === null) delete laid[key];
    else laid[key] = over(laid[key], value);
  return laid;
};

describe("a wrong command line prints the usage, exits 2 and starts nothing", () => {
  for (const { what, words, says } of refusals["command line"])
    test(what, async () => {
      const { exit, lines, calls, addresses } = await command(words);
      expect({ exit, lines, calls, addresses }).toEqual({
        exit: 2,
        lines: [says, USAGE],
        calls: [],
        addresses: [],
      });
    });
});

describe("a wrong file of programs exits 2, by its name, and starts nothing", () => {
  for (const { what, file: change, words = [], says } of refusals.file)
    test(what, async () => {
      // A text stands for the whole file, and a table is laid over the good one.
      const programs =
        typeof change === "string"
          ? change
          : JSON.stringify(over(JSON.parse(good().programs), change));
      const { exit, lines, calls, addresses, file } = await command(words, { programs });
      expect({ exit, lines, calls, addresses }).toEqual({
        exit: 2,
        lines: [says.replace("<file>", file)],
        calls: [],
        addresses: [],
      });
    });
});

test("no file yet says so, and names the option for a team's own", async () => {
  const { exit, said, calls, addresses } = await command([], { programs: null });
  expect(exit).toBe(2);
  expect(said).toContain("Boomdrive names no programs for a pool's images yet");
  expect(said).toContain("--programs");
  expect({ calls, addresses }).toEqual({ calls: [], addresses: [] });
});

test("a team's own file that is not there is named", async () => {
  const path = join(scratch(), "none.json");
  const { exit, said, calls } = await command(["--programs", path]);
  expect(exit).toBe(2);
  expect(said).toStartWith(`${path} can't be read: `);
  expect(calls).toEqual([]);
});

test("a team's own file is taken in place of Boomdrive's", async () => {
  const path = join(scratch(), "ours.json");
  writeFileSync(path, good().programs);
  const { exit, builds } = await command(["--programs", path], { programs: null });
  expect(exit).toBe(0);
  expect(builds).toHaveLength(4);
});

test("a system that is not built may be left out of the file", async () => {
  const x64 = { "linux-x64": null };
  const programs = over(JSON.parse(good().programs), {
    sluice: { sha256: x64 },
    timber: { sha256: x64 },
  });
  const { exit } = await command(["--system", "linux-arm64"], {
    programs: JSON.stringify(programs),
  });
  expect(exit).toBe(0);
});

test("--help prints the usage and exits 0", async () => {
  const { exit, lines, calls, addresses } = await command(["--help"]);
  expect({ exit, lines, calls, addresses }).toEqual({
    exit: 0,
    lines: [USAGE],
    calls: [],
    addresses: [],
  });
});

// ------------------------------------------------------------ the check of the programs

test("each tool's proof is judged by timber for its archives, before any build", async () => {
  const { exit, calls, folders } = await command([]);
  expect(exit).toBe(0);
  expect(calls.map(({ program }) => program)).toEqual([
    "timber",
    "timber",
    "docker",
    "docker",
    "docker",
    "docker",
  ]);
  const [folder = ""] = folders;
  for (const [place, tool] of (["sluice", "timber"] as const).entries())
    expect(calls[place]?.words).toEqual([
      "verify",
      "--proof",
      join(folder, `${tool}-timber-proof.json`),
      ...systems.flatMap((system) => ["--file", join(folder, "programs", archiveOf(tool, system))]),
      "--policy-file",
      join(import.meta.dir, `../images/trust/${tool}.toml`),
      "--policy",
      "channel:beta",
      "--repository",
      `https://github.com/boomdrivedev/${tool}`,
      "--component",
      tool,
    ]);
});

test("the images are built from the very bytes that were checked, and from no other file", async () => {
  const { seen } = await command([]);
  const checked = Object.fromEntries(
    (["sluice", "timber"] as const).flatMap((tool) =>
      systems.map((system) => [archiveOf(tool, system), archive(tool, system).toString()]),
    ),
  );
  expect(Object.keys(seen)).toEqual(TAGS);
  for (const tag of TAGS) expect(seen[tag]).toEqual(checked);
});

const ARM = archiveOf("timber", "linux-arm64");
const REFUSED: [what: string, changes: Changes, says: string[]][] = [
  [
    "an archive of other bytes",
    { served: { [addressOf("timber", ARM)]: Buffer.from("other bytes") } },
    [
      "timber is refused",
      ARM,
      sha256(Buffer.from("other bytes")),
      sha256(archive("timber", "linux-arm64")),
    ],
  ],
  [
    "a proof that does not count",
    {
      timber: (tool) =>
        tool === "sluice" ? { code: 1, out: "refused: another signer", err: "" } : undefined,
    },
    ["sluice is refused", "refused: another signer"],
  ],
  [
    "a timber with no such option",
    { timber: () => ({ code: 2, out: "", err: "error: unexpected argument '--file' found" }) },
    ["sluice can't be checked: this timber is too old", "unexpected argument '--file' found"],
  ],
  [
    "a computer with no timber",
    { timber: () => ({ code: 127, out: "", err: "timber is not on the PATH" }) },
    ["sluice can't be checked: timber is not on the PATH"],
  ],
  [
    "a release with no proof",
    { served: { [addressOf("timber", "timber-proof.json")]: undefined } },
    ["timber is refused", "v4.5.6 carries no proof", "timber-proof.json"],
  ],
  [
    "a release with no such archive",
    { served: { [addressOf("timber", ARM)]: undefined } },
    ["timber is refused", `v4.5.6 holds no ${ARM}`],
  ],
  [
    "a fetch that fails",
    { served: { [addressOf("timber", ARM)]: new Error("the server answered 503") } },
    [`${addressOf("timber", ARM)} can't be fetched: the server answered 503`],
  ],
];
for (const [what, changes, says] of REFUSED)
  test(`${what} builds nothing and exits 1`, async () => {
    const { exit, said, builds, folders } = await command([], changes);
    expect(exit).toBe(1);
    for (const one of says) expect(said).toContain(one);
    expect(builds).toEqual([]);
    for (const folder of folders) expect(existsSync(folder)).toBe(false);
  });

describe("whom the policies trust", () => {
  for (const tool of ["sluice", "timber"] as const)
    test(`${tool} is built by its own workflow on main alone`, () => {
      const policy = Bun.TOML.parse(
        readFileSync(join(import.meta.dir, `../images/trust/${tool}.toml`), "utf8"),
      );
      expect(policy).toEqual({
        component: [
          {
            name: tool,
            outputs: ["x86_64-linux", "aarch64-linux", "aarch64-darwin"].map(
              (system) => `${tool}-${system}.tar.gz`,
            ),
            paths: ["**"],
            prefix: "v",
          },
        ],
        signers: {
          main: {
            workflow: `https://github.com/boomdrivedev/${tool}/.github/workflows/timber.yml@refs/heads/main`,
            kinds: ["provenance", "promotion"],
          },
        },
        acceptance: { require: [{ kind: "provenance", signers: ["main"] }] },
      });
    });
});

// ------------------------------------------------------------------------- the build

test("docker is asked for both images of both processors, each loaded and none pushed", async () => {
  const { exit, builds, folders } = await command([]);
  expect(exit).toBe(0);
  const digest = (tool: Tool, system: System) =>
    `${tool.toUpperCase()}_SHA256=${sha256(archive(tool, system))}`;
  const [folder = ""] = folders;
  const wanted = (["linux-x64", "linux-arm64"] as const).flatMap((system) =>
    (["run", "tools"] as const).map((target) => [
      "buildx",
      "build",
      "--file",
      join(import.meta.dir, "../images/Dockerfile"),
      "--platform",
      system === "linux-x64" ? "linux/amd64" : "linux/arm64",
      "--target",
      target,
      "--build-arg",
      digest("sluice", system),
      ...(target === "tools" ? ["--build-arg", digest("timber", system)] : []),
      "--provenance=false",
      "--sbom=false",
      "--progress=plain",
      "--tag",
      `pool-${target}:${target === "run" ? "1.2.3" : "4.5.6"}-${system}`,
      "--load",
      join(folder, "programs"),
    ]),
  );
  expect(builds).toEqual(wanted);
  expect([...folders].map((path) => existsSync(path))).toEqual([false]);
});

test("one system fetches and builds that one alone", async () => {
  const { exit, builds, addresses } = await command(["--system", "linux-arm64"]);
  expect(exit).toBe(0);
  expect(addresses.map((address) => basename(address))).toEqual([
    "sluice-aarch64-linux.tar.gz",
    "timber-proof.json",
    "timber-aarch64-linux.tar.gz",
    "timber-proof.json",
  ]);
  expect(builds.map((words) => only(words, "--platform"))).toEqual(["linux/arm64", "linux/arm64"]);
  expect(builds.map((words) => only(words, "--target"))).toEqual(["run", "tools"]);
});

test("a system named twice is built once", async () => {
  const { builds } = await command(["--system", "linux-x64", "--system", "linux-x64"]);
  expect(builds).toHaveLength(2);
});

test("a build that fails is named with docker's words, and none follows", async () => {
  const second = TAGS[1] ?? "";
  const { exit, said, builds, folders } = await command([], {
    docker: (tag) =>
      tag === second ? { code: 1, out: "", err: "ERROR: no space left on device" } : undefined,
  });
  expect(exit).toBe(1);
  expect(said).toContain(`${second} was not made`);
  expect(said).toContain("ERROR: no space left on device");
  expect(builds).toHaveLength(2);
  expect([...folders].map((path) => existsSync(path))).toEqual([false]);
});

const REGISTRY = "registry.example/acme";
const PUSH = ["--registry", REGISTRY, "--push"];

test("a registry with no push names the images for it and keeps them here", async () => {
  const { exit, builds } = await command(["--registry", REGISTRY]);
  expect(exit).toBe(0);
  expect(builds.map((words) => only(words, "--tag"))).toEqual(
    TAGS.map((tag) => `${REGISTRY}/${tag}`),
  );
  for (const words of builds) {
    expect(words).toContain("--load");
    expect(words).not.toContain("--push");
  }
});

test("a push ends with each image as the template takes it", async () => {
  const { exit, lines, builds } = await command(PUSH);
  expect(exit).toBe(0);
  for (const words of builds) {
    expect(words).toContain("--push");
    expect(words).not.toContain("--load");
  }
  const image = (name: string, tag: string) =>
    `${REGISTRY}/${name}@${digestOf(`${REGISTRY}/${tag}`)}`;
  expect(lines.slice(-4)).toEqual([
    `linux-x64    RunImage=${image("pool-run", "pool-run:1.2.3-linux-x64")}`,
    `linux-x64    ToolsImage=${image("pool-tools", "pool-tools:4.5.6-linux-x64")}`,
    `linux-arm64  RunImage=${image("pool-run", "pool-run:1.2.3-linux-arm64")}`,
    `linux-arm64  ToolsImage=${image("pool-tools", "pool-tools:4.5.6-linux-arm64")}`,
  ]);
  const { Parameters } = load("pool.yaml");
  for (const line of lines.slice(-4)) {
    const [, parameter = "", value = ""] = /^\S+ +(\w+)=(.+)$/.exec(line) ?? [];
    expect(value).toMatch(new RegExp(text(at(Parameters, parameter, "AllowedPattern"))));
  }
});

for (const [what, metadata] of [
  ["no metadata", null],
  ["metadata with no digest", "{}"],
  ["a digest that is none", '{"containerimage.digest":"sha256:0"}'],
] as const)
  test(`a push that gives ${what} names the image and prints no parameter`, async () => {
    const { exit, said, builds } = await command(PUSH, { metadata });
    expect(exit).toBe(1);
    expect(said).toContain(`${REGISTRY}/${TAGS[0]} was pushed, and docker gave no digest for it`);
    expect(said).not.toContain("RunImage=");
    expect(builds).toHaveLength(1);
  });
