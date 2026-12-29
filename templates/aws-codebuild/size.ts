// The gate's check of each template's size: aws-codebuild:size. CloudFormation
// takes a template inside a call, as prove.ts and README.md send it, only up to
// LIMIT. A template over ROOM fails here before a team meets that limit.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** AWS's limit in bytes, "Template body size in a request" of CloudFormation's quotas. */
export const LIMIT = 51_200;
/** What a template may have here. */
export const ROOM = 50_000;

const WHAT_TO_DO =
  "Shorten its descriptions and comments, and move reasons to README.md. " +
  "Where that is not enough, README.md and prove.ts both have to send it through a bucket.";

const count = (bytes: number) => bytes.toLocaleString("en-US");

/** What is wrong with a template of `bytes` bytes, or nothing. */
export const fault = (file: string, bytes: number): string | undefined => {
  if (bytes === 0) return `${file} is empty, so there is no template to judge.`;
  if (bytes > LIMIT)
    return `${file} has ${count(bytes)} bytes, and CloudFormation takes ${count(LIMIT)} in a call. ${WHAT_TO_DO}`;
  if (bytes > ROOM)
    return `${file} has ${count(bytes)} bytes, over the ${count(ROOM)} that it may have here. CloudFormation takes ${count(LIMIT)} in a call. ${WHAT_TO_DO}`;
  return undefined;
};

/** Judges each template of `folder`, and says each one's size or its fault. */
export const judge = (folder: string): { readonly lines: string[]; readonly isGood: boolean } => {
  const lines: string[] = [];
  let isGood = true;
  const fail = (line: string) => {
    isGood = false;
    lines.push(line);
  };
  const files = readdirSync(folder)
    .filter((file) => file.endsWith(".yaml"))
    .sort();
  if (files.length === 0) fail(`${folder} holds no template, so there is nothing to judge.`);
  for (const file of files)
    try {
      const bytes = readFileSync(join(folder, file)).length;
      const wrong = fault(file, bytes);
      if (wrong === undefined) lines.push(`${file} has ${count(bytes)} bytes of ${count(ROOM)}`);
      else fail(wrong);
    } catch (cause) {
      fail(`${file} can't be read: ${(cause as Error).message}`);
    }
  return { lines, isGood };
};

if (import.meta.main) {
  const { lines, isGood } = judge(import.meta.dir);
  for (const line of lines) console.log(line);
  process.exit(isGood ? 0 : 1);
}
