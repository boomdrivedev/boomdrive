// The custom domain of a repository's Pages site, a resource of the site's
// address's program (design Decision 5 of the change
// the-site-serves-at-boomdrive-dev), with its provider, over GitHub's Pages
// API: `GET /repos/{owner}/{repo}/pages` reads the site, and `PUT` sets its
// `cname` and its `https_enforced`. Alchemy's GitHub package has no Pages
// resource. Shaped as Alchemy's custom provider guide shapes a resource, as
// the cloud's WorkOS resources are: one reconcile that converges from any
// state, a read that finds the domain again, an idempotent delete. It runs
// at the user's apply alone, with the user's token from the stack's
// configuration, `GITHUB_TOKEN`, and takes `fetch` from its layer, so its
// tests give it a stub of GitHub's API and move Effect's test clock.
import { Resource } from "alchemy";
import { isResolved } from "alchemy/Diff";
import * as Provider from "alchemy/Provider";
import * as Config from "effect/Config";
import * as Context from "effect/Context";
import * as Data from "effect/Data";
import * as Effect from "effect/Effect";
import * as Layer from "effect/Layer";
import * as Redacted from "effect/Redacted";

const api = "https://api.github.com";

/** GitHub's REST API version and media type, sent with each call. */
export const apiVersion = "2022-11-28";
export const mediaType = "application/vnd.github+json";

/** How long a call to GitHub may take, of Effect's clock: the family's thirty seconds for a call to a remote (`no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds`). */
export const callLimit = "30 seconds";
/** How often the certificate is read again while it is not approved, of Effect's clock. */
export const certificateEvery = "30 seconds";
/** How long the certificate is waited for, in reads every 30 seconds: one hour. */
export const certificateReads = 120;

export interface PagesDomainProps {
  /** The owner of the repository whose Pages site is served at the domain. */
  readonly owner: string;
  readonly repository: string;
  /** The custom domain, which GitHub serves the site at over HTTPS. */
  readonly domain: string;
  /** The names of the records that point the domain at Pages: an input that only orders the domain after them. */
  readonly names: readonly string[];
}

/** What the program's state keeps of the domain, which never holds the token. */
export interface PagesDomainAttributes {
  readonly owner: string;
  readonly repository: string;
  readonly domain: string;
  readonly httpsEnforced: boolean;
}

export type PagesDomain = Resource<
  "GitHub.PagesDomain",
  PagesDomainProps,
  PagesDomainAttributes,
  never,
  Providers
>;

/** The custom domain of a repository's Pages site, set with the token the stack's configuration holds as `GITHUB_TOKEN`. */
export const PagesDomain = Resource<PagesDomain>("GitHub.PagesDomain");

/** The `fetch` the provider calls GitHub's API with: the runtime's at the apply, a stub in the tests. */
export class Fetch extends Context.Service<Fetch, { readonly fetch: typeof globalThis.fetch }>()(
  "GitHub.Fetch",
) {}

/**
 * A call GitHub refused, never answered, or was not reached for. It names
 * the call, GitHub's status and GitHub's message where its answer gives
 * one, and holds no header, token or anything else of the exchange.
 */
export class GitHubError extends Data.TaggedError("GitHubError")<{
  /** The call's method and path, `GET /repos/{owner}/{repo}/pages`. */
  readonly call: string;
  readonly status: number | undefined;
  /** GitHub's message, where its answer gives one. */
  readonly reason: string | undefined;
  readonly message: string;
}> {}

/** The certificate was not approved within the hour: the domain is set, and a later apply enforces HTTPS. */
export class CertificateNotApproved extends Data.TaggedError("CertificateNotApproved")<{
  readonly domain: string;
  readonly state: string;
  readonly message: string;
}> {}

// A token's shape, which GitHub's words never keep here, whatever they echo
// of the call.
const tokens = /\b(?:gh[opsur]_\w+|github_pat_\w+)/g;

const plain = (text: string) => text.replace(tokens, "[token]");

// A Pages site as GitHub's API writes it, as much as the resource reads.
interface Site {
  readonly cname: string | null;
  readonly https_enforced?: boolean;
  readonly https_certificate?: {
    readonly state?: string;
    readonly domains?: readonly string[];
  };
}

type Method = "GET" | "PUT";

interface Answer {
  readonly status: number;
  readonly body: unknown;
}

const failed = (call: string, status: number | undefined, body?: unknown): GitHubError => {
  const message =
    typeof body === "object" && body !== null && "message" in body
      ? (body as { readonly message?: unknown }).message
      : undefined;
  const reason = typeof message === "string" ? plain(message) : undefined;
  return new GitHubError({
    call,
    status,
    reason,
    message:
      status === undefined
        ? `GitHub was not reached for ${call}`
        : `GitHub answered ${status} to ${call}${reason === undefined ? "" : `: ${reason}`}`,
  });
};

