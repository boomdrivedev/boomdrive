// The site-address spec's scenarios on the Pages domain's resource: "The
// program sets the Pages site's custom domain" (but "The domain waits on
// the records", address.test.ts's), "HTTPS is enforced once GitHub's
// certificate is approved", "The resource finds its domain again and
// removes it" and "GitHub's refusals name the call and never the token".
// Each runs the provider against a stub of GitHub's API on Effect's test
// clock, which the run moves on 30 seconds at a time while the provider
// waits, and asserts no bound on real time
// (a-gate-test-asserts-no-real-time-bound).
import { describe, expect, test } from "bun:test";
import * as ConfigProvider from "effect/ConfigProvider";
import * as Effect from "effect/Effect";
import * as Fiber from "effect/Fiber";
import * as Layer from "effect/Layer";
import { TestClock } from "effect/testing";
import {
  apiVersion,
  Fetch,
  mediaType,
  PagesDomain,
  type PagesDomainAttributes,
  type PagesDomainProps,
  PagesDomainProvider,
} from "../pages.ts";

const token = "ghs_test";
const path = "/repos/boomdrivedev/boomdrive/pages";
const props: PagesDomainProps = {
  owner: "boomdrivedev",
  repository: "boomdrive",
  domain: "boomdrive.dev",
  names: ["boomdrive.dev", "www.boomdrive.dev"],
};

/** A call the stub was sent, with the program's clock when it was sent. */
interface Call {
  readonly method: string;
  readonly path: string;
  readonly body: unknown;
  readonly headers: Headers;
  readonly at: number;
}

/** The stub's answer to a call: a status and a body, or none ever. */
type Answer = { readonly status: number; readonly body?: unknown } | "never";

/** A stub of GitHub's API: each call recorded, and answered by `answer`. */
const github = (answer: (call: Call, calls: readonly Call[]) => Answer) => {
  const calls: Call[] = [];
  let now = () => 0;
  const fetch = (async (input: string | URL | Request, init?: RequestInit) => {
    const url = new URL(String(input));
    expect(url.origin).toBe("https://api.github.com");
    const call: Call = {
      method: init?.method ?? "GET",
      path: url.pathname,
      body: typeof init?.body === "string" ? JSON.parse(init.body) : undefined,
      headers: new Headers(init?.headers),
      at: now(),
    };
    calls.push(call);
    const answered = answer(call, calls);
    if (answered === "never") {
      return new Promise<Response>((_, reject) =>
        init?.signal?.addEventListener("abort", () => reject(new Error("aborted"))),
      );
    }
    return new Response(answered.body === undefined ? null : JSON.stringify(answered.body), {
      status: answered.status,
    });
  }) as typeof globalThis.fetch;
  return {
    calls,
    fetch,
    writes: () => calls.filter((call) => call.method !== "GET"),
    clock: (read: () => number) => {
      now = read;
    },
  };
};

type Stub = ReturnType<typeof github>;
type Service = Effect.Success<typeof PagesDomain.Provider>;

// A turn of the event loop, so the stub's answers reach the provider
// before the clock moves.
const settle = Effect.promise(() => new Promise<void>((resolve) => setImmediate(resolve)));

/**
 * Runs `program` with the provider against `stub`, the token `ghs_test`
 * in the stack's configuration and Effect's test clock, which it moves on
 * 30 seconds each time the provider waits, until the program ends.
 */
const run = <A, E>(stub: Stub, program: (service: Service) => Effect.Effect<A, E>) =>
  Effect.runPromise(
    Effect.gen(function* () {
      const clock = yield* TestClock.testClockWith((testClock) => Effect.succeed(testClock));
      stub.clock(() => clock.currentTimeMillisUnsafe());
      const service = yield* PagesDomain.Provider;
      const fiber = yield* Effect.forkChild(Effect.exit(program(service)));
      for (let turn = 0; turn < 1000; turn++) {
        yield* settle;
        yield* settle;
        if (fiber.pollUnsafe() !== undefined) return yield* Fiber.join(fiber);
        yield* TestClock.adjust("30 seconds");
      }
      return yield* Effect.die(new Error("the provider never ended"));
    }).pipe(
      Effect.provide(PagesDomainProvider()),
      Effect.provide(Layer.succeed(Fetch)({ fetch: stub.fetch })),
      Effect.provide(ConfigProvider.layer(ConfigProvider.fromUnknown({ GITHUB_TOKEN: token }))),
      Effect.provide(TestClock.layer()),
    ),
  );

