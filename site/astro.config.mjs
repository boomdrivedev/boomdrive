import { defineConfig } from "astro/config";

// Served at the root of boomdrive.dev by the site's own Worker
// (wrangler.jsonc); every internal link goes through src/lib/url.ts.
export default defineConfig({
  site: "https://boomdrive.dev",
  // devenv's state links into /nix/store; a watcher that follows it stats the
  // whole store.
  vite: { server: { watch: { ignored: ["**/.devenv/**", "**/.direnv/**"] } } },
});