// One call to GitHub's API by the token the stack's configuration holds,
// ended after 30 seconds of Effect's clock, its fetch aborted. Any status
// but a success and those `passes` names fails it, with GitHub's message.
const send = (fetch: typeof globalThis.fetch) =>
  Effect.fn(function* (
    method: Method,
    path: string,
    body?: object,
    passes: readonly number[] = [],
  ) {
    const call = `${method} ${path}`;
    const token = yield* Config.Redacted("GITHUB_TOKEN");
    const answer = yield* Effect.tryPromise({
      try: async (signal): Promise<Answer> => {
        const response = await fetch(`${api}${path}`, {
          method,
          headers: {
            Accept: mediaType,
            Authorization: `Bearer ${Redacted.value(token)}`,
            "User-Agent": "boomdrive-site-address",
            "X-GitHub-Api-Version": apiVersion,
            ...(body === undefined ? {} : { "Content-Type": "application/json" }),
          },
          ...(body === undefined ? {} : { body: JSON.stringify(body) }),
          signal,
        });
        const text = await response.text();
        let parsed: unknown;
        try {
          parsed = text === "" ? undefined : JSON.parse(text);
        } catch {
          parsed = undefined;
        }
        return { status: response.status, body: parsed };
      },
      // The cause is left out: it is the runtime's, and the error holds only
      // what it says.
      catch: () => failed(call, undefined),
    }).pipe(
      Effect.timeoutOrElse({
        duration: callLimit,
        orElse: () =>
          Effect.fail(
            new GitHubError({
              call,
              status: undefined,
              reason: undefined,
              message: `${call} was not answered in ${callLimit}`,
            }),
          ),
      }),
    );
    if ((answer.status < 200 || answer.status > 299) && !passes.includes(answer.status)) {
      return yield* failed(call, answer.status, answer.body);
    }
    return answer;
  });

const sitePath = (owner: string, repository: string) => `/repos/${owner}/${repository}/pages`;

// Whether GitHub's certificate is approved for the domain.
const approved = (site: Site, domain: string) =>
  site.https_certificate?.state === "approved" &&
  (site.https_certificate.domains === undefined || site.https_certificate.domains.includes(domain));

const attributes = (
  owner: string,
  repository: string,
  domain: string,
  site: Site,
): PagesDomainAttributes => ({
  owner,
  repository,
  domain,
  httpsEnforced: site.https_enforced === true,
});

/** PagesDomain's provider, which takes `fetch` from its layer. It lists nothing for `alchemy nuke`: a site's domain is no resource of an account. */
export const PagesDomainProvider = () =>
  Provider.effect(
    PagesDomain,
    Effect.gen(function* () {
      const call = send((yield* Fetch).fetch);

      // The site, or none where the repository has no Pages site.
      const site = Effect.fn(function* (owner: string, repository: string) {
        const answer = yield* call("GET", sitePath(owner, repository), undefined, [404]);
        return answer.status === 404 ? undefined : (answer.body as Site);
      });

      const write = (owner: string, repository: string, body: object) =>
        call("PUT", sitePath(owner, repository), body);

      return {
        // Another repository's site is another domain to set and this one
        // to clear.
        diff: ({ olds, news }) =>
          Effect.sync(() =>
            isResolved(news) && (news.owner !== olds.owner || news.repository !== olds.repository)
              ? ({ action: "replace" } as const)
              : undefined,
          ),

        read: Effect.fn(function* ({ olds, output }) {
          const owner = output?.owner ?? olds.owner;
          const repository = output?.repository ?? olds.repository;
          const domain = output?.domain ?? olds.domain;
          const found = yield* site(owner, repository);
          return found?.cname === domain ? attributes(owner, repository, domain, found) : undefined;
        }),

        reconcile: Effect.fn(function* ({ news }) {
          const { owner, repository, domain } = news;
          const path = sitePath(owner, repository);
          let found = yield* site(owner, repository);
          if (found === undefined) {
            return yield* failed(`GET ${path}`, 404, {
              message: `${owner}/${repository} has no Pages site`,
            });
          }
          if (found.cname !== domain) {
            yield* write(owner, repository, { cname: domain });
            found = (yield* site(owner, repository)) ?? found;
          }
          if (found.https_enforced !== true) {
            // GitHub issues the certificate once the records point at Pages,
            // and refuses https_enforced until then.
            for (let read = 1; !approved(found, domain); read++) {
              if (read > certificateReads) {
                const state = found.https_certificate?.state ?? "none";
                return yield* new CertificateNotApproved({
                  domain,
                  state,
                  message: `${domain} is set as the custom domain of ${owner}/${repository}'s Pages site, and GitHub's certificate for it is still ${state} after an hour: a later apply enforces HTTPS`,
                });
              }
              yield* Effect.sleep(certificateEvery);
              found = (yield* site(owner, repository)) ?? found;
            }
            yield* write(owner, repository, { https_enforced: true });
            found = { ...found, https_enforced: true };
          }
          return attributes(owner, repository, domain, found);
        }),

        // Idempotent: a site that holds another domain, none, or is gone
        // holds nothing of this resource's.
        delete: Effect.fn(function* ({ output }) {
          const { owner, repository, domain } = output;
          const found = yield* site(owner, repository);
          if (found?.cname === domain) {
            yield* write(owner, repository, { cname: null });
          }
        }),
      };
    }),
  );

export class Providers extends Provider.ProviderCollection<Providers>()("GitHub") {}

/** The providers of this module's resources, for the program's stack beside Cloudflare's, calling GitHub with the runtime's `fetch`. */
export const providers = () =>
  Layer.effect(Providers, Provider.collection([PagesDomain])).pipe(
    Layer.provide(PagesDomainProvider()),
    Layer.provide(Layer.succeed(Fetch)({ fetch: globalThis.fetch })),
  );
