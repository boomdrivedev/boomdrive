# binary-cache Specification

## Purpose
The family's binary cache, `boomdrive` on Cachix, through which the set reaches a host as binaries. It covers the flake's `nixConfig`, the workflow that builds every package of every system on GitHub's hosted runners and pushes it at each push to `main` and each tag, the push's token, loaded from 1Password, and what a host that trusts the cache, or does not, gets (core.47; record 0020).

## Requirements

### Requirement: The flake names the family's cache

`flake.nix`'s `nixConfig` SHALL name, as its one extra substituter, `https://boomdrive.cachix.org`, and, as its one extra trusted public key, `boomdrive.cachix.org-1:vHLgmasPg2jKqkvPXWOOrYzspoGL2xxsW4fAuHBtiag=`. The README's install with nix SHALL give a host's configuration the same substituter and key, for its own nix settings.

#### Scenario: The flake's nixConfig

- **WHEN** `flake.nix` is read
- **THEN** its `nixConfig` names that substituter and that key, and no other

#### Scenario: The README's lines

- **WHEN** the README's install with nix is read
- **THEN** it names the substituter and the key `nixConfig` names

### Requirement: The workflow builds and pushes every package of every system

The workflow `cache` SHALL run when the workflow `publish` calls it with a release's tag, building that tag, and by hand, and on no push. For each system the flake gives, a job on GitHub's hosted runner of that system SHALL build every package the flake gives for it, the runner's among them, and push their store paths and runtime closures to the cache. A job whose build fails SHALL push nothing. Its one other job SHALL be the boot, `boot (aarch64-linux)`, which pushes nothing (booted-system).

#### Scenario: Each system has its job

- **WHEN** the workflow is read beside the flake's packages
- **THEN** its jobs are `build` and `boot` alone, and `build` has one job for each system the flake gives, `x86_64-linux` on `ubuntu-24.04`, `aarch64-linux` on `ubuntu-24.04-arm`, and `aarch64-darwin` on `macos-15`, and none for another

#### Scenario: The runner is pushed with its tools

- **WHEN** a commit lands on `main` and timber's publish names a release of it
- **THEN** the workflow runs once, called with the release's tag, and each system's job builds `boomdrive`, `boomdrive-launcher`, `boomdrive-claude-plugins`, `flume`, `sluice`, `herdr`, `rex`, `ghostty`, `worktrunk`, `timber`, `millpond`, `boom`, `boom-claude-plugin`, `headwater`, `headwater-boomdrive-plugin`, `rollway`, `rollway-boomdrive-plugin`, `secretspec`, `herdr-plugins` and the three herdr plugins of the tag, and pushes them to the cache

#### Scenario: A package that does not build

- **WHEN** one package of a system fails to build
- **THEN** that system's job fails and pushes nothing, and the other systems' jobs push theirs

#### Scenario: A branch's push

- **WHEN** a branch is pushed, `main` among them
- **THEN** the workflow does not run of its own accord

#### Scenario: A tag's push

- **WHEN** the nix project's test reads the workflow's triggers
- **THEN** they are `workflow_call`, with one required string input `tag`, and `workflow_dispatch`, and no `push`, and each job checks out the given tag, or the dispatched ref where none is given

### Requirement: The push's token is the workflow's alone

The workflow SHALL read the cache's auth token only from 1Password, through a service account whose token is the secret `OP_SERVICE_ACCOUNT_TOKEN` of the repository's environment `cachix`, which admits `main` and tags `v*` alone. Each system's build job SHALL fail before it builds, naming what is missing, where either token is empty. No other job SHALL read either token. No file of the tree, option, store path or log SHALL hold either token.

#### Scenario: No service account token

- **WHEN** the workflow runs and the environment gives no `OP_SERVICE_ACCOUNT_TOKEN`
- **THEN** each system's build job fails before it builds, naming `OP_SERVICE_ACCOUNT_TOKEN`, and the boot, which reads no token, runs as it would

#### Scenario: No token

- **WHEN** the workflow runs and the `CACHIX_AUTH_TOKEN` it loads from 1Password is empty
- **THEN** each system's build job fails before it builds, naming `CACHIX_AUTH_TOKEN`, and the boot, which reads no token, runs as it would

### Requirement: A host substitutes the set, or builds the same paths

The modules' default packages SHALL be the flake's own, made with its locked nixpkgs whatever the host's `pkgs`, so they are the store paths the cache holds: the runner's, each tool's module's, and those of the modules' own options, the herdr plugins among them. A host whose nix trusts the cache SHALL substitute them, and one that does not SHALL build the same paths from the source the lock names. The modules SHALL add no substituter or key to a host's nix settings.

#### Scenario: A host's own nixpkgs

- **WHEN** a module is enabled, with crew turned on, in a system whose `pkgs` carries an overlay of the host's own
- **THEN** the system profile holds the flake's own `boomdrive`, `flume`, `sluice`, `crew`, `herdr`, `rex`, `ghostty`, `portless`, `worktrunk`, `timber`, `millpond`, `boomdrive-launcher`, `pendingyou`, `plannotator` and `plannotator-tui`, the store paths the flake gives, and the plugins it links are the flake's own `timber-herdr-plugin`, `pendingyou-herdr-plugin` and `plannotator-herdr-plugin` beside Flume's and sluice's

