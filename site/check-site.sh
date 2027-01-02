#!/bin/sh
# site:test, the site's tests: the built site's links, the workflow
# pages, its archive, its Worker, the content kind, the quick start, the
# masthead's links to the app's pricing and sign-up, and site-stop. It runs
# in site/, once site:build has built dist.
set -eu

status=0
fail() {
  echo "check-site: $*" >&2
  status=1
}

# Every link at the root, the old address and boomdrive-web's name gone
# (the-site-is-served-at-boomdrive-dev-and-links-through-url):
# no page's own link or asset is under /boomdrive/, a base left behind,
# or protocol-relative, which leaves the site's host at the root of
# boomdrive.dev; the one repository a page links is boomdrive's; and
# nothing the site writes names its old address,
# boomdrivedev.github.io/boomdrive, or boomdrive-web. The family's entries
# @agentplot/site-theme draws, its Boomdrive member's site and its hub,
# stand as the theme gives them, read here from the theme itself, so they
# move with its release at the opening.
theme=$(bun -e 'import { member, hub } from "@agentplot/site-theme/family"; console.log(member("boomdrive").site); console.log(hub);') ||
  fail "@agentplot/site-theme gave no Boomdrive site or hub"
pages=$(find dist -name '*.html' | sort)
[ -n "$pages" ] || fail "dist holds no page: site:build builds it"
for page in $pages; do
  links=$(grep -oE '(href|src)="[^"]*"' "$page" | sed -E 's/^(href|src)="(.*)"$/\2/' | sort -u)
  for link in $links; do
    case $link in
    /boomdrive | /boomdrive/*) fail "$page links $link, under /boomdrive/ and not at the root of boomdrive.dev" ;;
    //*) fail "$page links $link, protocol-relative and not at the root of boomdrive.dev" ;;
    esac
    case $link in
    https://github.com/boomdrivedev/boomdrive | https://github.com/boomdrivedev/boomdrive/*) ;;
    https://github.com/*/*) fail "$page links the repository $link, not https://github.com/boomdrivedev/boomdrive" ;;
    esac
  done
  named=$(grep -oE "[^\"' <>()]*(boomdrive-web|boomdrivedev\.github\.io/boomdrive)[^\"' <>()]*" "$page" | sort -u || true)
  for name in $named; do
    if ! printf '%s\n' "$theme" | grep -qxF "$name"; then
      fail "$page names $name"
    fi
  done
done
[ "$status" -ne 0 ] || echo "check-site: $(printf '%s\n' "$pages" | wc -l | tr -d ' ') pages, every link at the root of boomdrive.dev, none under /boomdrive/ or protocol-relative, and none of the old address's or boomdrive-web's but the theme's"

# No bare root path in a page or a component
# (the-site-is-served-at-boomdrive-dev-and-links-through-url): each .astro
# file under src/ links through url(), and none writes an href or a src as
# a quoted path that starts with /. It reads no Markdown file
# (no-task-reads-markdown).
sources=$(find src -name '*.astro' | sort)
[ -n "$sources" ] || fail "src holds no .astro file"
bare=$(printf '%s\n' "$sources" | xargs grep -nHE "(href|src)=[\"']/" || true)
if [ -n "$bare" ]; then
  printf '%s\n' "$bare" | while IFS= read -r line; do
    echo "check-site: ${line%%:*}, line $(printf '%s' "$line" | cut -d: -f2), writes a bare root path, not one through url()" >&2
  done
  status=1
else
  echo "check-site: $(printf '%s\n' "$sources" | wc -l | tr -d ' ') .astro files under src/, none writing a bare root path, each linking through url()"
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/check-site.XXXXXX")

