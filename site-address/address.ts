// The site's address as data: for the program's one stage, boomdrive-dev,
// the zone boomdrive.dev, the records GitHub's Pages documentation gives
// for an apex domain and for www, and the Pages site's custom domain
// (boomdrive-dev-serves-the-site-at-its-apex-and-each-live-stage-at-a-name-under-it).
// alchemy.run.ts declares a resource for each; site-address:test reads it
// with no network and no credential.

/** The program's one stage. */
export const stage = "boomdrive-dev";

/** Cloudflare's automatic TTL, which it writes as 1. */
export const automatic = 1;

/** A record of the zone, each DNS only: GitHub checks that it points at Pages, and proves the domain to its certificate authority over HTTP, which Cloudflare's proxy would answer in its place. */
export interface AddressRecord {
  /** The record's logical id in the program. */
  readonly id: string;
  /** The record's fully qualified name. */
  readonly name: string;
  readonly type: "A" | "AAAA" | "CNAME";
  readonly content: string;
  readonly proxied: false;
  readonly ttl: typeof automatic;
}

/** The custom domain of a repository's Pages site. */
export interface PagesDomainDeclaration {
  readonly owner: string;
  readonly repository: string;
  readonly domain: string;
  /** The records' names, which only order the domain after the records. */
  readonly names: readonly string[];
}

export interface Declaration {
  readonly stage: typeof stage;
  /** The Cloudflare zone, which the user made and the program only looks up. */
  readonly zone: string;
  readonly records: readonly AddressRecord[];
  readonly domain: PagesDomainDeclaration;
}

const zone = "boomdrive.dev";

const record = (
  id: string,
  name: string,
  type: AddressRecord["type"],
  content: string,
): AddressRecord => ({ id, name, type, content, proxied: false, ttl: automatic });

// GitHub's Pages addresses for an apex domain, and its github.io host for
// www, which Pages leads to the apex.
const records: readonly AddressRecord[] = [
  ...[108, 109, 110, 111].map((octet) =>
    record(`ApexA${octet}`, zone, "A", `185.199.${octet}.153`),
  ),
  ...[8000, 8001, 8002, 8003].map((group) =>
    record(`ApexAAAA${group}`, zone, "AAAA", `2606:50c0:${group}::153`),
  ),
  record("WwwCname", `www.${zone}`, "CNAME", "boomdrivedev.github.io"),
];

const boomdriveDev: Declaration = {
  stage,
  zone,
  records,
  domain: {
    owner: "boomdrivedev",
    repository: "boomdrive",
    domain: zone,
    names: records.map((one) => one.name),
  },
};

/** The declaration of a stage: boomdrive-dev's, and none for any other, which stops the program before it declares anything. */
export function declaration(name: string): Declaration {
  if (name !== stage) {
    throw new Error(`site-address declares the stage ${stage} alone, and knows no stage ${name}`);
  }
  return boomdriveDev;
}
