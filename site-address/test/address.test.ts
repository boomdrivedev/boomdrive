// The site-address spec's scenarios on the declaration: "The records", "A
// stage the program does not know" and "The domain waits on the records".
import { describe, expect, test } from "bun:test";
import { declaration, stage } from "../address.ts";

describe("the declaration of boomdrive-dev", () => {
  test("The records: the nine records GitHub's Pages documentation gives, each DNS only, and no other", () => {
    const declared = declaration("boomdrive-dev");
    expect(declared.zone).toBe("boomdrive.dev");
    const records = declared.records.map(({ name, type, content, proxied, ttl }) => ({
      name,
      type,
      content,
      proxied,
      ttl,
    }));
    const dnsOnly = { proxied: false, ttl: 1 } as const;
    expect(records).toEqual([
      { name: "boomdrive.dev", type: "A", content: "185.199.108.153", ...dnsOnly },
      { name: "boomdrive.dev", type: "A", content: "185.199.109.153", ...dnsOnly },
      { name: "boomdrive.dev", type: "A", content: "185.199.110.153", ...dnsOnly },
      { name: "boomdrive.dev", type: "A", content: "185.199.111.153", ...dnsOnly },
      { name: "boomdrive.dev", type: "AAAA", content: "2606:50c0:8000::153", ...dnsOnly },
      { name: "boomdrive.dev", type: "AAAA", content: "2606:50c0:8001::153", ...dnsOnly },
      { name: "boomdrive.dev", type: "AAAA", content: "2606:50c0:8002::153", ...dnsOnly },
      { name: "boomdrive.dev", type: "AAAA", content: "2606:50c0:8003::153", ...dnsOnly },
      { name: "www.boomdrive.dev", type: "CNAME", content: "boomdrivedev.github.io", ...dnsOnly },
    ]);
    // Each record is a resource of its own, so each has an id of its own.
    expect(new Set(declared.records.map((one) => one.id)).size).toBe(9);
  });

  test("The domain waits on the records: the domain names boomdrivedev/boomdrive and boomdrive.dev, and takes the records' names", () => {
    const declared = declaration("boomdrive-dev");
    expect(declared.domain).toEqual({
      owner: "boomdrivedev",
      repository: "boomdrive",
      domain: "boomdrive.dev",
      names: declared.records.map((one) => one.name),
    });
  });
});

// A stage the program does not know: one property, over stage names a
// seeded generator makes, of the words every other stage stops with
// (a-rule-over-every-input-is-one-property-test).
test("A stage the program does not know: any stage but boomdrive-dev stops with words that name it and boomdrive-dev", () => {
  let seed = 0x5eed;
  const next = () => {
    seed = (seed * 1103515245 + 12345) % 2 ** 31;
    return seed;
  };
  const alphabet = "abcdefghijklmnopqrstuvwxyz0123456789-_.";
  const named = (): string =>
    Array.from({ length: next() % 24 }, () => alphabet[next() % alphabet.length]).join("");
  const stages = [
    "",
    "staging",
    "production",
    "Boomdrive-dev",
    "boomdrive-dev ",
    "boomdrive-devs",
    ...Array.from({ length: 200 }, named),
  ].filter((one) => one !== stage);
  for (const other of stages) {
    expect(() => declaration(other)).toThrow(
      `site-address declares the stage boomdrive-dev alone, and knows no stage ${other}`,
    );
  }
});
