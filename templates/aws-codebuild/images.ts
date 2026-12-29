#!/usr/bin/env bun
// Makes the pool's two images from images/Dockerfile, with a sluice and a timber
// whose bytes and whose maker were both checked. README.md says how a team runs
// it. The task aws-codebuild:images and the job in
// .github/workflows/pool-images.yml run it too.
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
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
  /** Runs a program with these words and no shell. */
  readonly run: (program: "docker" | "timber", words: readonly string[]) => Promise<Ran>;
  /** The bytes at an address, or nothing where the server has no such file. */
  readonly fetch: (address: string) => Promise<Uint8Array | undefined>;
  readonly say: (line: string) => void;
  /** The file of programs where the command line names none. */
  readonly programs: string;
}

export const TOOLS = ["sluice", "timber"] as const;
export type Tool = (typeof TOOLS)[number];
/** Each system, with docker's and the archives' names for its processor. */
export const SYSTEMS = {
  "linux-x64": { platform: "linux/amd64", processor: "x86_64" },
  "linux-arm64": { platform: "linux/arm64", processor: "aarch64" },
} as const;
export type System = keyof typeof SYSTEMS;
const EVERY_SYSTEM = Object.keys(SYSTEMS) as System[];

export interface Program {
  readonly version: string;
  readonly sha256: { readonly [system in System]?: string };
}
export type Programs = { readonly [tool in Tool]: Program };

/** The two images: the recipe's target, the tool that its version is of, and the template's parameter. */
export const IMAGES = [
  { target: "run", tool: "sluice", parameter: "RunImage" },
  { target: "tools", tool: "timber", parameter: "ToolsImage" },
] as const;
export type Image = (typeof IMAGES)[number];

export const USAGE = `usage: bun images.ts [options]

Makes the run image and the tools image of a pool, from sluice and timber at
the versions that a file names. It checks each program's SHA-256 and the proof
of its release before it builds anything. It needs docker, and a timber whose
command verify takes --proof and --file.

  --programs <file>     the versions and SHA-256s of sluice and timber, else
                        images/programs.json beside this script
  --system <system>     linux-x64 or linux-arm64, and both where none is given
  --registry <address>  what comes before /pool-run and /pool-tools in the
                        images' names, such as registry.example/acme
  --push                push each image and print it as the template's
                        parameter. It needs --registry, and docker signed in
  --help                print this

It exits 0 once every image is made, 1 where a program is refused, a fetch
fails or a build fails, and 2 for a wrong command line or file.`;

/** A command line or a file that is wrong: exit 2, with nothing begun. */
class Wrong extends Error {}
/** A command line that is wrong, whose answer ends with the usage. */
class WrongWords extends Wrong {}
/** A program or an image that did not come to be: exit 1. */
class Failed extends Error {}

// ------------------------------------------------------------- the command line

interface Options {
  readonly programs: string | undefined;
  readonly systems: readonly System[];
  readonly registry: string | undefined;
  readonly push: boolean;
}

// A host, a port of it, and a path: what the names of two images can follow.
const REGISTRY =
  /^[a-z0-9]+(?:[.-][a-z0-9]+)*(?::[0-9]{1,5})?(?:\/[a-z0-9]+(?:(?:\.|_{1,2}|-+)[a-z0-9]+)*)*$/;

const isSystem = (name: string): name is System => Object.hasOwn(SYSTEMS, name);

const read = (words: readonly string[]): Options | "help" => {
  const parse = () =>
    parseArgs({
      args: [...words],
      options: {
        programs: { type: "string" },
        system: { type: "string", multiple: true },
        registry: { type: "string" },
        push: { type: "boolean", default: false },
        help: { type: "boolean", default: false },
      },
    });
  let values: ReturnType<typeof parse>["values"];
  try {
    ({ values } = parse());
  } catch (cause) {
    throw new WrongWords((cause as Error).message);
  }
  if (values.help) return "help";
  const systems = values.system ?? EVERY_SYSTEM;
  for (const system of systems)
    if (!isSystem(system))
      throw new WrongWords(`--system is ${EVERY_SYSTEM.join(" or ")}, not "${system}"`);
  const { programs, registry, push } = values;
  if (registry !== undefined && !REGISTRY.test(registry))
    throw new WrongWords(
      `--registry is a host and a path, with no scheme, tag or digest, not "${registry}"`,
    );
  if (push && registry === undefined)
    throw new WrongWords("--push needs --registry, which says where the images go");
  return { programs, systems: EVERY_SYSTEM.filter((one) => systems.includes(one)), registry, push };
};

// ------------------------------------------------------------ the file of programs

/** The table at `where`, which holds no other key than `keys`. */
const table = (value: unknown, where: string, keys: readonly string[]) => {
  if (typeof value !== "object" || value === null || Array.isArray(value))
    throw new Wrong(`${where} is no table`);
  for (const key of Object.keys(value))
    if (!keys.includes(key))
      throw new Wrong(`${where} has the key "${key}", and only ${keys.join(" and ")} are known`);
  return value as { readonly [key: string]: unknown };
};