#### Scenario: The host's trust

- **WHEN** a module is enabled
- **THEN** the system's nix substituters and trusted public keys name nothing of the cache's

### Requirement: The x86_64-linux job has room for the set

Before Nix is installed, the workflow's `x86_64-linux` job SHALL remove from its hosted runner the preinstalled trees that no package's build uses and dpkg does not own, the Android SDK, .NET, GHC, Swift, Rust's own and the tool cache among them, so the store and the builds have room for the set, and SHALL say the free space of `/` before and after. No other system's job SHALL remove anything.

#### Scenario: The x86_64-linux job has room

- **WHEN** the workflow is read
- **THEN** its first step, run only where the system is `x86_64-linux`, removes `/usr/local/lib/android`, `/usr/share/dotnet`, `/opt/ghc`, `/usr/local/.ghcup`, `/usr/share/swift`, `~/.cargo`, `~/.rustup` and `/opt/hostedtoolcache` and says the free space of `/` before and after, before Nix is installed, and no other step has a condition

### Requirement: The set's launcher is the flake's own

The launcher the modules install SHALL be the flake's own `boomdrive-launcher`, whatever the host's `pkgs`, so its compiled menu is the flake's own launcher's path, which the cache holds. A launcher a host makes by the override of the flake's own SHALL be made with the flake's locked nixpkgs.

#### Scenario: The set's launcher

- **WHEN** a module is enabled, with the set's switch on, in a system whose `pkgs` carries an overlay of the host's own
- **THEN** the installed launcher is the flake's own `boomdrive-launcher`, with the one entry `Default stream`, and on nix-darwin its compiled menu is the flake's own launcher's

### Requirement: A caller passes the service account's token

The workflow's `workflow_call` SHALL declare `OP_SERVICE_ACCOUNT_TOKEN` as its one secret, with `required: true`, since a called workflow gets no secret that its caller does not pass, an environment's among them. Each system's build job SHALL name the environment `cachix` and take the token's value from it, whether the workflow is called or run by hand. A caller that does not pass the token SHALL fail before any job runs.

#### Scenario: The token is the call's one secret

- **WHEN** the nix project's test reads the workflow's `workflow_call`
- **THEN** its keys are `inputs` and `secrets`, its secrets are `OP_SERVICE_ACCOUNT_TOKEN` alone, with `required: true`, and the job `build` names `environment: cachix`

#### Scenario: A caller that passes no service account token

- **WHEN** a workflow calls `cache` and passes no `OP_SERVICE_ACCOUNT_TOKEN`
- **THEN** actionlint fails the caller in the gate, and GitHub refuses the call before any job of `cache` runs

### Requirement: The flake lists each system's store paths

The flake's `lib.setLists` SHALL give, for each system that the flake gives, one text of the paths that timber's `nix_cache` target makes of every package that the flake gives for that system, as timber's spec `nix-cache-target` states a list's paths: each path once, sorted, one to a line, each line ended by a newline (`a-nix-closure-is-one-artifact-naming-its-roots`; `the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).

#### Scenario: Each system's list

- **WHEN** the nix project's test evaluates `lib.setLists` of the flake called with a `self` that names a commit
- **THEN** its names are the flake's three systems, and each system's text is `nix/set-list.nix`'s list of that system's packages, sorted, one to a line and ended by a newline, each line a path of an output of a package, `default` adding no line beside Flume's, and its runner's line is that system's `boomdrive` of that `self`'s tree, the line that a `self` that names another commit over the same source also gives

#### Scenario: A package of several default outputs

- **WHEN** the nix project's test makes the list of a package of nixpkgs' stdenv whose outputs are `bin`, `out`, `man` and `dev`, of which the stdenv names `bin` and `man` to install
- **THEN** the list names the paths of `bin` and of `man`, and no path of another output

#### Scenario: A package that names one output, and one that names none

- **WHEN** the nix project's test makes the list of that package's `dev`, and the list of a bare derivation of the outputs `lib` and `out`
- **THEN** the first names the path of `dev` alone, and the second the path of `out` alone

### Requirement: A tree with no commit has no list

The evaluation of each system's text of `lib.setLists` SHALL fail where the flake's `self` names no commit, as for a tree that holds uncommitted changes. A list belongs to a commit, which can become a version that the cache builds, and `nix:set-lists` keys its lists on the commit, so no list of uncommitted files is kept under a commit that does not hold them (`a-gate-check-fails-what-it-cannot-read`).

#### Scenario: No commit

- **WHEN** the nix project's test evaluates `lib.setLists.x86_64-linux` of the flake called with a `self` that names no commit
- **THEN** the evaluation fails, and `lib.setLists.x86_64-linux` of the same flake called with a `self` that names a commit evaluates
