# Spec Delta

## ADDED Requirements

### Requirement: Every page's masthead links the app's pricing and sign-up

Every page's masthead SHALL link `Pricing` to `https://app.boomdrive.dev/pricing` and `Sign up` to `https://app.boomdrive.dev/auth/sign-in?product=boomdrive`, the app's sign-up for Boomdrive (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`). On a phone both SHALL be in the masthead's menu, which opens with scripts off. `Sign up` SHALL be the masthead's call, in the accent's lighter tone in light and dark, and SHALL not move.

#### Scenario: Every page's masthead

- **WHEN** `site:test` reads every built page
- **THEN** its masthead's sections link `https://app.boomdrive.dev/pricing` as `Pricing`, and its masthead links `https://app.boomdrive.dev/auth/sign-in?product=boomdrive` as `Sign up`

#### Scenario: At a phone's width, with scripts off

- **WHEN** `site:test` reads every built page
- **THEN** the masthead's menu, a `details` element, holds a link `Pricing` to `https://app.boomdrive.dev/pricing` and a link `Sign up` to `https://app.boomdrive.dev/auth/sign-in?product=boomdrive`

#### Scenario: The call in light and dark

- **WHEN** `site:test` reads the built stylesheet
- **THEN** the rule of the masthead's `Sign up` call takes its colour from `--accent-text`, which the stylesheet sets for the light theme and for the dark theme

#### Scenario: The call holds still

- **WHEN** `site:test` reads the built stylesheet
- **THEN** no rule of the masthead's `Sign up` call sets a `transition` or an `animation`, so the call moves for no reader, reduced motion or not

### Requirement: The site holds no price of Boomdrive's

The site SHALL serve no pricing page and no sign-up page of its own, every link named `Pricing` or `Sign up` SHALL lead to `https://app.boomdrive.dev`, and no page SHALL link or name Stripe's address. Boomdrive's plans, their prices and their limits are the app's alone (`the-site-shows-a-product-only-as-a-waitlist`, `no-public-repository-holds-a-price`).

#### Scenario: No pricing or sign-up page of the site's own

- **WHEN** `site:test` lists `site/dist`
- **THEN** it holds no page under `pricing/`, `sign-up/`, `signup/` or `auth/`

#### Scenario: Pricing and Sign up lead to the app

- **WHEN** `site:test` reads every built page
- **THEN** each link whose text is `Pricing` or `Sign up` leads to an address that starts with `https://app.boomdrive.dev/`

#### Scenario: No link to Stripe

- **WHEN** `site:test` reads every built page
- **THEN** no page links or names an address at `stripe.com`
