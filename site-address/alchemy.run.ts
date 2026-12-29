// The site's address's Alchemy program
// (boomdrive-dev-serves-the-site-at-its-apex-and-each-live-stage-at-a-name-under-it):
// the stack site-address, whose one stage, boomdrive-dev, declares the
// zone boomdrive.dev's records for GitHub Pages and the Pages site's
// custom domain, from address.ts' declaration. It finds the zone, which
// the user made, by its name, for the account Alchemy's profile signs in
// to, so no account id is in the tree
// (no-private-text-or-real-host-name-in-the-repository), and touches no
// record it does not declare. Its state is Alchemy's local store, under
// `.alchemy/` in the working directory, which the apply makes the user's
// state folder, outside every tree and clone
// (the-hosts-clones-hold-only-what-is-made-again); it holds no secret, so
// it is sealed by nothing. Its one secret, the user's GITHUB_TOKEN, comes
// from the process's environment alone, which the apply gives from
// `gh auth token`. Only scripts/apply.sh runs it.
import * as Cloudflare from "@alchemy.run/cloudflare";
import * as Alchemy from "alchemy";
import * as Effect from "effect/Effect";
import * as Layer from "effect/Layer";
import { declaration } from "./address.ts";
import * as GitHub from "./pages.ts";

export default Alchemy.Stack(
  "site-address",
  {
    providers: Layer.mergeAll(Cloudflare.providers(), GitHub.providers()),
    state: Alchemy.localState(),
    secrets: Alchemy.Secrets.ProcessEnv(),
  },
  Effect.gen(function* () {
    const declared = declaration(yield* Alchemy.Stage);
    const zone = Cloudflare.Zone.Zone.lookup({ name: declared.zone });
    // One record each, DNS only: a set of Cloudflare.DNS.Records shares one
    // content, and four sets at one name and type would overwrite each
    // other's.
    const records: Cloudflare.DNS.Record[] = [];
    for (const record of declared.records) {
      records.push(
        yield* Cloudflare.DNS.Record(record.id, {
          zoneId: zone.zoneId,
          name: record.name,
          type: record.type,
          content: record.content,
          proxied: record.proxied,
          ttl: record.ttl,
        }),
      );
    }
    // The records' names, from their outputs, order the domain after them:
    // GitHub issues its certificate only once they point at Pages.
    const domain = yield* GitHub.PagesDomain("PagesDomain", {
      owner: declared.domain.owner,
      repository: declared.domain.repository,
      domain: declared.domain.domain,
      names: records.map((record) => record.name),
    });
    return { domain: domain.domain, httpsEnforced: domain.httpsEnforced };
  }),
);
