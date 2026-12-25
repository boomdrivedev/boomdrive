// Fails, naming each file that the site's archive should hold and does not, or
// holds empty: bun scripts/archive-holds.ts <archive>, in site/. What it asks
// for is read from src/pages and public, so a new page or diagram is asked for
// too.
import { readdirSync } from "node:fs";

const files = (dir: string): string[] =>
  readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => `${entry.parentPath}/${entry.name}`.slice(dir.length + 1))
    .sort();

const archive = process.argv[2];
if (!archive) {
  console.error("usage: archive-holds.ts <archive>");
  process.exit(2);
}
const entries = await new Bun.Archive(await Bun.file(archive).bytes()).files();
const held = new Set(
  [...entries].filter(([, file]) => file.size > 0).map(([path]) => path.replace(/^\.\//, "")),
);

// Pages that Astro makes only from entries that are ready, and may make none of.
const maybeNone = ["notes/[id].astro"];
const missing: string[] = [];
for (const page of files("src/pages")) {
  if (maybeNone.includes(page)) continue;
  if (page.endsWith(".ts")) {
    const path = page.slice(0, -".ts".length);
    if (!held.has(path)) missing.push(path);
  } else if (page.includes("[")) {
    const dir = page.slice(0, page.indexOf("["));
    const made = [...held].some(
      (path) => path.startsWith(dir) && path.endsWith("/index.html") && path !== `${dir}index.html`,
    );
    if (!made) missing.push(page.replace(/\.astro$/, ""));
  } else {
    const name = page.replace(/\.astro$/, "");
    const path =
      name === "404" || name === "index" || name.endsWith("/index")
        ? `${name}.html`
        : `${name}/index.html`;
    if (!held.has(path)) missing.push(path);
  }
}
for (const path of files("public")) if (!held.has(path)) missing.push(path);

if (missing.length > 0) {
  console.error(`archive-holds: ${archive} lacks, or holds empty: ${missing.join(", ")}`);
  process.exit(1);
}
console.log(`archive-holds: ${archive} holds every page, every file of public/ and crew's skill`);
