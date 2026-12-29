import { defineConfig } from "astro/config";

// Served by GitHub Pages at the root of boomdrive.dev, the custom domain that
// site-address/ declares; every internal link goes through src/lib/url.ts.
export default defineConfig({
  site: "https://boomdrive.dev",
  // devenv's state links into /nix/store; a watcher that follows it stats the
  // whole store.
  vite: { server: { watch: { ignored: ["**/.devenv/**", "**/.direnv/**"] } } },
});
