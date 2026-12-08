# Verify: the-site-links-to-the-apps-pricing-and-sign-up

The work on `change/the-site-links-to-the-apps-pricing-and-sign-up` at
`b5863cf1`, cut from `bolt/boomdrives-site-links-to-the-apps-pricing`
(`f51f266a`), passes the whole checks. OpenSpec finds every task done and
the change valid under `--strict`, and the site meets each requirement and
scenario of the delta spec. The change is archived.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-fast` ran once on
the branch as it stood. Every task tagged `check-static` is also tagged
`check-fast`, so this layer is the whole set of checks. The result was
exit 0, "Tasks: 41 completed (23 cached)", in 3m 44s.

Eighteen tasks ran, and moon replayed the other twenty-three from its
cache. moon replays a task only when its inputs match a run that passed.
Every task passed.

- `boomdrive`: format, lint (clippy -D warnings) and type check passed.
  Tests: 878 run, 878 passed.
- `boomdrive-control`: format, lint, type check, tests: 48 run, 48 passed.
- `boomdrive-crew`: format, lint, type check, tests: 197 run, 197 passed.
- `boomdrive-hosted`: format, lint, type check, tests: 234 run, 234 passed.
- `nix`: format, lint, type check, Mac scripts (`mac-sh`) and tests
  ("every case holds") passed.
- `root`: format, toolchain, specs (31 passed, 0 failed), changes ("1
  open, each valid under openspec validate --strict"), commits, releases,
  install, versions and workflow passed.
- `site`: install, check (astro check, 33 files: 0 errors, 0 warnings,
  0 hints), build, tests and workflow passed. moon replayed `site:build`
  and `site:test` from its cache, because their inputs are unchanged
  since a run that passed. The replayed `site:test` prints each of the
  seven new scenarios' lines (see Specs below).
- `site-address`: install, format, lint, type check and tests passed.
- `models`: type check passed.

moon warned that it could not store blobs in its shared local cache, and
could not package task outputs, from sluice's sandbox. That affects only
the cache. No task failed because of it.

## OpenSpec

- `devenv shell -- openspec instructions apply --change the-site-links-to-the-apps-pricing-and-sign-up --json`:
  state `all_done`, 6 of 6 tasks done.
- `devenv shell -- openspec validate the-site-links-to-the-apps-pricing-and-sign-up --strict`:
  `Change 'the-site-links-to-the-apps-pricing-and-sign-up' is valid`.
- `root:changes` passed in the run above, so the change archives cleanly
  into a scratch copy of the specs.

## Tasks

- 1.1: `site/src/lib/url.ts` exports `app(path)`, which gives
  `https://app.boomdrive.dev` with the path after it. It sits beside
  `url()`. Its comment says that the app is another host and names
  `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`.
- 1.2: in `site/src/layouts/Base.astro`, `sections` ends with
  `{ href: app("/pricing"), label: "Pricing" }` after `About`.
  `current()` sets `aria-current` only on the site's own paths. The row
  holds `<a class="sign-up">` between the sections and `.repo`, and the
  menu's `nav` ends with the same link. In the built
  `site/dist/index.html`, the row is the seven sections, `Pricing`,
  `Sign up` and then the repository's mark. The menu is the seven
  sections, `Pricing` and then `Sign up`.
- 1.3: in `site/src/styles/site.css`, `.row > .sign-up` takes
  `var(--accent-text)` and sets no `transition` and no `animation`.
  `@media (width < 64rem)` hides `.topbar .sections` and
  `.row > .sign-up` and shows `.menu`. `--row` still grows at
  `min-width: 50rem`. The family theme's `base.css` sets no transition on
  links. This stage did not repeat the task's look in a browser.
- 1.4 and 2.1: `site/check-site.sh` holds the seven scenarios, and each
  prints its line (see Specs).
- 3.1: the task's two `grep` commands print `1` and `1`, then `0` and
  `0`, for `site/docs/site-design.md` and `site/CLAUDE.md`.

## Specs

`specs/site/spec.md`, with two ADDED requirements, each proven by
`site:test` on the built site:

### Every page's masthead links the app's pricing and sign-up

- "Every page's masthead": "every page's masthead's sections link Pricing
  at https://app.boomdrive.dev/pricing, never as the page a reader is on,
  and its row links Sign up at
  https://app.boomdrive.dev/auth/sign-in?product=boomdrive after them, 12
  pages".
- "At a phone's width, with scripts off": "every page's menu, a details
  element, holds Pricing at https://app.boomdrive.dev/pricing and Sign up
  at https://app.boomdrive.dev/auth/sign-in?product=boomdrive, 12 pages".
- "The call in light and dark": "the call's rule takes its colour from
  --accent-text, which the stylesheet sets for :root,
  :root[data-theme="light"] and the reader's light setting". `:root` is
  the dark theme and the default.
- "The call holds still": "no rule of the call, 4 in the built
  stylesheet, sets a transition or an animation".

### The site holds no price of Boomdrive's

- "No pricing or sign-up page of the site's own": "dist holds no page
  under pricing/, sign-up/, signup/, auth/".
- "Pricing and Sign up lead to the app": "each of the 48 links whose text
  is Pricing or Sign up, on 12 pages, starts with
  https://app.boomdrive.dev/".
- "No link to Stripe": "none of the 12 pages links or names an address at
  stripe.com".

## Claims

- `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`
  is accepted at `c0b331e5e599`.
- `the-site-shows-a-product-only-as-a-waitlist` is accepted at
  `0b34345f34d7`: "A product appears only as a waitlist or as links to its
  app's pricing and sign-up". The site's design and its working rules now
  say this. design.md names the draft `3650bd0c26db`. Boom refused that
  draft because its cause had a newer version. `0b34345f34d7` amends it
  with the same words and the accepted cause.
- `no-public-repository-holds-a-price` is accepted at `9e9675e9b973`.
