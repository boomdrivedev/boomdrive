{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # proto from its own release build, since nixpkgs trails it. Linux takes the
  # static musl build, so no loader needs patching.
  proto =
    let
      version = "0.63.1";
      system = pkgs.stdenv.hostPlatform.system;
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${system} or (throw "proto ${version}: no release build for ${system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  # In the git common dir, so every worktree shares it.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  # proto puts ~/.bun/bin, the user's own global tools, before the pinned ones
  # once .prototools names bun, so it is dropped again.
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | ${pkgs.gawk}/bin/awk -v RS=: -v ORS=: -v off="$HOME/.bun/bin" '$0 != off' | ${pkgs.gnused}/bin/sed 's/:$//')"
    export PATH
  '';

  # Each version below is asserted of the package where it goes on PATH, so it
  # is bumped with the lock. These are nixpkgs' builds, pinned by devenv.lock.
  gitVersion = "2.55.0";

  ghVersion = "2.100.0";

  recutilsVersion = "1.9";

  nixVersion = "2.34.8";
  nixfmtVersion = "1.5.0";
  statixVersion = "0.5.8-unstable-2026-07-17";
  deadnixVersion = "1.3.2";
  actionlintVersion = "1.7.12";

  nextestVersion = "0.9.143";

  cargoDenyVersion = "0.20.2";

  # The workflow pages takes the same bun and Node.js, and .prototools gives the
  # pool the same bun, which site:test holds.
  bunVersion = "1.4.2";
  nodeVersion = "24.20.0";
  biomeVersion = "2.5.13";

  # The checkers of templates/aws-codebuild.
  cfnLintVersion = "1.43.3";
  cfnNagVersion = "0.8.10";

  flockVersion = "0.4.0";

  clangFormatVersion = "21.1.8";

  # From its own release, since nixpkgs trails it. Bump the version and the
  # four hashes from the release's checksums file.
  valeVersion = "3.24.0";
  valeAssets = {
    aarch64-darwin = {
      os = "macOS_arm64";
      sha256 = "87b513f26499f6657c15cf7175ba5b058a7c1ff2bb2d4e07265db2dd43451e44";
    };
    x86_64-darwin = {
      os = "macOS_64-bit";
      sha256 = "eeb39e86f1daac27cc2a77fef3af1824d50559bdc22329fb25fb921c80c79472";
    };
    aarch64-linux = {
      os = "Linux_arm64";
      sha256 = "104cbd349279e50c4cb40adb70adf345d93cc4a3a0191f9e68bdccb97086b582";
    };
    x86_64-linux = {
      os = "Linux_64-bit";
      sha256 = "867534ddb678abca7f214bc4706ead0922bd5252ffe8035fc227013f66c8b214";
    };
  };
  vale =
    let
      system = pkgs.stdenv.hostPlatform.system;
      asset = valeAssets.${system} or (throw "vale ${valeVersion}: no release build for ${system}");
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "vale";
      version = valeVersion;
      src = pkgs.fetchurl {
        url = "https://github.com/errata-ai/vale/releases/download/v${valeVersion}/vale_${valeVersion}_${asset.os}.tar.gz";
        inherit (asset) sha256;
      };
      sourceRoot = ".";
      installPhase = ''
        runHook preInstall
        install -Dm755 vale $out/bin/vale
        runHook postInstall
      '';
    };

  # macOS's /bin/sh, which reads the scripts a Mac runs. nixpkgs carries no
  # bash 3. bison makes the parser again, since the release's y.tab.c predates
  # its patches, and the C, of 2006, needs C89 and today's errors let pass.
  macShVersion = "3.2.57";
  macSh = pkgs.stdenv.mkDerivation {
    pname = "bash";
    version = macShVersion;
    src = pkgs.fetchurl {
      url = "mirror://gnu/bash/bash-${macShVersion}.tar.gz";
      hash = "sha256-P6na+F6/NQaPCQzlEoPd7rPHXrW8cLGkp8sFhov+BqQ=";
    };
    nativeBuildInputs = [ pkgs.bison ];
    configureFlags = [
      "--without-bash-malloc"
      "--disable-nls"
    ];
    env = {
      YACC = "bison -y";
      NIX_CFLAGS_COMPILE = lib.concatStringsSep " " [
        "-std=gnu89"
        "-fcommon"
        "-Wno-implicit-function-declaration"
        "-Wno-implicit-int"
        "-Wno-int-conversion"
        "-Wno-incompatible-pointer-types"
      ];
    };
    hardeningDisable = [ "format" ];
    meta.mainProgram = "bash";
  };

  # Fetched by this shell, since the gate's sandbox has no network.
  flakeInputs = import ./nix/inputs.nix { };

  # The flake's nixpkgs' builds, pinned by flake.lock.
  gitCliffVersion = "2.14.2";
  jqVersion = "1.8.2";
  flakePkgs = flakeInputs.inputs.nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};

  # treefmt runs this taplo, shellcheck and shfmt too, so the root's format and
  # each project's checks agree.
  taploVersion = "0.10.0";
  taplo =
    assert flakePkgs.taplo.version == taploVersion;
    flakePkgs.taplo;

  shellcheckVersion = "0.11.0";
  shellcheck =
    assert pkgs.shellcheck.version == shellcheckVersion;
    pkgs.shellcheck;
  shfmtVersion = "3.14.1";
  shfmt =
    assert pkgs.shfmt.version == shfmtVersion;
    pkgs.shfmt;

  # The flake's outputs, called with the lock's inputs as nix/tests calls them.
  setOutputs =
    let
      outputs = (import ./flake.nix).outputs (flakeInputs.inputs // { inherit self; });
      self = outputs // {
        outPath = toString ./.;
        inherit (flakeInputs) inputs;
        inherit outputs;
        _type = "flake";
      };
    in
    outputs;

  set = setOutputs.packages.${pkgs.stdenv.hostPlatform.system};

  # The tests' programs over the set's Flume's own code, compiled from the
  # source flake.lock locks Flume at (nix/flume-programs.nix).
  flumePrograms = import ./nix/flume-programs.nix {
    inherit (flakeInputs.inputs.flume.packages.${pkgs.stdenv.hostPlatform.system}) flume;
  };

  # flume's function at the flake's flume tag, which fetches bun.lock's packages
  # here, so that the gate installs them with no network.
  sitePackages = import "${flakeInputs.inputs.flume}/site/packages.nix" {
    inherit pkgs lib;
    lock = ./site/bun.lock;
    manifest = ./site/package.json;
  };

  siteAddressPackages = import "${flakeInputs.inputs.flume}/site/packages.nix" {
    inherit pkgs lib;
    lock = ./site-address/bun.lock;
    manifest = ./site-address/package.json;
  };

  awsCodebuildPackages = import "${flakeInputs.inputs.flume}/site/packages.nix" {
    inherit pkgs lib;
    lock = ./templates/aws-codebuild/bun.lock;
    manifest = ./templates/aws-codebuild/package.json;
  };

  # Bump the version, then each hash from the mismatch the build reports.
  openspecVersion = "1.14.3";
  openspec = pkgs.openspec.overrideAttrs (
    finalAttrs: _: {
      version = openspecVersion;
      src = pkgs.fetchFromGitHub {
        owner = "Fission-AI";
        repo = "OpenSpec";
        tag = "v${finalAttrs.version}";
        hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
      };
      pnpmDeps = pkgs.fetchPnpmDeps {
        inherit (finalAttrs) pname version src;
        pnpm = pkgs.pnpm_10;
        fetcherVersion = 3;
        hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
      };
    }
  );

  # devenv's own script that makes the files it declares.
  writeFiles = ''
    cd ${lib.escapeShellArg config.devenv.root} || exit
    ${config.tasks."devenv:files".exec}
  '';

  # From its own release, since nixpkgs holds none. Bump the version and the
  # four hashes from the release's assets' digests.
  alliumVersion = "3.7.2";
  alliumAssets = {
    aarch64-darwin = {
      target = "aarch64-apple-darwin";
      sha256 = "3de3acfbc7874d92c63ce4fbb92ff4333348743471b885ed15318e9401f6fc36";
    };
    x86_64-darwin = {
      target = "x86_64-apple-darwin";
      sha256 = "15bf4e8e46fb76634572a03b90b9ccb7c53bb3a05db8cbd5080634c783911393";
    };
    aarch64-linux = {
      target = "aarch64-unknown-linux-gnu";
      sha256 = "6a21afc1347bfcdb82e566ddf696e1e0b5aa56fe4acbc3428bd29f33c00a2465";
    };
    x86_64-linux = {
      target = "x86_64-unknown-linux-gnu";
      sha256 = "f299548d8401a761ea5059abd202d1918da4c4ec445dc6c62db287755bf961da";
    };
  };
  alliumAsset = alliumAssets.${pkgs.stdenv.hostPlatform.system};
  allium = pkgs.stdenvNoCC.mkDerivation {
    pname = "allium";
    version = alliumVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/juxt/allium-tools/releases/download/v${alliumVersion}/allium-${alliumAsset.target}.tar.gz";
      inherit (alliumAsset) sha256;
    };
    sourceRoot = ".";
    installPhase = "install -Dm755 allium $out/bin/allium";
  };
