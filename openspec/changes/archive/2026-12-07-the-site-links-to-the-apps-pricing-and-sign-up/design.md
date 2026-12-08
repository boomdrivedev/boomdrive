# Design

## Context

See proposal.md, Why. The site's masthead (`site/src/layouts/Base.astro`) is a family site's header: the family bar, then a row with Boomdrive's mark and name, the sections and the repository's mark. One list, `sections`, draws both the row's sections and the phone's menu, a `details` element that opens with scripts off; below `50rem` the row's sections hide and the menu shows (`site/src/styles/site.css`). Every internal link goes through `url()` in `site/src/lib/url.ts` (`the-site-is-served-at-boomdrive-dev-and-links-through-url`). `site:test` (`site/check-site.sh`) reads the built pages and the built stylesheet, and already proves that every page's masthead links `Start` (the `quick-start` spec).

The cloud serves Boomdrive's pricing at `https://app.boomdrive.dev/pricing` to anyone, and a sign-in begun at `https://app.boomdrive.dev/auth/sign-in?product=boomdrive` founds a new person's Account on Boomdrive's Free plan with no card (boomdrive-cloud's `pricing-page`, `member-sign-in` and `accounts` specs, whose scenario "A sign-up from boomdrive.dev" names that address).

The claims this design relies on:

- `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`: the site at the apex holds no price, and its pricing and sign-up links lead to the app's address.
- `no-public-repository-holds-a-price`: a public site links to sign-up on the app's domain, and holds no price, plan or limit.
- `boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app`: production is `app.boomdrive.dev`.
- `nothing-commercial`: the repository holds no pricing, tier, customer or hosted service. A link to the hosted service's own pages holds none of them.
- `the-site-is-served-at-boomdrive-dev-and-links-through-url`: `url()` stays for the site's own paths. The app is another host, so its links go through a function of their own beside `url()`.
- `a-change-to-what-the-site-shows-is-content-work`: its list of what does not break it holds an OpenSpec change to the site's checks. This change adds a requirement of the `site` spec and the checks of `site:test` that prove it, and the masthead's two links are what those checks read, as the `quick-start` spec holds the masthead's `Start`. No page's words or diagram changes.

The design departs from `the-site-shows-a-product-only-as-a-waitlist@3b054e51b701`, which counts "a product shown as more than a waitlist" as a break. The accepted decision `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing` binds boomdrive and has the site link Pricing and Sign up to the app, so the rule changes with it. Its new version, `the-site-shows-a-product-only-as-a-waitlist@3650bd0c26db`, is proposed with that decision as its cause: a product appears only as a waitlist or as links to its app's pricing and sign-up, and the site holds no price, plan or limit.

The parts of `site/docs/site-design.md` this design relies on: "The Tools hub", whose bullet "The site wears the family's look" names the masthead's row and its fold and gives the primary call the accent's lighter tone; and "Today and where it's going", whose "What stays private" this change brings to the new version of the rule.

## Goals / Non-Goals

**Goals:**

- Every page's masthead leads a reader to Boomdrive's pricing and to its sign-up, on a wide screen and on a phone, with scripts off.
- The site names the app's address once.
- `site:test` refuses a built site that serves its own pricing or sign-up page, links Stripe, or leads `Pricing` or `Sign up` anywhere but the app.

**Non-Goals:**

- No waitlist, newsletter or sign-up form on the site. The home page's newsletter placeholder stays as it is.
- No page's words change, and no diagram. A page that tells a reader to sign up is content work.
- No check that a page holds no amount of money: the measurements cost the fleet's work with a model vendor's list prices, and a field note can cite a vendor's plan, which the rule allows. The claim, its reviewers and the content kind hold the rest.
- timber.dev's links: they are `boomdrivedev/timber`'s.
- The cloud's pages, its sign-up setting in WorkOS and its addresses.

## Decisions

### 1. The app's address lives beside `url()`