# The workflow's trigger, The workflow's build, No Nix in the workflow,
# The skill at devenv.lock's revision: the workflow pages read line by
# line, as yamlfmt lays it out.
workflow=../.github/workflows/pages.yml
# The lines of the top-level block `$1`, less the empty ones and comments.
block() {
  awk -v key="$1:" '
    $0 == key { inside = 1; next }
    inside && /^[^ #]/ { exit }
    inside && !/^ *(#|$)/ { print }
  ' "$workflow"
}
on=$(block on)
want_on="  push:
    branches:
      - main
    paths:
      - site/**
      - .github/workflows/pages.yml
      - devenv.lock
  workflow_dispatch:"
if [ "$on" = "$want_on" ]; then
  echo "check-site: the workflow pages runs on a push to main that changes the site, the workflow or devenv.lock, and when dispatched"
else
  fail "the workflow pages runs on more or less than a push to main that changes the site, the workflow or devenv.lock, and a dispatch:
$on"
fi
concurrency=$(block concurrency)
want_concurrency="  group: pages
  cancel-in-progress: false"
if [ "$concurrency" = "$want_concurrency" ]; then
  echo "check-site: the workflow pages runs one at a time, none cancelled"
else
  fail "the workflow pages is not one run at a time, none cancelled:
$concurrency"
fi
# Each line `$1` matches, as a basic regular expression, once.
once() {
  [ "$(grep -c -e "$1" "$workflow")" -eq 1 ]
}
if once '^        run: bun install --frozen-lockfile$' &&
  once '^        run: bun run build$' &&
  [ "$(grep -c -e '^        working-directory: site$' "$workflow")" -eq 2 ] &&
  once "^          ASTRO_TELEMETRY_DISABLED: '1'\$" &&
  once '^          BOOMDRIVE_CREW_SKILL: [$]{{ steps\.crew\.outputs\.skill }}$' &&
  once '^      - uses: actions/upload-pages-artifact@[0-9a-f]\{40\} # v' &&
  once '^          path: site/dist$' &&
  once '^      name: github-pages$' &&
  once '^        uses: actions/deploy-pages@[0-9a-f]\{40\} # v'; then
  echo "check-site: the workflow pages installs bun.lock's packages and builds the site in site/ with site:build's command, Astro's telemetry off and crew's skill from its crew step, uploads site/dist and deploys it to github-pages"
else
  fail "the workflow pages does not install bun.lock's packages, build the site in site/ with site:build's command, Astro's telemetry off and crew's skill from its crew step, upload site/dist and deploy it to github-pages"
fi
if grep -n -E 'run: .*(site-check|site:(check|prose|test|workflow)|moon run :|sluice)' "$workflow"; then
  fail "the workflow pages runs a check"
else
  echo "check-site: the workflow pages runs no check"
fi
# The workflow's lines, each comment left out and each line kept where it
# stands, so a line's number is the file's.
code=$(sed -e 's/^ *#.*$//' -e 's/ # .*$//' "$workflow")
# No Nix (nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages):
# no line names cachix or runs nix or devenv as a command, which the file
# devenv.lock, followed by its dot, is not.
nix=$(printf '%s\n' "$code" | grep -n -E 'cachix|(^|[^[:alnum:]_./-])(nix|devenv)( |$)' || true)
if [ -z "$nix" ]; then
  echo "check-site: the workflow pages installs no Nix: no line but a comment names cachix or runs nix or devenv"
else
  fail "the workflow pages installs Nix or runs nix or devenv:
$nix"
fi
# Each line `$1` and `$2` both match, as extended regular expressions,
# once among the workflow's lines with comments left out.
code_once() {
  [ "$(printf '%s\n' "$code" | grep -E -e "$1" | grep -c -E -e "$2")" -eq 1 ]
}
if code_once '^      - id: crew$' '' &&
  code_once '\.nodes\.crew\.locked' 'devenv\.lock' &&
  code_once 'https://raw\.githubusercontent\.com/' '(^|[[:space:]])--fail([[:space:]]|$)' &&
  code_once 'plugin/skills/setting-up-crew/SKILL\.md' ''; then
  echo "check-site: the workflow pages's step crew reads the input crew's locked tree from devenv.lock and fetches its plugin/skills/setting-up-crew/SKILL.md from raw.githubusercontent.com with --fail"
else
  fail "the workflow pages has no step crew that reads the input crew's locked tree from devenv.lock and fetches its plugin/skills/setting-up-crew/SKILL.md from raw.githubusercontent.com with --fail"
fi
# The shell's bun and Node.js, A pin that moved in one file
# (tools-at-their-pinned-versions): pins prints one line for each of bun
# and Node.js whose version in the workflow `$1` differs from devenv.nix's,
# naming the tool, the workflow's version and devenv.nix's, and one for
# each whose setup action is not pinned by a commit.
pins() {
  printf '%s\n' \
    'bun bun-version bunVersion oven-sh/setup-bun' \
    'Node.js node-version nodeVersion actions/setup-node' |
    while read -r tool key pin action; do
      ours=$(sed -n -E "s/^ *$pin = \"([^\"]*)\";.*\$/\\1/p" ../devenv.nix)
      theirs=$(sed -n -E "s/^ *$key: *['\"]?([^'\" ]*)['\"]? *\$/\\1/p" "$1")
      if [ -z "$ours" ] || [ "$theirs" != "$ours" ]; then
        echo "$tool: the workflow's $key is ${theirs:-none}, and devenv.nix's $pin is ${ours:-none}"
      fi
      grep -q -E "^ *- uses: $action@[0-9a-f]{40}( |\$)" "$1" ||
        echo "$tool: the workflow's $action is not pinned by a commit of forty hexadecimal digits"
    done
}
bun_pin=$(sed -n -E 's/^ *bunVersion = "([^"]*)";.*$/\1/p' ../devenv.nix)
node_pin=$(sed -n -E 's/^ *nodeVersion = "([^"]*)";.*$/\1/p' ../devenv.nix)
moved=$(pins "$workflow")
if [ -z "$moved" ]; then
  echo "check-site: the workflow pages takes bun at devenv.nix's bunVersion, $bun_pin, and Node.js at its nodeVersion, $node_pin, each by its setup action pinned by a commit"
else
  fail "the workflow pages's pins and devenv.nix's differ:
$moved"
fi
sed -E 's/^( *bun-version:).*$/\1 0.0.0/' "$workflow" >"$scratch/pages.yml"
moved=$(pins "$scratch/pages.yml")
want_moved="bun: the workflow's bun-version is 0.0.0, and devenv.nix's bunVersion is $bun_pin"
if [ "$moved" = "$want_moved" ]; then
  echo "check-site: a workflow pages whose bun-version is 0.0.0 fails, naming bun, 0.0.0 and devenv.nix's bunVersion, $bun_pin"
else
  fail "a workflow pages whose bun-version is 0.0.0 does not fail naming bun, 0.0.0 and devenv.nix's bunVersion, $bun_pin, alone:
${moved:-nothing}"
fi

# One bun (tools-at-their-pinned-versions): the pool builds the archive with
# .prototools' and the shell checks the site with devenv.nix's.
bun_moved() {
  theirs=$(sed -n -E 's/^bun = "([^"]*)"$/\1/p' "$1")
  if [ -z "$bun_pin" ] || [ "$theirs" != "$bun_pin" ]; then
    echo "bun: .prototools pins ${theirs:-none}, and devenv.nix's bunVersion is ${bun_pin:-none}"
  fi
}
moved=$(bun_moved ../.prototools)
if [ -z "$moved" ]; then
  echo "check-site: .prototools pins bun at devenv.nix's bunVersion, $bun_pin"
else
  fail "$moved"
fi
sed -E 's/^bun = .*$/bun = "0.0.0"/' ../.prototools >"$scratch/prototools"
if [ "$(bun_moved "$scratch/prototools")" = "bun: .prototools pins 0.0.0, and devenv.nix's bunVersion is $bun_pin" ]; then
  echo "check-site: a .prototools whose bun is 0.0.0 fails, naming bun, 0.0.0 and $bun_pin"
else
  fail "a .prototools whose bun is 0.0.0 does not fail naming bun, 0.0.0 and $bun_pin"
fi

# The archive holds the whole site: the built site packed as site:archive packs
# it, then copies that lack a file or hold it empty.
tar -czf "$scratch/site.tar.gz" -C dist .
bun scripts/archive-holds.ts "$scratch/site.tar.gz" || status=1
# lacks <what the reading names> <command run in a copy of dist>
lacks() {
  rm -rf "$scratch/dist"
  cp -R dist "$scratch/dist"
  (cd "$scratch/dist" && sh -c "$2")
  tar -czf "$scratch/lacks.tar.gz" -C "$scratch/dist" .
  if said=$(bun scripts/archive-holds.ts "$scratch/lacks.tar.gz" 2>&1); then
    fail "an archive after \`$2\` passes, where the reading names $1"
  elif [ "$said" = "archive-holds: $scratch/lacks.tar.gz lacks, or holds empty: $1" ]; then
    echo "check-site: an archive after \`$2\` fails, naming $1 alone"
  else
    fail "an archive after \`$2\` does not fail naming $1 alone: $said"
  fi
}
lacks about/index.html 'rm about/index.html'
lacks diagrams/one-shell.svg 'rm diagrams/one-shell.svg'
lacks 404.html ': >404.html'
lacks start/setting-up-crew/SKILL.md ': >start/setting-up-crew/SKILL.md'
lacks 'fleet/[id]' 'rm -r fleet/*/'

# The archive's task, the skill's fetch, with a fetch of the test's own, and the
# Worker's configuration.
archive=$(
  cat <<'CHECK'
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { parse } from "yaml";
import { crewSkill } from "./scripts/crew-skill.ts";

const scratch = process.env.SCRATCH as string;
let failed = false;
const holds = (words: string, held: boolean, got?: unknown) => {
  if (held) return console.log(`check-site: ${words}`);
  console.error(`check-site: not so: ${words}${got === undefined ? "" : `: ${JSON.stringify(got)}`}`);
  failed = true;
};

const task = parse(readFileSync("moon.yml", "utf8")).tasks.archive ?? {};
holds("site:archive writes /dist/boomdrive-site.tar.gz alone", isDeepStrictEqual(task.outputs, ["/dist/boomdrive-site.tar.gz"]), task.outputs);
const inputs: string[] = task.inputs ?? [];
const read = inputs.filter((input) => !input.startsWith("!"));
holds("site:archive reads the component site's paths", isDeepStrictEqual(read, ["/site/**/*", "/.prototools", "/devenv.lock"]), read);
const left = inputs.filter((input) => input.startsWith("!"));
holds("site:archive leaves out what git ignores in site/", isDeepStrictEqual(left, ["!/site/node_modules/**/*", "!/site/dist/**/*", "!/site/.astro/**/*", "!/site/.wrangler/**/*"]), left);
holds("site:archive is in no layer", task.tags === undefined, task.tags);

const lock = `${scratch}/devenv.lock`;
const file = `${scratch}/skill/SKILL.md`;
const address = "https://raw.githubusercontent.com/o/r/abc/plugin/skills/setting-up-crew/SKILL.md";
const asked: string[] = [];
const answers = (answer: Response) => async (to: string) => {
  asked.push(to);
  return answer;
};
const refusal = (get: (to: string) => Promise<Response>) =>
  crewSkill(lock, file, get).then(() => "", (error: Error) => error.message);

writeFileSync(lock, JSON.stringify({ nodes: { root: {} } }));
const unpinned = await refusal(answers(new Response("skill")));
holds("a lock with no crew fails, naming crew, and asks for nothing", /\bcrew\b/.test(unpinned) && asked.length === 0, unpinned);

writeFileSync(lock, JSON.stringify({ nodes: { crew: { locked: { owner: "o", repo: "r", rev: "abc" } } } }));
for (const [what, answer] of [["a 404", new Response("no", { status: 404 })], ["an empty answer", new Response("")]] as const) {
  const said = await refusal(answers(answer));
  holds(`${what} fails, naming the skill's address, and leaves no file`, said.includes(address) && !existsSync(file), said);
}
asked.length = 0;
const bytes = new Uint8Array([35, 32, 0xe2, 0x80, 0x94, 13, 10]);
await crewSkill(lock, file, answers(new Response(bytes)));
holds("the skill is asked for at the lock's revision", isDeepStrictEqual(asked, [address]), asked);
holds("the skill's bytes are written as they stand", Buffer.from(bytes).equals(readFileSync(file)));

const { default: worker } = await import(`${process.cwd()}/wrangler.jsonc`);
holds("the Worker is boomdrive-site", worker.name === "boomdrive-site", worker.name);
holds("the Worker holds no address", worker.routes === undefined && worker.route === undefined, worker.routes ?? worker.route);
holds("the Worker's configuration names no account", !("account_id" in worker));
const pinned = JSON.parse(readFileSync("package.json", "utf8")).devDependencies?.wrangler ?? "none";
holds("package.json pins wrangler at an exact version", /^\d+\.\d+\.\d+$/.test(pinned), pinned);

process.exit(failed ? 1 : 0);
CHECK
)
SCRATCH=$scratch bun -e "$archive" || status=1

# What the Worker answers at each name, on Node.js, which wrangler asks for.
XDG_CONFIG_HOME="$scratch/config" WRANGLER_SEND_METRICS=false node check-worker.mjs || status=1
rm -rf "$scratch"

# The kind's prompts (a-change-to-what-the-site-shows-is-content-work):
# each stage's prompt of [kinds.content] in .config/flume.toml, resolved
# against that file's own folder as flume resolves it, is a file under
# site/docs/prompts/.
flume=../.config/flume.toml
prompts=$(awk '
  /^\[/ { inside = ($0 == "[kinds.content]" || $0 == "[[kinds.content.stages]]") }
  inside && /^prompt *= *"/ { sub(/^prompt *= *"/, ""); sub(/".*$/, ""); print }
' "$flume")
# The kind may be off, its lines comments: then nothing of it is checked.
kinds=$(grep -cx '\[kinds\.content\]' "$flume" || true)
if [ "$kinds" -eq 0 ]; then
  echo "check-site: the content kind is off in $flume"
elif [ -z "$prompts" ]; then
  fail "$flume gives [kinds.content] no prompt"
fi
here=$(cd docs/prompts && pwd -P)
for prompt in $prompts; do
  folder=$(cd "../.config/$(dirname "$prompt")" 2>/dev/null && pwd -P) || folder=""
  if [ "$folder" = "$here" ] && [ -f "$folder/$(basename "$prompt")" ]; then
    echo "check-site: the content kind's prompt $prompt is site/docs/prompts/$(basename "$prompt")"
  else
    fail "the content kind's prompt $prompt names no file under site/docs/prompts/"
  fi
done

# The kind's declaration (a-change-to-what-the-site-shows-is-content-work):
# the declaration read as TOML with bun's own parser, so its inline tables
# read as flume reads them, holds the kind to its stages, and its
# preview's one agent names no pane or session of a host's terminal.
kind=$(
  cat <<'CHECK'
import { readFileSync } from "node:fs";

let failed = false;
const fail = (words: string) => {
  console.error(`check-site: ${words}`);
  failed = true;
};
const said = (words: string) => console.log(`check-site: ${words}`);
const shown = (value: unknown) => JSON.stringify(value) ?? "nothing";

type Table = Record<string, unknown>;
const declaration = Bun.TOML.parse(readFileSync("../.config/flume.toml", "utf8")) as Table;
const profiles = (declaration.profiles ?? {}) as Table;
const kind = (((declaration.kinds ?? {}) as Table).content ?? {}) as Table;
const stages = (Array.isArray(kind.stages) ? kind.stages : []) as Table[];
const stage = (name: string) => stages.find((one) => one.name === name) ?? {};
const none = (value: unknown) => value === undefined || (Array.isArray(value) && value.length === 0);

// The declaration reads as the kind, and asks for nothing flume refuses.
if (profiles.merge_queue !== "sluice") fail(`the declaration's merge queue is ${shown(profiles.merge_queue)}, not "sluice"`);
if (kind.lands !== true) fail(`the content kind's lands is ${shown(kind.lands)}, not true`);
if (kind.branch !== "content") fail(`the content kind's branch is ${shown(kind.branch)}, not "content"`);
const names = stages.map((one) => one.name);
if (shown(names) !== shown(["change", "preview"])) fail(`the content kind's stages are ${shown(names)}, not ["change","preview"]`);
for (const one of stages) {
  const agents = one.agents;
  if (!Array.isArray(agents) || agents.length !== 1) fail(`the content kind's stage ${shown(one.name)} gives the agents ${shown(agents)}, not one`);
}
const change = stage("change");
if (shown(change.deliverables) !== shown(["commits"])) fail(`the content kind's change delivers ${shown(change.deliverables)}, not ["commits"]`);
if (change.conversation !== undefined && change.conversation !== false) fail(`the content kind's change is a conversation, ${shown(change.conversation)}`);
const preview = stage("preview");
if (preview.conversation !== true) fail(`the content kind's preview gives conversation ${shown(preview.conversation)}, not true`);
if (preview.wait !== true) fail(`the content kind's preview gives wait ${shown(preview.wait)}, not true`);
if (preview.on_fail !== "change") fail(`the content kind's preview sends back to ${shown(preview.on_fail)}, not "change"`);
if (!none(preview.deliverables)) fail(`the content kind's preview delivers ${shown(preview.deliverables)}, not nothing`);
if (!failed) {
  said("the content kind lands through sluice, change then preview, one agent to each stage, the preview a conversation that waits and sends back to change");
}

// The preview names no place in the terminal.
const agent = Array.isArray(preview.agents) ? (preview.agents[0] as Table | undefined) : undefined;
const places = ["beside", "session"].filter((key) => agent !== undefined && agent !== null && key in agent);
if (agent === undefined || agent === null || typeof agent !== "object") {
  fail(`the content kind's preview gives no agent to read, ${shown(preview.agents)}`);
} else if (places.length > 0) {
  fail(`the content kind's preview's agent names ${places.map((key) => `${key} = ${shown(agent[key])}`).join(" and ")}, a place a host's terminal may lack`);
} else {
  said("the content kind's preview names no pane or session, opening where its place's stream puts it");
}

process.exit(failed ? 1 : 0);
CHECK
)
[ "$kinds" -eq 0 ] || bun -e "$kind" || status=1

# The quick start (the-quick-start-is-one-line-a-person-gives-their-agent):
# the built page /start/ and every page's masthead, the built stylesheet,
# the file the build publishes for crew's setup skill, and the listing of
# src and public; and every page's masthead's links to the app's pricing
# and sign-up, with the call's rules in the built stylesheet
# (each-products-site-holds-no-price-and-the-cloud-serves-its-pricing);
# and the listing of dist and every page, for no pricing or sign-up of the
# site's own and no link to Stripe (the-site-shows-a-product-only-as-a-waitlist,
# no-public-repository-holds-a-price).
# It reads no word of the skill, only its size, and no page's Markdown
# (no-task-reads-markdown).
quick_start=$(
  cat <<'CHECK'
import { parse } from "yaml";
import { readFileSync, readdirSync, statSync, existsSync } from "node:fs";
import { join } from "node:path";

let failed = false;
const fail = (words: string) => {
  console.error(`check-site: ${words}`);
  failed = true;
};
const said = (words: string) => console.log(`check-site: ${words}`);
// One scenario: said where it holds, else each of its failures.
const scenario = (holds: string, check: () => void) => {
  const before = failed;
  failed = false;
  check();
  if (!failed) said(holds);
  failed ||= before;
};
// As Astro escapes a text it sets.
const escape = (text: string) =>
  text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#39;");
const files = (dir: string, under = ""): string[] =>
  readdirSync(join(dir, under), { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? files(dir, join(under, entry.name)) : [join(under, entry.name)],
  );

const address = "https://boomdrive.dev/start/setting-up-crew/SKILL.md";
const skill = "dist/start/setting-up-crew/SKILL.md";
const page = readFileSync("dist/start/index.html", "utf8");

// The page's sections after the line's block, each from its opening tag to
// its close, read by their structure alone, never their words.
const opening = '<section class="start-section">';
const sections = [...page.matchAll(/<section class="start-section">([\s\S]*?)<\/section>/g)].map((m) => ({
  at: m.index,
  inner: m[1],
}));
const lists = (section: { inner: string }) => /^\s*<h2[\s>]/.test(section.inner) && /<ol[\s>]/.test(section.inner);

// The page in its order: the lede, the line's block, then exactly two
// sections, each opening on a heading and holding a numbered list, and no
// script.
scenario("the quick start is its lede, the line's block, then two sections, each a heading and a numbered list, and no script", () => {
  if (/<script[\s>]/.test(page)) fail("the quick start holds a script element");
  const lede = page.indexOf('<div class="start-lede">');
  const line = page.indexOf('<figure class="start-line">');
  if (lede < 0 || line < 0 || !(lede < line)) fail("the quick start is not its lede, then the line's block");
  if (page.split(opening).length - 1 !== 2 || sections.length !== 2) {
    return fail(`the quick start has ${page.split(opening).length - 1} sections after the line's block, not two`);
  }
  if (!(line < sections[0].at)) fail("the quick start's sections do not follow the line's block");
  sections.forEach((section, i) => {
    if (!lists(section)) fail(`the quick start's section ${i + 1} is not a heading and a numbered list`);
  });
});

// The agent's steps as one numbered list: the first section after the
// line's block opens on a heading, holds a numbered list and sets no word
// as code.
scenario("the quick start's first section, the agent's steps, is a heading and a numbered list, with no code", () => {
  const steps = sections[0];
  if (!steps) return fail("the quick start has no section after the line's block");
  if (!lists(steps)) fail("the quick start's first section is not a heading and a numbered list");
  if (/<code[\s>]/.test(steps.inner)) fail("the quick start's first section sets a word as code");
});

// The first planning cycle as one numbered list: the second section after
// the line's block is the page's last, opens on a heading, holds a numbered
// list and sets no word as code.
scenario("the quick start's second section, the first planning cycle, is its last, a heading and a numbered list, with no code", () => {
  const cycle = sections[1];
  if (!cycle) return fail("the quick start has no second section after the line's block");
  if (!lists(cycle)) fail("the quick start's second section is not a heading and a numbered list");
  if (/<code[\s>]/.test(cycle.inner)) fail("the quick start's second section sets a word as code");
  // The page's own content ends at </main>; the theme's footer after it is
  // the layout's, on every page.
  const end = page.indexOf("</main>", cycle.at);
  if (end < 0) return fail("the quick start's second section is not inside its main element");
  if (/<section[\s>]/.test(page.slice(cycle.at + 1, end))) fail("the quick start's second section is not its last");
});

// Reached from the masthead.
const pages = files("dist").filter((path) => path.endsWith(".html"));
scenario(`every page's masthead links /start/ at the root of boomdrive.dev as Start, ${pages.length} pages`, () => {
  const unlinked = pages.filter(
    (path) => !/<a href="\/start\/"[^>]*>\s*Start\s*<\/a>/.test(readFileSync(join("dist", path), "utf8")),
  );
  if (unlinked.length > 0) fail(`${unlinked.join(", ")} link no Start at /start/, the root of boomdrive.dev`);
});

// The line and its address: one line, naming the skill and its address on
// the site, where the built site holds it.
const figure = page.match(/<figure class="start-line"([^>]*)>\s*<pre([^>]*)>([\s\S]*?)<\/pre>\s*<\/figure>/);
scenario(`the quick start's line names setting-up-crew at ${address}, which the built site holds`, () => {
  if (!figure) return fail("the quick start's line is no block of its own, a figure holding one pre");
  const line = figure[3];
  if (/\n/.test(line.trim())) fail("the quick start's line is more than one line");
  if (!line.includes("setting-up-crew")) fail("the quick start's line does not name setting-up-crew");
  if (!line.includes(escape(address))) fail(`the quick start's line does not name ${address}`);
  if (!existsSync(skill)) fail(`the built site holds no ${skill}`);
});

// Published from the shell's pin: the file stands and is not empty, its
// words never read.
scenario(`${skill} is not empty, read by its size alone`, () => {
  if (!existsSync(skill)) return fail(`the built site holds no ${skill}`);
  if (statSync(skill).size === 0) fail(`${skill} is empty: BOOMDRIVE_CREW_SKILL names an empty file`);
});

// No copy in the site's sources.
scenario("src and public hold no file named SKILL.md", () => {
  const copies = ["src", "public"].flatMap((dir) =>
    (existsSync(dir) ? files(dir) : []).filter((path) => path.split("/").pop() === "SKILL.md").map((path) => join(dir, path)),
  );
  if (copies.length > 0) fail(`the site's sources hold a copy of the skill: ${copies.join(", ")}`);
});

// None of our drives or machines, over the built page alone.
const contexts = parse(readFileSync("src/content/contexts/contexts.yaml", "utf8")) as {
  drives?: { name: string; machine: string }[];
}[];
const ours = [...new Set(contexts.flatMap((c) => (c.drives ?? []).flatMap((d) => [d.name, d.machine])))];
scenario(`the built quick start names none of our ${ours.length} drives and machines`, () => {
  for (const name of ours) if (new RegExp(`\\b${name}\\b`).test(page)) fail(`the built quick start names ${name}`);
});

// No colour of its own: no style on the block, and its rule's colour,
// background and border are the page's tokens alone.
const css = files("dist/_astro")
  .filter((path) => path.endsWith(".css"))
  .map((path) => readFileSync(join("dist/_astro", path), "utf8"))
  .join("\n");
const rule = css.match(/\.start-line pre\{([^}]*)\}/)?.[1] ?? "";
scenario("the line's block carries no style and takes its colours from the page's tokens alone", () => {
  if (figure && (/\sstyle=/.test(figure[1]) || /\sstyle=/.test(figure[2]))) fail("the line's block carries a style of its own");
  if (!rule) return fail("the built stylesheet gives the line's block no rule");
  for (const [, property, value] of rule.matchAll(/(?:^|;)((?:color|background|border)(?:-[a-z]+)*):([^;]*)/g)) {
    if (/var\((?!--ap-)/.test(value)) fail(`the line's block's ${property} is no token of the page's: ${value}`);
    const rest = value.replace(/var\(--ap-[a-z0-9-]+\)/g, " ").split(/[\s/]+/).filter(Boolean);
    const own = rest.filter((word) => !/^(?:-?[\d.]+(?:px|rem|em|%)?|solid|dashed|dotted|none)$/.test(word));
    if (own.length > 0) fail(`the line's block's ${property} carries a colour of its own: ${value}`);
  }
});

// A long line at phone width: the block wraps its line and breaks a word
// where it must.
scenario("the line's block wraps its line and breaks a word where it must", () => {
  if (!/(?:^|;)white-space:pre-wrap(?:;|$)/.test(rule)) fail(`the line's block does not wrap its line: ${rule}`);
  if (!/(?:^|;)overflow-wrap:anywhere(?:;|$)/.test(rule)) fail(`the line's block does not break a word where it must: ${rule}`);
});

// The masthead's links to the app: Pricing ends the sections, and Sign up
// is the row's one call and the menu's last entry, each at the app's
// address (each-products-site-holds-no-price-and-the-cloud-serves-its-pricing).
const pricing = "https://app.boomdrive.dev/pricing";
const signUp = "https://app.boomdrive.dev/auth/sign-in?product=boomdrive";
// Each link of a page: its attributes, its address as written, and its text
// with its tags and spaces folded.
const anchors = (html: string) =>
  [...html.matchAll(/<a\b([^>]*)>([\s\S]*?)<\/a>/g)].map((m) => ({
    attrs: m[1],
    href: m[1].match(/\bhref="([^"]*)"/)?.[1] ?? "",
    text: m[2].replace(/<[^>]*>/g, "").replace(/\s+/g, " ").trim(),
  }));
const holds = (html: string, href: string, text: string) => anchors(html).some((a) => a.href === escape(href) && a.text === text);
// The masthead's parts of a page: its sections, the row between the
// sections and the repository's mark, and the menu's list.
const masthead = (html: string) => {
  const header = html.match(/<header class="topbar">([\s\S]*?)<\/header>/)?.[1] ?? "";
  return {
    sections: header.match(/<nav class="sections"[^>]*>([\s\S]*?)<\/nav>/)?.[1],
    call: header.match(/<nav class="sections"[^>]*>[\s\S]*?<\/nav>([\s\S]*?)<a class="repo"/)?.[1],
    menu: header.match(/<details class="menu"[^>]*>[\s\S]*?<nav[^>]*>([\s\S]*?)<\/nav>[\s\S]*?<\/details>/)?.[1],
  };
};

// Every page's masthead.
scenario(`every page's masthead's sections link Pricing at ${pricing}, never as the page a reader is on, and its row links Sign up at ${signUp} after them, ${pages.length} pages`, () => {
  for (const path of pages) {
    const { sections, call } = masthead(readFileSync(join("dist", path), "utf8"));
    if (sections === undefined) {
      fail(`${path} has no masthead's sections`);
      continue;
    }
    const priced = anchors(sections).filter((a) => a.href === escape(pricing) && a.text === "Pricing");
    if (priced.length === 0) fail(`${path}'s masthead's sections link no Pricing at ${pricing}`);
    if (priced.some((a) => /\baria-current=/.test(a.attrs))) fail(`${path}'s masthead marks Pricing as the page a reader is on`);
    if (call === undefined || !holds(call, signUp, "Sign up")) fail(`${path}'s masthead's row links no Sign up at ${signUp} after its sections`);
  }
});

// At a phone's width, with scripts off: the menu is a details element,
// which opens with no script.
scenario(`every page's menu, a details element, holds Pricing at ${pricing} and Sign up at ${signUp}, ${pages.length} pages`, () => {
  for (const path of pages) {
    const { menu } = masthead(readFileSync(join("dist", path), "utf8"));
    if (menu === undefined) {
      fail(`${path}'s masthead has no menu, a details element holding a nav`);
      continue;
    }
    if (!holds(menu, pricing, "Pricing")) fail(`${path}'s menu holds no Pricing at ${pricing}`);
    if (!holds(menu, signUp, "Sign up")) fail(`${path}'s menu holds no Sign up at ${signUp}`);
  }
});

// The built stylesheet's rules, each with the at-rules it sits in, its
// selector and its declarations.
type Rule = { at: string[]; selector: string; body: string };
const rules = (text: string): Rule[] => {
  const out: Rule[] = [];
  const at: string[] = [];
  let head = "";
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === "{") {
      if (head.trim().startsWith("@")) at.push(head.trim());
      else {
        const end = text.indexOf("}", i);
        out.push({ at: [...at], selector: head.trim(), body: text.slice(i + 1, end) });
        i = end;
      }
      head = "";
    } else if (c === "}") {
      at.pop();
      head = "";
    } else if (c === ";") head = "";
    else head += c;
  }
  return out;
};
const declarations = (body: string) =>
  body.split(";").flatMap((one) => {
    const colon = one.indexOf(":");
    return colon < 0 ? [] : [{ property: one.slice(0, colon).trim(), value: one.slice(colon + 1).trim() }];
  });
const sheet = rules(css);
const calls = sheet.filter((r) => r.selector.split(",").some((one) => /\.sign-up(?![\w-])/.test(one)));

// The call in light and dark: the call's rules that set a colour take
// --accent-text, the row's own among them, and the stylesheet sets
// --accent-text for :root, the dark theme and the default, for the light
// theme set on <html>, and for the reader's light setting.
scenario("the call's rule takes its colour from --accent-text, which the stylesheet sets for :root, :root[data-theme=\"light\"] and the reader's light setting", () => {
  const row = calls.find((r) => r.at.length === 0 && r.selector === ".row>.sign-up");
  if (!row) return fail("the built stylesheet gives the row's call, .row>.sign-up, no rule");
  if (!declarations(row.body).some((d) => d.property === "color" && d.value === "var(--accent-text)")) {
    fail(`the row's call takes no colour from --accent-text: ${row.body}`);
  }
  for (const r of calls) {
    for (const d of declarations(r.body)) {
      if (d.property === "color" && d.value !== "var(--accent-text)") fail(`the call's rule ${r.selector} takes its colour from ${d.value}, not --accent-text`);
    }
  }
  const sets = (selector: RegExp, at: (at: string[]) => boolean) =>
    sheet.some((r) => selector.test(r.selector) && at(r.at) && declarations(r.body).some((d) => d.property === "--accent-text"));
  if (!sets(/^:root$/, (at) => at.length === 0)) fail("the built stylesheet sets no --accent-text for :root");
  if (!sets(/^:root\[data-theme=("?)light\1\]$/, (at) => at.length === 0)) fail(`the built stylesheet sets no --accent-text for :root[data-theme="light"]`);
  if (!sets(/^:root:not\(\[data-theme\]\)$/, (at) => at.length === 1 && /^@media ?\(prefers-color-scheme: ?light\)$/.test(at[0]))) {
    fail("the built stylesheet sets no --accent-text for the reader's light setting");
  }
});

// The call holds still, for every reader, reduced motion or not.
scenario(`no rule of the call, ${calls.length} in the built stylesheet, sets a transition or an animation`, () => {
  if (calls.length === 0) return fail("the built stylesheet gives the call no rule");
  for (const r of calls) {
    for (const d of declarations(r.body)) {
      if (/^(transition|animation)(-|$)/.test(d.property)) fail(`the call's rule ${r.selector} sets ${d.property}:${d.value}`);
    }
  }
});

// The site holds no price of Boomdrive's: the plans, their prices and their
// limits are the app's alone, and the site serves no pricing page and no
// sign-up page of its own (the-site-shows-a-product-only-as-a-waitlist,
// no-public-repository-holds-a-price).
const own = ["pricing", "sign-up", "signup", "auth"];
scenario(`dist holds no page under ${own.map((dir) => `${dir}/`).join(", ")}`, () => {
  const served = files("dist").filter((path) => own.includes(path.split("/")[0].replace(/\.html$/, "")));
  if (served.length > 0) fail(`dist serves a pricing or sign-up page of the site's own: ${served.join(", ")}`);
});

const app = "https://app.boomdrive.dev/";
const named = pages.flatMap((path) =>
  anchors(readFileSync(join("dist", path), "utf8"))
    .filter((a) => a.text === "Pricing" || a.text === "Sign up")
    .map((a) => ({ path, ...a })),
);
scenario(`each of the ${named.length} links whose text is Pricing or Sign up, on ${pages.length} pages, starts with ${app}`, () => {
  if (named.length === 0) fail("no page links Pricing or Sign up");
  for (const a of named) if (!a.href.startsWith(app)) fail(`${a.path} links ${a.text} to ${a.href}, not under ${app}`);
});

scenario(`none of the ${pages.length} pages links or names an address at stripe.com`, () => {
  for (const path of pages) if (/stripe\.com/i.test(readFileSync(join("dist", path), "utf8"))) fail(`${path} links or names stripe.com`);
});

process.exit(failed ? 1 : 0);
CHECK
)
bun -e "$quick_start" || status=1

# A release where nothing was served: site-stop, which sluice runs after
# every candidate's checks, with a state folder that holds no port, exits
# zero.
state=$(mktemp -d "${TMPDIR:-/tmp}/site-stop.XXXXXX")
if said=$(DEVENV_STATE=$state site-stop 2>&1); then
  echo "check-site: site-stop exits zero where nothing was served"
else
  fail "site-stop fails where nothing was served: $said"
fi
rm -rf "$state"

exit "$status"