in
{
  # LikeC4 and its viewer, which each repository with a drawing imports too.
  imports = [ ./nix/devenv/structure.nix ];

  packages = [
    allium
    (
      assert pkgs.git.version == gitVersion;
      pkgs.git
    )
    (
      assert pkgs.gh.version == ghVersion;
      pkgs.gh
    )
    (
      assert pkgs.recutils.version == recutilsVersion;
      pkgs.recutils
    )
    (
      assert pkgs.nix.version == nixVersion;
      pkgs.nix
    )
    (
      assert pkgs.nixfmt.version == nixfmtVersion;
      pkgs.nixfmt
    )
    (
      assert pkgs.statix.version == statixVersion;
      pkgs.statix
    )
    (
      assert pkgs.deadnix.version == deadnixVersion;
      pkgs.deadnix
    )
    (
      assert pkgs.actionlint.version == actionlintVersion;
      pkgs.actionlint
    )
    (
      assert pkgs.cargo-nextest.version == nextestVersion;
      pkgs.cargo-nextest
    )
    (
      assert pkgs.cargo-deny.version == cargoDenyVersion;
      pkgs.cargo-deny
    )
    (
      assert pkgs.bun.version == bunVersion;
      pkgs.bun
    )
    (
      assert pkgs.nodejs_24.version == nodeVersion;
      pkgs.nodejs_24
    )
    (
      assert pkgs.biome.version == biomeVersion;
      pkgs.biome
    )
    (
      assert pkgs.python3Packages.cfn-lint.version == cfnLintVersion;
      pkgs.python3Packages.cfn-lint
    )
    (
      assert pkgs.cfn-nag.version == cfnNagVersion;
      pkgs.cfn-nag
    )
    (
      assert pkgs.flock.version == flockVersion;
      pkgs.flock
    )
    (
      assert pkgs.clang-tools.version == clangFormatVersion;
      pkgs.clang-tools
    )
    vale
    (
      assert flakePkgs.git-cliff.version == gitCliffVersion;
      flakePkgs.git-cliff
    )
    (
      assert flakePkgs.jq.version == jqVersion;
      flakePkgs.jq
    )
    taplo
    shellcheck
    shfmt
    proto
    openspec
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
  ];

  # moon's maker has a new name, and the plugins of moon and proto come from
  # there. Remove each line once the version pinned asks titon by itself: moon's
  # in .prototools, proto's above.
  env.MOON_BUILTIN_REGISTRY_NAMESPACE = "titon";
  env.PROTO_BUILTIN_REGISTRY_NAMESPACE = "titon";

  env.BOOMDRIVE_FLAKE_INPUTS = builtins.toJSON flakeInputs.paths;

  env.BOOMDRIVE_SITE_PACKAGES = "${sitePackages}";

  env.BOOMDRIVE_SITE_ADDRESS_PACKAGES = "${siteAddressPackages}";

  env.BOOMDRIVE_AWS_CODEBUILD_PACKAGES = "${awsCodebuildPackages}";

  # site-address/scripts/apply.sh refuses to run without it.
  env.ALCHEMY_TELEMETRY_DISABLED = "1";

  # To take a new skill, move the tag of devenv.yaml's input `crew` and run
  # `devenv update crew`.
  env.BOOMDRIVE_CREW_SKILL = "${inputs.crew}/plugin/skills/setting-up-crew/SKILL.md";

  # By path and on no PATH, so `sluice exec` here runs the host's sluice.
  env.BOOMDRIVE_SET_FLUME = lib.getExe set.flume;
  env.BOOMDRIVE_SET_SLUICE = lib.getExe set.sluice;

  # The set's other tools that read an account's host.toml, and the set's
  # Flume's own write of one with no cloud (nix/flume-programs.nix), given
  # the same way to the runner's test that each tool reads the file its
  # set's Flume writes (crates/boomdrive/tests/host_toml.rs).
  env.BOOMDRIVE_SET_BOOM = lib.getExe set.boom;
  env.BOOMDRIVE_SET_HEADWATER = lib.getExe set.headwater;
  env.BOOMDRIVE_SET_MILLPOND = lib.getExe set.millpond;
  env.BOOMDRIVE_SET_ROLLWAY = lib.getExe set.rollway;
  env.BOOMDRIVE_SET_TIMBER = lib.getExe set.timber;
  env.BOOMDRIVE_SET_FLUME_ATTACH = "${flumePrograms}/bin/flume-attach";

  # The set's Flume's own reader of Boom's answers, for the test that it
  # reads what the set's Boom prints (crates/boomdrive-answers/tests/set.rs).
  env.BOOMDRIVE_SET_FLUME_READS_BOOM = "${flumePrograms}/bin/flume-reads-boom";

  env.BOOMDRIVE_MAC_SH = lib.getExe macSh;
  cachix.pull = [ "boomdrive" ];

  claude.code = {
    enable = true;
    # Named, since a list of the repository's own replaces devenv's default.
    mcpServers."mcp.devenv.sh" = {
      type = "http";
      url = "https://mcp.devenv.sh";
    };
    mcpServers.astro-docs = {
      type = "http";
      url = "https://mcp.docs.astro.build/mcp";
    };
  };
  # Copies: Claude Code watches the store through a link.
  files.${config.claude.code.settingsPath} = {
    json.enabledMcpjsonServers = lib.attrNames config.claude.code.mcpServers;
    copyMode = "copy";
  };
  files.".mcp.json".copyMode = "copy";

  enterShell = ''
    # A place's readiness sources this script and runs no task, so devenv's
    # files are made here too.
    if ! (${writeFiles}) >/dev/null; then
      echo "devenv.nix: Claude Code's files were not written in ${config.devenv.root}" >&2
    fi
    # Every worktree shares moon's archives. The rest of .moon/cache records the
    # checkout's own paths.
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH, so no moon of the user's
      # runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # A sluice run's share of the host's cores.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      NEXTEST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS NEXTEST_TEST_THREADS
    fi
    # Only activates: sluice sources this where nothing may be installed.
    ${activate}
  '';

  # A task and not enterShell, so a check run that sources the shell installs
  # nothing. rustup goes first, since proto's install of Rust leaves out the
  # components that rust-toolchain.toml names.
  tasks."boomdrive:proto:install" = {
    exec = ''
      cd "$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      ${pkgs.rustup}/bin/rustup toolchain install
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [
      "devenv:enterShell"
      "devenv:treefmt:run"
    ];
  };

  scripts.release-preview = {
    description = "The notes since the newest tag, git-cliff's under cliff.toml, headed Unreleased: timber's publish names the version";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      exec git-cliff --unreleased
    '';
  };

  scripts.vocab = {
    description = "The glossary into Vale's vocabulary and terms: moon run site:vocab";
    exec = ''
      cd "$DEVENV_ROOT/site"
      exec moon run site:vocab "$@"
    '';
  };
  # The writers' own check, and no task of the gate's.
  scripts.prose = {
    description = "Vale over the site's words, after vocab: the writers' own, no task of the gate's";
    exec = ''
      cd "$DEVENV_ROOT/site"
      moon run site:vocab && exec vale src/content "$@"
    '';
  };
  scripts.site-check = {
    description = "The site's checks: its type check, build and tests, then Vale over its words";
    exec = ''
      cd "$DEVENV_ROOT/site"
      moon run site:check site:build site:test "$@" && exec prose
    '';
  };
  scripts.site-dev = {
    description = "The site on localhost, drafts included";
    exec = ''
      cd "$DEVENV_ROOT/site"
      moon run site:install
      exec bun run dev "$@"
    '';
  };
  # Run as `sluice exec <branch> -- site-serve`, which holds the port. The dev
  # server stays up once the command exits, until `sluice release`.
  scripts.site-serve = {
    description = "The place's own site on its web port, for a preview";
    exec = ''
      if [ -z "''${SLUICE_PORT_WEB:-}" ]; then
        echo "site-serve: SLUICE_PORT_WEB is unset; run it as \`sluice exec <branch> -- site-serve\`" >&2
        exit 1
      fi
      mkdir -p "$DEVENV_STATE"
      echo "$SLUICE_PORT_WEB" >"$DEVENV_STATE/site-port"
      devenv up -d site || exit 1
      for _ in $(seq 120); do
        if (exec 3<>"/dev/tcp/127.0.0.1/$SLUICE_PORT_WEB") 2>/dev/null; then
          echo "http://127.0.0.1:$SLUICE_PORT_WEB/"
          exit 0
        fi
        sleep 0.5
      done
      echo "site-serve: nothing answered on port $SLUICE_PORT_WEB after a minute" >&2
      exit 1
    '';
  };
  # A port file that a reboot left behind is done once nothing answers.
  scripts.site-stop = {
    description = "Stops the site site-serve served";
    exec = ''
      [ -f "$DEVENV_STATE/site-port" ] || exit 0
      port="$(cat "$DEVENV_STATE/site-port")"
      rm -f "$DEVENV_STATE/site-port"
      devenv processes down 2>/dev/null ||
        ! (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null
    '';
  };

  processes.site.exec = ''
    cd "$DEVENV_ROOT/site"
    exec bun run dev --host 127.0.0.1 --port "$(cat "$DEVENV_STATE/site-port")"
  '';

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    projectRootFile = "devenv.nix";
    programs.taplo.package = taplo;
    programs.shellcheck.package = shellcheck;
    programs.shfmt.package = shfmt;
  };
}
