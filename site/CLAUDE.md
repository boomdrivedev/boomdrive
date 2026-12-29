# CLAUDE.md

Boomdrive's site, `site/` of boomdrivedev/boomdrive: the Method's principles,
field notes, the fleet's measurements and the tools, an Astro site on bun
served at the root of `https://boomdrive.dev`. `docs/` holds its design
and plans; read `docs/site-design.md` first. The paths here are read from
`site/`.

The site's rules are claims in Boom, as the rest of the repository's are.
`boom query --path boomdrive:site/<file>` gives the claims that bind a file,
and a new rule that guides other work in its scope (the whole system, a
context or this repository) is proposed to Boom as a claim, never written as
a file; what one change builds stays in its OpenSpec change
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
The claims that bind the site's work:

- Nothing commercial goes here: revenue and product plans live in the private
  strategy repository, and Boomdrive's plans and their prices in the app. A
  product appears on the site only as a waitlist or as links to its app's
  pricing and sign-up, and the site holds no price, plan or limit
  (`the-site-shows-a-product-only-as-a-waitlist`).
- No client is named, and no measurement or example comes from client work.
  Measurements read our own repositories only (`the-site-names-no-client-and-measures-only-our-own-work`).
- A field note is never rewritten after it is published; a later note
  supersedes it. The Method's pages are revised in place, with a version and a
  changelog entry (`a-published-field-note-is-never-rewritten`).
- The glossary in `src/content/terms/terms.yaml` is the one vocabulary; add a
  term there, never in `styles/` (those files are generated) (`the-glossary-is-the-sites-one-vocabulary`).
- A change to what the site shows is content work, below (`a-change-to-what-the-site-shows-is-content-work`).
- Every internal link goes through `url()` in `src/lib/url.ts`, never a bare
  root path: the site is served at the root of `https://boomdrive.dev`
  (`the-site-is-served-at-boomdrive-dev-and-links-through-url`).
- Our own fleet's drives and machines are named only on the measurement and
  field-note pages and the content they are built from, as ours. The guides,
  reference, glossary, quick start, the site's design and its archived changes
  name none of ours, and no page presents a name of ours as the reader's own
  (`our-fleets-names-appear-only-on-measurement-and-field-note-pages`).
- The quick start, `/start/`, is the one line a reader gives their coding
  agent, naming crew's setup skill, `setting-up-crew`, which the site
  publishes from crew's tree at the release the devenv shell pins. The
  repository holds no copy of the skill's words, and no task reads them
  (`the-quick-start-is-one-line-a-person-gives-their-agent`, `no-task-reads-markdown`).

Working here:

- Every tool comes from the repository's `devenv.nix`; never a global install.
  Run `site-check` in the devenv shell before committing content: the type
  check, the build and the site's tests, each a task of the moon project
  `site`, then `prose`, Vale over the words. Vale is the writers' own check
  and no task of the gate's (`the-glossary-is-the-sites-one-vocabulary`): its errors and a schema
  failure both fail `site-check`, and a Vale warning is fixed, not ignored.
- After a change to `src/content.config.ts`, restart the dev server
  (`astro dev stop`, then `bun run dev`) rather than debug the page: Astro
  7.3.5's dev server stops finishing responses after one.
- Conventional Commits; stage by explicit paths. `main` moves only through
  sluice (`.config/sluice.toml` at the repository's root), whose gate runs the
  repository's static checks, the site's type check and workflow lint among
  them, as moon tasks tagged `check-static`; nothing is pushed to it by hand.
  The workflow `pages` (`.github/workflows/pages.yml`) publishes `main`'s site
  at each push that changes it. Such a landing makes a version of the site,
  `site-v<version>`, whose archive `site:archive` builds and nothing deploys,
  and none of the flake.

A change to what the site shows (a diagram, a page's words, a figure, a tools
strip) is content work: it reads `docs/content-brief.md` whole and a one-line
task naming the pages or diagrams, and runs as the `content` kind in the
repository's `.config/flume.toml`. It is not written up as an OpenSpec change.

**Specs.** The site's specs are the repository's, under `openspec/specs/`. A
fix or a chore that changes what a spec states edits that spec's text in the
same commit as the fix. It writes no OpenSpec change: no proposal, no design,
no tasks and no archive. An OpenSpec change stays the way a change, new
behaviour designed as one, alters the specs: a proposal, a delta spec, and
tasks, validated with `openspec validate --strict` and archived with
`openspec archive`, so the spec reconciles, under the site's rules in
`openspec/config.yaml`, in the same branch as the work. The person,
2026-12-18: "It just seems ridiculous to write an OpenSpec change for what
amounts to one tiny config version fix".