/** The programs that `text` names, for these systems at least. */
const programsOf = (text: string, systems: readonly System[]): Programs => {
  let whole: unknown;
  try {
    whole = JSON.parse(text);
  } catch {
    throw new Wrong("it is no JSON");
  }
  const tools = table(whole, "it", TOOLS);
  const programOf = (tool: Tool): Program => {
    if (tools[tool] === undefined) throw new Wrong(`it names no ${tool}`);
    const { version, sha256 } = table(tools[tool], tool, ["version", "sha256"]);
    if (typeof version !== "string" || !/^(?:0|[1-9]\d*)(?:\.(?:0|[1-9]\d*)){2}$/.test(version))
      throw new Wrong(`the version of ${tool} is three numbers, such as 1.2.3`);
    const digests = table(sha256, `the sha256 of ${tool}`, EVERY_SYSTEM);
    for (const [system, digest] of Object.entries(digests))
      if (typeof digest !== "string" || !/^[0-9a-f]{64}$/.test(digest))
        throw new Wrong(`the sha256 of ${tool} for ${system} is 64 hex digits in lower case`);
    for (const system of systems)
      if (digests[system] === undefined) throw new Wrong(`${tool} has no sha256 for ${system}`);
    return { version, sha256: digests as Program["sha256"] };
  };
  return { sluice: programOf("sluice"), timber: programOf("timber") };
};

const readPrograms = ({ programs, systems }: Options, world: World): Programs => {
  const file = programs ?? world.programs;
  if (programs === undefined && !existsSync(file))
    throw new Wrong(
      "Boomdrive names no programs for a pool's images yet. --programs takes a team's own file, as README.md shows it.",
    );
  let text: string;
  try {
    text = readFileSync(file, "utf8");
  } catch (cause) {
    throw new Wrong(`${file} can't be read: ${(cause as Error).message}`);
  }
  try {
    return programsOf(text, systems);
  } catch (fault) {
    throw fault instanceof Wrong ? new Wrong(`${file}: ${fault.message}`) : fault;
  }
};

// ------------------------------------------------------------ the check of a program

export const archiveOf = (tool: Tool, system: System) =>
  `${tool}-${SYSTEMS[system].processor}-linux.tar.gz`;
const PROOF = "timber-proof.json";

/** What a shell answers for a program that is not there. */
const NOT_THERE = 127;

/** What a program said, in the order that a person reads it. */
const words = ({ out, err }: Ran) =>
  [out.trim(), err.trim()].filter((said) => said !== "").join("\n");

const fetched = async (world: World, address: string) => {
  try {
    return await world.fetch(address);
  } catch (cause) {
    throw new Failed(`${address} can't be fetched: ${(cause as Error).message}`);
  }
};

/**
 * Fetches the archives of `tool` into `folder`, and holds them to their SHA-256
 * and to the proof of their release, which goes to `beside`. timber alone judges
 * the proof (a-rule-two-tools-apply-has-one-owner), under this repository's own
 * policy of who may build the tool.
 */
const check = async (
  tool: Tool,
  { version, sha256 }: Program,
  systems: readonly System[],
  { folder, beside }: { readonly folder: string; readonly beside: string },
  world: World,
) => {
  const repository = `https://github.com/boomdrivedev/${tool}`;
  const release = `${repository}/releases/download/v${version}`;
  const files: string[] = [];
  for (const system of systems) {
    const archive = archiveOf(tool, system);
    world.say(`fetching ${archive} of ${tool} ${version}`);
    const bytes = await fetched(world, `${release}/${archive}`);
    if (bytes === undefined)
      throw new Failed(`${tool} is refused: its release v${version} holds no ${archive}`);
    const digest = createHash("sha256").update(bytes).digest("hex");
    if (digest !== sha256[system])
      throw new Failed(
        `${tool} is refused: ${archive} has the SHA-256 ${digest}, and the file of programs names ${sha256[system]}`,
      );
    const file = join(folder, archive);
    writeFileSync(file, bytes);
    files.push(file);
  }
  const proof = await fetched(world, `${release}/${PROOF}`);
  if (proof === undefined)
    throw new Failed(
      `${tool} is refused: its release v${version} carries no proof, the file ${PROOF}`,
    );
  const path = join(beside, `${tool}-${PROOF}`);
  writeFileSync(path, proof);
  const judged = await world.run("timber", [
    "verify",
    "--proof",
    path,
    ...files.flatMap((file) => ["--file", file]),
    "--policy-file",
    join(import.meta.dir, "images/trust", `${tool}.toml`),
    "--policy",
    "channel:beta",
    "--repository",
    repository,
    "--component",
    tool,
  ]);
  if (judged.code === 0) return;
  if (judged.code === NOT_THERE) throw new Failed(`${tool} can't be checked: ${words(judged)}`);
  if (/unexpected argument '--(?:proof|file|policy-file|repository)'/.test(judged.err))
    throw new Failed(
      `${tool} can't be checked: this timber is too old. Its command verify has to take --proof and --file. It said:\n${words(judged)}`,
    );
  throw new Failed(
    `${tool} is refused: timber verify does not count the proof of its release v${version}. It said:\n${words(judged)}`,
  );
};

