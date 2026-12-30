{ pkgs, ... }:
let
  # treefmt's rustfmt: rustup's proxy, which runs the toolchain
  # rust-toolchain.toml names, the version .prototools pins, and installs
  # its rustfmt where a host's toolchain lacks it, so treefmt and the
  # crate's format task run one rustfmt (tools-at-their-pinned-versions).
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    runtimeInputs = [ pkgs.rustup ];
    text = ''exec rustfmt "$@"'';
  };
in
{
  # A tracked file no formatter claims and no exclude names fails the check
  # (each-tracked-file-has-a-formatter): a new file type is decided in the
  # change that adds it.
  settings.on-unmatched = "fatal";

  # What no formatter owns, each with its reason
  # (each-tracked-file-has-a-formatter).
  settings.excludes = [
    # Prose: the docs, the README, and OpenSpec's Claude Code skills and
    # commands as the pinned openspec writes them; no formatter here
    # rewraps prose.
    "*.md"
    # Written by cargo and devenv in their own layouts.
    "*.lock"
    # Claude Code's project files, as devenv writes them from devenv.nix.
    ".mcp.json"
    ".claude/settings.json"
    # Lists in gitignore syntax.
    ".gitignore"
    # Empty markers that keep OpenSpec's empty directories in the tree.
    "**/.gitkeep"
    # A tool's own answers, as it printed them: the tests hold the runner
    # to carry each byte as written, so no formatter may change one.
    # jsonfmt owns every other JSON file, the tree's own.
    "crates/*/tests/fixtures/**"
    # The files the flake's modules render, as the renderer wrote them:
    # nix:test holds the renderer to each byte, so no formatter may change
    # one.
    "nix/tests/files/**"
    # The install's answers to its command line, as it gives them:
    # root:install compares each answer with its case's bytes, so no
    # formatter may change one.
    "install-cases/usage/**"
    # The family's example's answers to its command line, as it gives
    # them: examples:test compares each answer with its case's bytes, so
    # no formatter may change one.
    "examples/cases/**"
    # What boomdrive status answers from each status it reads, as it
    # gives it: status_cases compares each answer with its case's bytes,
    # so no formatter may change one.
    "crates/boomdrive/tests/status-cases/**"
    # The site's address's apply's refusals, as it gives them:
    # site-address:test compares each refusal with its case's bytes, so no
    # formatter may change one.
    "site-address/apply-cases/**"
    # boomdrive's two licenses, each license's text as its steward gives
    # it, with MadSwan LLC's copyright line in LICENSE-MIT
    # (each-tool-is-licensed-mit-or-apache-2-0;
    # each-tools-copyright-line-names-madswan-llc).
    "LICENSE-MIT"
    "LICENSE-APACHE"
    # Drawn diagrams; no formatter keeps them stable.
    "*.svg"
    # The site's components: Biome formats only an .astro file's
    # frontmatter, and only experimentally.
    "site/**/*.astro"
    # Vale's configuration and rules, and the vocabulary and terms
    # site/scripts/vocab.ts writes from the glossary
    # (the-glossary-is-the-sites-one-vocabulary).
    "site/.vale.ini"
    "site/styles/**"
    # The site's content, written by hand: yamlfmt would unwrap its folded
    # prose onto one line and respace its flow mappings.
    "site/src/content/**/*.yaml"
    # The pool's two workflows, kept as `sluice init actions` writes them:
    # yamlfmt moves the two comments that open and close the room for the
    # repository's own steps to another indentation, and sluice then reads
    # the workflow as one it does not write.
    ".github/workflows/sluice.yml"
    ".github/workflows/sluice-pr.yml"
    # Build outputs and caches.
    "target/**"
    ".devenv/**"
    ".moon/cache/**"
    "site/node_modules/**"
    "site/dist/**"
    "site/.astro/**"
    "site/.wrangler/**"
    # The site's address's packages, which git ignores and
    # site-address:install installs.
    "site-address/node_modules/**"
    # The pool's template's packages, which git ignores and
    # aws-codebuild:install installs.
    "templates/aws-codebuild/node_modules/**"
    # The recipe of the pool's images: no formatter here reads a Dockerfile.
    "templates/aws-codebuild/images/Dockerfile"
    # The design models, in Allium: Allium has no formatter;
    # models:typecheck runs its checker over each model.
    "*.allium"
    # The drawing of the structure, in LikeC4: root:lint-structure checks its
    # format with LikeC4's own formatter.
    "*.c4"
  ];

  programs.rustfmt.enable = true;
  programs.rustfmt.edition = "2021";
  programs.rustfmt.package = rustfmt;

  programs.deadnix.enable = true;
  programs.nixfmt.enable = true;
  settings.formatter.deadnix.pipeline = "nix";
  settings.formatter.deadnix.priority = 1;
  settings.formatter.nixfmt.pipeline = "nix";
  settings.formatter.nixfmt.priority = 2;

  # shellcheck lints the shell scripts, then shfmt lays them out.
  programs.shellcheck.enable = true;
  programs.shfmt.enable = true;
  programs.shfmt.indent_size = 2;
  settings.formatter.shellcheck.pipeline = "shell";
  settings.formatter.shellcheck.priority = 1;
  settings.formatter.shfmt.pipeline = "shell";
  settings.formatter.shfmt.priority = 2;

  # .prototools is TOML under a name with no extension.
  programs.taplo.enable = true;
  settings.formatter.taplo.includes = [
    ".prototools"
  ];

  # The tree's own JSON, the protocol's schema and its examples among it,
  # written by hand and read by the public. The tests compare JSON as
  # values, never as bytes, so its layout changes nothing they hold.
  programs.jsonfmt.enable = true;

  # Biome formats the site's TypeScript, JavaScript and CSS, its Worker's
  # configuration, which has comments, and the site's
  # address's TypeScript (site-address/) and the pool's template's
  # (templates/aws-codebuild/): `biome format`, not
  # `biome check`, since a lint of their code is a check of its own, not a
  # formatter's side effect. jsonfmt keeps their JSON, as it keeps the
  # tree's. Its settings are here, not in a biome.json, since treefmt-nix
  # hands Biome a generated one; the biome.json of site-address/ and of
  # templates/aws-codebuild/ holds the same for the project's own format and
  # lint tasks. Its package is the shell's,
  # which devenv.nix pins.
  programs.biome.enable = true;
  programs.biome.formatCommand = "format";
  # treefmt's `**/` needs a folder between, so each project's root has its
  # own patterns, for astro.config.mjs, wrangler.jsonc and alchemy.run.ts.
  programs.biome.includes = [
    "site/**/*.ts"
    "site/**/*.mjs"
    "site/**/*.css"
    "site/*.ts"
    "site/*.mjs"
    "site/*.css"
    "site/*.jsonc"
    "site-address/**/*.ts"
    "site-address/*.ts"
    "templates/**/*.ts"
  ];
  programs.biome.settings.formatter = {
    indentStyle = "space";
    indentWidth = 2;
    lineWidth = 100;
  };

  # clang-format lays out the launcher's menu, the tree's one Objective-C
  # file, in its default style. Its package is clang-tools, which
  # devenv.nix pins.
  programs.clang-format.enable = true;
  programs.clang-format.includes = [ "nix/packages/*.m" ];

  programs.yamlfmt.enable = true;
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };
}