`site/src/lib/url.ts` exports `app(path)`, which gives `https://app.boomdrive.dev` with the path after it. The masthead calls `app("/pricing")` and `app("/auth/sign-in?product=boomdrive")`. The address is fixed, not read from the build's environment: the site at the apex is production's, and production is `app.boomdrive.dev` (`boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app`).

- Not taken: the full addresses written in `Base.astro`. The address would sit in two links, and a third link to the app would copy it again.
- Not taken: an environment variable such as `PUBLIC_APP_URL`. The site has one production, and a build with no variable set would link nothing.

### 2. Pricing is a section, and Sign up is the masthead's call

`Pricing` joins `sections` after `About`, so it is in the row's sections and in the phone's menu, drawn as every section is. It never takes `aria-current`, since no page of the site is under the app's address.

`Sign up` is the masthead's one call. On a wide screen it sits in the row after the sections and before the repository's mark, a link in the accent's lighter tone, `--accent-text`, which `site.css` sets for the light theme and for the dark theme. It sets no `transition` and no `animation`. On a phone the row's call hides with the sections, and the menu holds `Sign up` as its last entry, after `Pricing`.

- Not taken: `Sign up` as a section like the others. It is the one action of the row, and the site's design gives the primary call the lighter tone.
- Not taken: `Sign up` kept in the row on a phone. The phone's row holds the mark and name, the repository's mark and the menu button, and a fourth entry crowds a 320-pixel screen.
- Not taken: `Sign up` leading to `/pricing`. Two links would reach one page, and a reader who means to sign up would take one more step. The pricing page's own `Sign up for Free` leads to the same sign-in.

### 3. The sections fold at a wider screen

The row today holds its seven sections with about 4rem to spare at `50rem`. `Pricing` and `Sign up` add about 10rem, so the row's sections and call hide, and the menu shows, below `64rem`. The row's height keeps its own width, `50rem`.

- Not taken: a smaller gap between the sections. It reads as a list of words more than as sections, and it gains about 3rem, too little for the two entries.

### 4. `site:test` proves each scenario from the built site

The checks join the quick start's checks in `check-site.sh`, which read `dist` and the built stylesheet under `dist/_astro` with bun, and say each scenario's line where it holds:

- Every page's row links `Pricing` in its sections and `Sign up` after them, and its menu holds both, each at the address the spec names.
- The built stylesheet's rule for the call takes its colour from `--accent-text`, and the stylesheet sets `--accent-text` for `:root[data-theme="light"]`, for the reader's light setting and for `:root`. No rule for the call sets `transition` or `animation`.
- `dist` holds no page under `pricing/`, `sign-up/`, `signup/` or `auth/`. Each link whose text is `Pricing` or `Sign up` starts with `https://app.boomdrive.dev/`. No page holds `stripe.com`.

The checks read the built pages and stylesheet alone and no Markdown file (`no-task-reads-markdown`).

### 5. The site's design and working rules say the new rule

`site/docs/site-design.md`'s masthead bullet names the row's entries with `Pricing` and the `Sign up` call, and its "What stays private" says that a product appears only as a waitlist or as links to its app's pricing and sign-up. `site/CLAUDE.md`'s first bullet says the same, citing `the-site-shows-a-product-only-as-a-waitlist`. Neither file holds a rule of its own: each cites the claim.

## Risks / Trade-offs

- [Production's WorkOS has sign-up off, so a reader who is not invited cannot finish a sign-up] → The setting is the cloud's, by the person's hand where no API sets it. The site's link stands as the decision gives it.
- [The cloud moves its sign-in path] → The address lives once, in `url.ts`, and the cloud's `member-sign-in` spec names `/auth/sign-in?product=boomdrive` as the link from boomdrive.dev, so a move is a change of that spec and of this one line.
- [The masthead folds under the menu on screens from 50rem to 64rem, a tablet held wide among them] → The menu holds every section and the call, and opens with scripts off.
- [The new version of `the-site-shows-a-product-only-as-a-waitlist` waits on the person while the code is built] → The accepted decision that causes it already binds boomdrive, and the person accepts or rejects the version with its cause.
- [A visitor leaves the site to read the prices] → The decision takes this cost so that a price lives in Stripe alone.