// ------------------------------------------------------------------- the build

/** What an image is called, before any digest. */
export const nameOf = ({ target }: Image, registry: string | undefined) =>
  `${registry === undefined ? "" : `${registry}/`}pool-${target}`;

export const tagOf = (
  image: Image,
  system: System,
  programs: Programs,
  registry: string | undefined,
) => `${nameOf(image, registry)}:${programs[image.tool].version}-${system}`;

/** Asks docker for one image of the recipe, from the archives in `folder`. */
export const build = (
  image: Image,
  system: System,
  programs: Programs,
  how: {
    readonly folder: string;
    readonly tag: string;
    /** Where the digest of a push goes. Without it the image is loaded. */
    readonly metadata?: string;
  },
  run: World["run"],
): Promise<Ran> => {
  const tools = image.target === "run" ? (["sluice"] as const) : TOOLS;
  return run("docker", [
    "buildx",
    "build",
    "--file",
    join(import.meta.dir, "images/Dockerfile"),
    "--platform",
    SYSTEMS[system].platform,
    "--target",
    image.target,
    ...tools.flatMap((tool) => [
      "--build-arg",
      `${tool.toUpperCase()}_SHA256=${programs[tool].sha256[system]}`,
    ]),
    // So the digest is the image's own, and not of a list with buildx's records.
    "--provenance=false",
    "--sbom=false",
    "--progress=plain",
    "--tag",
    how.tag,
    ...(how.metadata === undefined ? ["--load"] : ["--push", "--metadata-file", how.metadata]),
    how.folder,
  ]);
};

/** The digest that buildx wrote for a push, or nothing. */
const digestIn = (metadata: string): string | undefined => {
  try {
    const digest = JSON.parse(readFileSync(metadata, "utf8"))["containerimage.digest"];
    return /^sha256:[0-9a-f]{64}$/.test(digest) ? digest : undefined;
  } catch {
    return undefined;
  }
};

const make = async (options: Options, programs: Programs, world: World, scratch: string) => {
  const { systems, registry, push } = options;
  // The build's own folder holds the checked archives and nothing else.
  const folder = join(scratch, "programs");
  mkdirSync(folder);
  for (const tool of TOOLS)
    await check(tool, programs[tool], systems, { folder, beside: scratch }, world);

  const parameters: string[] = [];
  for (const system of systems)
    for (const image of IMAGES) {
      const tag = tagOf(image, system, programs, registry);
      world.say(`building ${tag}`);
      const metadata = push ? join(scratch, `${image.target}-${system}.json`) : undefined;
      const built = await build(image, system, programs, { folder, tag, metadata }, world.run);
      if (built.code !== 0) throw new Failed(`${tag} was not made. docker said:\n${words(built)}`);
      if (metadata === undefined) continue;
      const digest = digestIn(metadata);
      if (digest === undefined)
        throw new Failed(`${tag} was pushed, and docker gave no digest for it`);
      parameters.push(
        `${system.padEnd(11)}  ${image.parameter}=${nameOf(image, registry)}@${digest}`,
      );
    }
  for (const line of parameters) world.say(line);
};

export const main = async (given: readonly string[], world: World): Promise<number> => {
  let scratch: string | undefined;
  try {
    const options = read(given);
    if (options === "help") {
      world.say(USAGE);
      return 0;
    }
    const programs = readPrograms(options, world);
    scratch = mkdtempSync(join(tmpdir(), "pool-images-"));
    await make(options, programs, world, scratch);
    return 0;
  } catch (fault) {
    world.say((fault as Error).message);
    if (fault instanceof WrongWords) world.say(USAGE);
    return fault instanceof Wrong ? 2 : 1;
  } finally {
    if (scratch !== undefined) rmSync(scratch, { recursive: true, force: true });
  }
};

/** Runs a program of this machine. One that is not there answers NOT_THERE. */
export const run = async (program: string, given: readonly string[]): Promise<Ran> => {
  const path = Bun.which(program);
  if (path === null) return { code: NOT_THERE, out: "", err: `${program} is not on the PATH` };
  const child = Bun.spawn([path, ...given], { stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([
    new Response(child.stdout).text(),
    new Response(child.stderr).text(),
    child.exited,
  ]);
  return { code, out, err };
};

if (import.meta.main)
  process.exitCode = await main(process.argv.slice(2), {
    run,
    fetch: async (address) => {
      const answer = await fetch(address);
      if (answer.status === 404) return undefined;
      if (!answer.ok) throw new Error(`the server answered ${answer.status}`);
      return new Uint8Array(await answer.arrayBuffer());
    },
    say: (line) => console.log(line),
    programs: join(import.meta.dir, "images/programs.json"),
  });
