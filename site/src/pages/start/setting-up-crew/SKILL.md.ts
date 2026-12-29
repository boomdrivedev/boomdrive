// crew's setup skill, setting-up-crew, at the address the quick start's line
// names (Boom: the-quick-start-is-one-line-a-person-gives-their-agent). The
// file is crew's, plugin/skills/setting-up-crew/SKILL.md of crew's tree at
// the revision devenv.lock pins for the input `crew`, whose path the devenv
// shell, the workflow pages or site:archive gives as BOOMDRIVE_CREW_SKILL; the build writes
// its bytes as they stand to dist/start/setting-up-crew/SKILL.md. The
// repository holds no copy of the skill, and no task but the build reads it.
import type { APIRoute } from "astro";
import { readFileSync } from "node:fs";

export const prerender = true;

export const GET: APIRoute = () => {
  const path = process.env.BOOMDRIVE_CREW_SKILL;
  if (!path) {
    throw new Error(
      "the quick start publishes crew's setup skill from BOOMDRIVE_CREW_SKILL, which is unset: build in the devenv shell, the workflow pages or by site:archive, which give it from crew's tree at the revision devenv.lock pins",
    );
  }
  let bytes: Uint8Array<ArrayBuffer>;
  try {
    bytes = new Uint8Array(readFileSync(path));
  } catch (cause) {
    throw new Error(`BOOMDRIVE_CREW_SKILL names ${path}, which is no file the build can read`, {
      cause,
    });
  }
  return new Response(bytes, { headers: { "Content-Type": "text/markdown; charset=utf-8" } });
};
