// What the tests of images.ts and its try share: a made-up release of each tool.
import { createHash } from "node:crypto";
import { archiveOf, SYSTEMS, type System, TOOLS, type Tool } from "../images.ts";

export const systems = Object.keys(SYSTEMS) as System[];
export const VERSIONS: { readonly [tool in Tool]: string } = { sluice: "1.2.3", timber: "4.5.6" };

export const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

/** Where a tool's release has a file. */
export const addressOf = (tool: Tool, file: string) =>
  `https://github.com/boomdrivedev/${tool}/releases/download/v${VERSIONS[tool]}/${file}`;

export interface Release {
  /** Each file of the two releases, by its address. */
  readonly files: Map<string, Uint8Array>;
  /** The text of a file of programs that names them. */
  readonly programs: string;
}

/** A release of each tool, whose archives `make` gives. */
export const release = (make: (tool: Tool, system: System) => Uint8Array): Release => {
  const files = new Map<string, Uint8Array>();
  const programs: { [tool: string]: { version: string; sha256: { [system: string]: string } } } =
    {};
  for (const tool of TOOLS) {
    const digests: { [system: string]: string } = {};
    for (const system of systems) {
      const bytes = make(tool, system);
      files.set(addressOf(tool, archiveOf(tool, system)), bytes);
      digests[system] = sha256(bytes);
    }
    files.set(addressOf(tool, "timber-proof.json"), Buffer.from(`{"of":"${tool}"}`));
    programs[tool] = { version: VERSIONS[tool], sha256: digests };
  }
  return { files, programs: JSON.stringify(programs) };
};
