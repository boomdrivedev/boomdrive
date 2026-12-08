# Proposal

## Why

The cloud serves Boomdrive's plans and their prices at `https://app.boomdrive.dev/pricing`, and a sign-up there founds an Account on Boomdrive's Free plan. The site at `boomdrive.dev` links neither, so a reader who wants to see what Boomdrive costs, or to make an account, finds no way from the site. The accepted decision `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing` has each product's site link its pricing and its sign-up at its app's address, and hold no price, plan or limit itself (`no-public-repository-holds-a-price`).

## What Changes

- Every page's masthead links `Pricing` to `https://app.boomdrive.dev/pricing` and `Sign up` to the app's sign-up for Boomdrive, `https://app.boomdrive.dev/auth/sign-in?product=boomdrive`, on a wide screen and in the phone's menu.
- The site names the app's address in one place, `site/src/lib/url.ts`, beside `url()`, so every link to the app goes through it.
- The site serves no pricing page and no sign-up page of its own, and holds no price, plan or limit. `site:test` checks the built pages for both.
- The site's design, `site/docs/site-design.md`, and its working rules, `site/CLAUDE.md`, say that a product appears as a waitlist or as its links to the app's pricing and sign-up, as the new version of `the-site-shows-a-product-only-as-a-waitlist` says.

This carries out two parts of `site/docs/site-design.md`: "The Tools hub", whose masthead paragraph names the row's entries, and "Today and where it's going", whose "What stays private" names what the site keeps off its pages.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `site`: adds the requirement that every page's masthead links the app's pricing and sign-up, and that the site serves no pricing or sign-up page and holds no price, plan or limit.

## Impact

- `site/src/lib/url.ts`: the app's address, beside `url()`.
- `site/src/layouts/Base.astro`: the masthead's `Pricing` and `Sign up` links, in the row and in the phone's menu.
- `site/src/styles/site.css`: the `Sign up` call, and the width where the sections fold under the menu.
- `site/check-site.sh`: the new requirement's scenarios, in `site:test`.
- `site/docs/site-design.md` and `site/CLAUDE.md`: the masthead's entries and what stays private.
- The cloud: none. It serves `/pricing` and `/auth/sign-in?product=boomdrive` already (boomdrive-cloud's `pricing-page` and `member-sign-in` specs).
- Releases: none. A commit that changes only the site is in no release's notes and bumps no version.