const session = { note: () => Effect.void };
const reconcile = (service: Service) =>
  service.reconcile({
    id: "Domain",
    fqn: "Domain",
    instanceId: "test",
    news: props,
    olds: undefined,
    output: undefined,
    session,
    bindings: [],
  });

const succeeded = <A, E>(exit: import("effect/Exit").Exit<A, E>): A => {
  if (exit._tag !== "Success") throw new Error(`the provider failed: ${String(exit.cause)}`);
  return exit.value;
};
const failure = <A, E>(exit: import("effect/Exit").Exit<A, E>): E & { message: string } => {
  if (exit._tag !== "Failure") throw new Error("the provider did not fail");
  const reason = exit.cause.reasons[0];
  if (reason?._tag !== "Fail") throw new Error(`the provider died: ${String(exit.cause)}`);
  return reason.error as E & { message: string };
};

// Every word an error carries: its message, its fields and its stack.
const told = (error: object) =>
  [String(error), JSON.stringify({ ...error }), (error as Error).stack ?? ""].join("\n");

const site = (cname: string | null, https: boolean, state?: string) => ({
  cname,
  https_enforced: https,
  ...(state === undefined ? {} : { https_certificate: { state, domains: [props.domain] } }),
});

describe("The program sets the Pages site's custom domain", () => {
  test("A site with no custom domain: it sends PUT with cname boomdrive.dev, by GitHub's API version and media type", async () => {
    let cname: string | null = null;
    const stub = github((call) => {
      if (call.method === "PUT") {
        const body = call.body as { cname?: string };
        if (body.cname !== undefined) cname = body.cname;
        return { status: 204 };
      }
      return { status: 200, body: site(cname, false, cname === null ? undefined : "approved") };
    });
    succeeded(await run(stub, reconcile));
    expect(stub.writes()[0]).toMatchObject({
      method: "PUT",
      path,
      body: { cname: "boomdrive.dev" },
    });
    for (const call of stub.calls) {
      expect(call.headers.get("Accept")).toBe(mediaType);
      expect(call.headers.get("X-GitHub-Api-Version")).toBe(apiVersion);
      expect(call.headers.get("Authorization")).toBe(`Bearer ${token}`);
    }
  });

  test("A site that already holds the domain: it sends no write, and its attributes give the domain and HTTPS enforced", async () => {
    const stub = github(() => ({ status: 200, body: site("boomdrive.dev", true, "approved") }));
    const attributes = succeeded(await run(stub, reconcile));
    expect(stub.writes()).toEqual([]);
    expect(attributes).toEqual({
      owner: "boomdrivedev",
      repository: "boomdrive",
      domain: "boomdrive.dev",
      httpsEnforced: true,
    });
  });
});

describe("HTTPS is enforced once GitHub's certificate is approved", () => {
  test("The certificate is approved after a wait: https_enforced is sent once, after the read that finds it approved", async () => {
    let reads = 0;
    const stub = github((call) => {
      if (call.method === "PUT") return { status: 204 };
      reads += 1;
      return {
        status: 200,
        body: site("boomdrive.dev", false, reads <= 2 ? "authorization_pending" : "approved"),
      };
    });
    const attributes = succeeded(await run(stub, reconcile));
    expect(stub.calls.map(({ method, body, at }) => ({ method, body, at }))).toEqual([
      { method: "GET", body: undefined, at: 0 },
      { method: "GET", body: undefined, at: 30_000 },
      { method: "GET", body: undefined, at: 60_000 },
      { method: "PUT", body: { https_enforced: true }, at: 60_000 },
    ]);
    expect(attributes.httpsEnforced).toBe(true);
  });

  test("The certificate is not approved within the hour: it fails saying boomdrive.dev is set, naming its state, and sends no https_enforced", async () => {
    const stub = github((call) =>
      call.method === "PUT"
        ? { status: 204 }
        : { status: 200, body: site("boomdrive.dev", false, "authorization_pending") },
    );
    const error = failure(await run(stub, reconcile));
    expect(error.message).toContain("boomdrive.dev is set");
    expect(error.message).toContain("authorization_pending");
    expect(error.message).toContain("a later apply enforces HTTPS");
    expect(stub.writes()).toEqual([]);
    // Read every 30 seconds of the program's clock, for the hour.
    const reads = stub.calls.map((call) => call.at);
    expect(reads.at(-1)).toBe(3_600_000);
    expect(reads.every((at, index) => at === index * 30_000)).toBe(true);
  });
});

