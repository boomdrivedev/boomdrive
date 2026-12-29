// crew's setup skill at the revision devenv.lock pins, for site:archive, which
// has no devenv shell to give it: bun scripts/crew-skill.ts <lock> <file>.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";

type Fetch = (address: string) => Promise<Response>;

export async function crewSkill(lock: string, file: string, get: Fetch): Promise<string> {
  const crew = JSON.parse(readFileSync(lock, "utf8")).nodes?.crew?.locked;
  if (!crew?.owner || !crew.repo || !crew.rev) {
    throw new Error(`${lock} pins no input crew by owner, repository and revision`);
  }
  const address = `https://raw.githubusercontent.com/${crew.owner}/${crew.repo}/${crew.rev}/plugin/skills/setting-up-crew/SKILL.md`;
  const answer = await get(address);
  if (!answer.ok) throw new Error(`${address} answered ${answer.status}`);
  const bytes = new Uint8Array(await answer.arrayBuffer());
  if (bytes.length === 0) throw new Error(`${address} answered no byte`);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, bytes);
  return address;
}

if (import.meta.main) {
  const [lock, file] = process.argv.slice(2);
  if (!lock || !file) {
    console.error("usage: crew-skill.ts <lock> <file>");
    process.exit(2);
  }
  try {
    console.log(`crew-skill: ${await crewSkill(lock, file, fetch)}`);
  } catch (error) {
    console.error(`crew-skill: ${error instanceof Error ? error.message : error}`);
    process.exit(1);
  }
}
