// Asks the site's Worker for answers, on dist, in Cloudflare's own runtime on
// loopback ports. site:test runs it.
import { readFileSync } from "node:fs";
import { unstable_startWorker } from "wrangler";
import script from "./worker/www.ts";

const cases = [
  ["https://boomdrive.dev", "/", 200, "index.html"],
  ["https://boomdrive.dev", "/start/", 200, "start/index.html"],
  [
    "https://boomdrive.dev",
    "/start/setting-up-crew/SKILL.md",
    200,
    "start/setting-up-crew/SKILL.md",
  ],
  ["https://boomdrive.dev", "/no-such-page", 404, "404.html"],
  ["https://www.boomdrive.dev", "/", 301, "https://boomdrive.dev/"],
  ["https://www.boomdrive.dev", "/start/?a=b", 301, "https://boomdrive.dev/start/?a=b"],
  ["https://www.boomdrive.dev", "/no-such-page", 301, "https://boomdrive.dev/no-such-page"],
  ["http://www.boomdrive.dev", "/start/", 301, "https://boomdrive.dev/start/"],
];

let failed = false;
const ask = async (origin) => {
  const { protocol, hostname } = new URL(origin);
  const worker = await unstable_startWorker({
    config: "wrangler.jsonc",
    assets: "dist",
    dev: {
      origin: { hostname, secure: protocol === "https:" },
      server: { hostname: "127.0.0.1", port: 0 },
      inspector: false,
      watch: false,
      persist: false,
      logLevel: "error",
    },
  });
  try {
    const { origin: at } = new URL(await worker.url);
    for (const [, path, status, want] of cases.filter(([from]) => from === origin)) {
      const answer = await fetch(`${at}${path}`, { redirect: "manual" });
      const body = Buffer.from(await answer.arrayBuffer());
      const location = answer.headers.get("location");
      const held =
        answer.status === status &&
        (status === 301 ? location === want : body.equals(readFileSync(`dist/${want}`)));
      if (held) {
        console.log(`check-worker: ${origin}${path} answers ${status}, ${want}`);
      } else {
        console.error(
          `check-worker: ${origin}${path} answers ${answer.status}, ${location ?? `${body.length} bytes`}, not ${status}, ${want}`,
        );
        failed = true;
      }
    }
  } finally {
    await worker.dispose();
  }
};
for (const origin of new Set(cases.map(([from]) => from))) await ask(origin);

// Asked of the script itself: wrangler's local proxy writes its own address over
// a redirect to the host it stands for.
const { status, headers } = await script.fetch(new Request("http://boomdrive.dev/start/?a=b"));
if (status === 301 && headers.get("location") === "https://boomdrive.dev/start/?a=b") {
  console.log("check-worker: http://boomdrive.dev/start/?a=b answers 301, https");
} else {
  console.error(`check-worker: http://boomdrive.dev answers ${status}, ${headers.get("location")}`);
  failed = true;
}
process.exit(failed ? 1 : 0);