describe("The resource finds its domain again and removes it", () => {
  test("A lost state: the read gives the domain and whether HTTPS is enforced, as GitHub holds them", async () => {
    const stub = github(() => ({ status: 200, body: site("boomdrive.dev", false, "approved") }));
    const found = succeeded(
      await run(stub, (service) => {
        if (service.read === undefined) throw new Error("the provider gives no read");
        return service.read({
          id: "Domain",
          fqn: "Domain",
          instanceId: "test",
          olds: props,
          output: undefined,
        });
      }),
    );
    expect(found).toEqual({
      owner: "boomdrivedev",
      repository: "boomdrive",
      domain: "boomdrive.dev",
      httpsEnforced: false,
    });
    expect(stub.writes()).toEqual([]);
  });

  const output: PagesDomainAttributes = {
    owner: "boomdrivedev",
    repository: "boomdrive",
    domain: "boomdrive.dev",
    httpsEnforced: true,
  };
  const remove = (service: Service) =>
    service.delete({
      id: "Domain",
      fqn: "Domain",
      instanceId: "test",
      olds: props,
      output,
      session,
      bindings: [],
    });

  test("A removal: it sends PUT with cname null", async () => {
    const stub = github((call) =>
      call.method === "PUT"
        ? { status: 204 }
        : { status: 200, body: site("boomdrive.dev", true, "approved") },
    );
    succeeded(await run(stub, remove));
    expect(stub.writes().map(({ method, path, body }) => ({ method, path, body }))).toEqual([
      { method: "PUT", path, body: { cname: null } },
    ]);
  });

  for (const [what, answer] of [
    ["another cname", { status: 200, body: site("example.com", true, "approved") }],
    ["none", { status: 200, body: site(null, false) }],
    ["no Pages site", { status: 404, body: { message: "Not Found" } }],
  ] as const) {
    test(`A removal with nothing to remove, ${what}: it succeeds and sends no write`, async () => {
      const stub = github(() => answer);
      succeeded(await run(stub, remove));
      expect(stub.writes()).toEqual([]);
    });
  }
});

describe("GitHub's refusals name the call and never the token", () => {
  test("A refusal: it fails naming PUT /repos/boomdrivedev/boomdrive/pages, 403 and GitHub's message, and none holds the token", async () => {
    const stub = github((call) =>
      call.method === "PUT"
        ? { status: 403, body: { message: "Resource not accessible by integration" } }
        : { status: 200, body: site(null, false) },
    );
    const error = failure(await run(stub, reconcile));
    expect(error.message).toContain(`PUT ${path}`);
    expect(error.message).toContain("403");
    expect(error.message).toContain("Resource not accessible by integration");
    expect(told(error)).not.toContain(token);
  });

  test("A call that never answers: it fails naming GET /repos/boomdrivedev/boomdrive/pages, not answered in 30 seconds", async () => {
    const stub = github(() => "never");
    const error = failure(await run(stub, reconcile));
    expect(error.message).toBe(`GET ${path} was not answered in 30 seconds`);
    expect(told(error)).not.toContain(token);
  });

  test("The state holds no token: the attributes hold the domain and whether HTTPS is enforced, and nothing of the token", async () => {
    const stub = github(() => ({ status: 200, body: site("boomdrive.dev", true, "approved") }));
    const attributes = succeeded(await run(stub, reconcile));
    expect(Object.keys(attributes).sort()).toEqual([
      "domain",
      "httpsEnforced",
      "owner",
      "repository",
    ]);
    expect(JSON.stringify(attributes)).not.toContain(token);
  });
});
