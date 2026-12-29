#!/usr/bin/env bun
// Builds the real recipe by images.ts's own code, with the real docker and a
// made-up archive for each tool, and runs what came out. It needs a container
// daemon that runs both processors, and AWS's public bases, but no account and no
// release of sluice or timber. The task is aws-codebuild:images-try.
import { randomBytes } from "node:crypto";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  archiveOf,
  build,
  IMAGES,
  type Image,
  main,
  type Programs,
  type Ran,
  run,
  SYSTEMS,
  type System,
  type Tool,
  tagOf,
} from "../images.ts";
import { release, systems } from "./images.ts";

const mark = randomBytes(6).toString("hex");
// No registry has this name, so each image is this run's own.
const registry = `images-try-${mark}`;
const scratch = mkdtempSync(join(tmpdir(), "images-try-"));
const say = (line: string) => console.log(line);

const said = ({ code, out, err }: Ran) => `exit ${code}\n${out}${err}`;
const docker = (...words: string[]) => run("docker", words);

/** What the made-up program of a tool says, of this run alone. */
const words = (tool: Tool, system: System) => `the made-up ${tool} of ${system}, ${mark}`;

/** An archive as a release has it: the program alone, here a shell script. */
const archive = (tool: Tool, system: System): Uint8Array => {
  const folder = join(scratch, `${tool}-${system}`);
  mkdirSync(folder);
  const program = join(folder, tool);
  writeFileSync(program, `#!/bin/sh\necho "${words(tool, system)}"\n`);
  chmodSync(program, 0o755);
  const file = join(scratch, archiveOf(tool, system));
  const packed = Bun.spawnSync(["tar", "-czf", file, "-C", folder, tool], {
    // macOS's tar packs a file of its own beside the program without it.
    env: { ...process.env, COPYFILE_DISABLE: "1" },
  });
  if (packed.exitCode !== 0) throw new Error(`tar failed: ${packed.stderr}`);
  return readFileSync(file);
};

/** Runs a program of an image, on the image's processor and with no network. */
const inside = async (
  tag: string,
  system: System,
  program: string,
  ...given: string[]
): Promise<string> => {
  const ran = await docker(
    "run",
    "--rm",
    "--network=none",
    `--platform=${SYSTEMS[system].platform}`,
    `--entrypoint=${program}`,
    tag,
    ...given,
  );
  if (ran.code !== 0) throw new Error(`${program} does not run in ${tag}: ${said(ran)}`);
  return ran.out.trim();
};

/** Runs what one image has to hold, and looks for what it may not. */
const look = async (image: Image, system: System, tag: string) => {
  const tools: readonly Tool[] = image.target === "run" ? ["sluice"] : ["sluice", "timber"];
  for (const tool of tools) {
    const answer = await inside(tag, system, tool, "--version");
    if (answer !== words(tool, system)) throw new Error(`${tool} in ${tag} says: ${answer}`);
  }
  const git = await inside(tag, system, "git", "--version");
  if (!git.startsWith("git version ")) throw new Error(`git in ${tag} says: ${git}`);
  const find = "if command -v timber >/dev/null; then echo yes; else echo no; fi";
  const hasTimber = await inside(tag, system, "/bin/sh", "-c", find);
  if (hasTimber !== (image.target === "run" ? "no" : "yes"))
    throw new Error(`whether ${tag} holds timber: ${hasTimber}`);
  say(`${tag} runs git, ${tools.join(" and ")}${image.target === "run" ? ", and no timber" : ""}`);
};

/** The recipe itself refuses an archive whose SHA-256 is another. */
const refuse = async (programs: Programs, tag: string) => {
  const system = "linux-x64";
  const name = archiveOf("sluice", system);
  const folder = join(scratch, "refused");
  mkdirSync(folder);
  writeFileSync(join(folder, name), readFileSync(join(scratch, name)));
  const wrong: Programs = {
    ...programs,
    sluice: { ...programs.sluice, sha256: { [system]: "0".repeat(64) } },
  };
  const ran = await build(IMAGES[0], system, wrong, { folder, tag }, run);
  if (ran.code === 0) throw new Error("the recipe took an archive with a wrong SHA-256");
  const told = said(ran);
  if (!told.includes(`${name}: FAILED`))
    throw new Error(`the recipe failed at something else than its check: ${told}`);
  if (told.includes(words("sluice", system)))
    throw new Error(`the recipe unpacked an archive that it refused: ${told}`);
  say("the recipe refuses an archive with a wrong SHA-256");
};

const attempt = async (made: string[]) => {
  const daemon = await docker("version", "--format", "{{.Server.Version}}");
  if (daemon.code !== 0)
    throw new Error(`no container daemon answers, and this needs one: ${said(daemon)}`);

  const { files, programs: text } = release(archive);
  const programs: Programs = JSON.parse(text);
  const file = join(scratch, "programs.json");
  writeFileSync(file, text);
  const images = systems.flatMap((system) =>
    IMAGES.map((image) => ({ image, system, tag: tagOf(image, system, programs, registry) })),
  );
  made.push(...images.map(({ tag }) => tag));

  const exit = await main(["--registry", registry], {
    // timber's own check is timber's to test, and no proof of these exists.
    run: (program, given) =>
      program === "docker" ? run(program, given) : Promise.resolve({ code: 0, out: "", err: "" }),
    fetch: async (address) => files.get(address),
    say,
    programs: file,
  });
  if (exit !== 0) throw new Error(`images.ts exits ${exit}`);
  for (const { image, system, tag } of images) await look(image, system, tag);

  const refused = `${registry}/refused`;
  made.push(refused);
  await refuse(programs, refused);
};

/** Removes the images of these names, and tells whether each is gone. */
const remove = async (made: readonly string[]): Promise<boolean> => {
  let isGone = true;
  for (const tag of made) {
    const ran = await docker("image", "rm", tag);
    if (ran.code === 0 || /no such image/i.test(ran.err)) continue;
    say(`${tag} was not removed: ${said(ran)}`);
    isGone = false;
  }
  return isGone;
};

const made: string[] = [];
let isGood = true;
try {
  await attempt(made);
} catch (fault) {
  say((fault as Error).message);
  isGood = false;
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
if (!(await remove(made))) isGood = false;
process.exitCode = isGood ? 0 : 1;
