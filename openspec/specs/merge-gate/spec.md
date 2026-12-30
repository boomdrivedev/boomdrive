# merge-gate Specification

## Purpose
The gate sluice holds each candidate to as it lands on `main` or into a bolt: which tasks each branch of boomdrive's `.config/sluice.toml` requires, and which tasks carry the moon tag `check-static`, so the static and fast layers run in every gate and no slow tier runs in any. The person, 2026-12-18: "Agents shouldn't be running by hand. They need to be part of the merge sluice gate and then they could run by hand using `sluice exec`". The user, 2026-12-03: "we do not want the slow tests running anywhere."

## Requirements

### Requirement: Every branch's gate requires the layers and the flake's lists, and a version's files together or not at all

boomdrive's `.config/sluice.toml` SHALL require `#check-static`, `#check-fast`, `#check-openspec` and `nix:set-lists` of every branch it names (the person, 2026-12-18). Beside them it SHALL require all five tasks that make a version's files, or none, and nothing else. Each branch SHALL require the same. A branch that requires none makes no version (`a-version-holds-every-file-built-for-its-own-merge`).

#### Scenario: boomdrive's policy

- **WHEN** the boomdrive crate's rules test reads `.config/sluice.toml`
- **THEN** `[branches."bolt/*"]` and `[branches.main]`, and each other branch it names, require those four checks and either all of `root:release-install`, `nix:release-versions`, `aws-codebuild:release-pool`, `aws-codebuild:release-run-machine` and `site:archive` or none of them, the same on each branch, and nothing else

#### Scenario: One file's task alone

- **WHEN** the rules test reads a copy of the policy whose branches require one of the five tasks, `root:release-install` or `site:archive` among them, beside the four checks, and none of the other four tasks
- **THEN** it fails, naming the branch

### Requirement: The pool runs the checks that make a version's files, and the hosts run every other

`[pools.forge]`, sluice's one pool, on GitHub, SHALL name the setup `nix` and then `proto`, since `versions.json` reads the versions of ghostty, secretspec and rex from the flake, and no pin of `.prototools` gives them (`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names`). Each task that makes a version's file, the flake's two, the template's two and `site:archive`, SHALL run in the pool alone, and every other check on the hosts alone.

#### Scenario: Where each check runs

- **WHEN** the boomdrive crate's rules test reads `.config/sluice.toml`
- **THEN** it names one pool, `forge`, whose workflow is `.github/workflows/sluice.yml`, whose one system is `linux-x64` and whose setup is `["nix", "proto"]`, `[place]` gives `forge` for the five tasks that make a version's files and `hosts` for each other check, and each branch's checks are of `macos-arm64` but for those five, which its `systems_for` puts on `linux-x64`

### Requirement: The static tasks are each project's format, lint and type check

The tasks tagged `check-static` SHALL be each crate's `format` and `lint`; `policies`', `examples`', `site-address`'s and `nix`'s `format`, `lint` and `typecheck`; `aws-codebuild`'s `format`, `lint`, `typecheck`, `templates`, `security`, `size` and `workflow`; `root:format`, `root:licenses`, `root:commits`, `root:workflow` and `root:lint-structure`; `site:check` and `site:workflow`; `models:typecheck`; and `boomdrive:count`, and no other.

#### Scenario: A crate's lint is its type check

- **WHEN** the boomdrive crate's rules test reads each crate's `moon.yml`
- **THEN** its `lint` runs Clippy over every target and every feature, with each warning an error, and no task of it runs `cargo check` (`one-task-per-check`)

#### Scenario: The static tasks

- **WHEN** the `moon.yml` of each project `.moon/workspace.yml` lists is read
- **THEN** the tasks tagged `check-static` are exactly the ones this requirement names, each but `boomdrive:count` and `root:lint-structure` also tagged `check-fast`, and no task among them but `boomdrive:count` runs a test or a build

#### Scenario: The gate holds the commits to the convention

- **WHEN** the root project's `moon.yml` is read
- **THEN** `root:commits` is tagged `check-static` and `check-fast`, so every branch's gate runs it for each candidate, and a candidate that holds a commit `Add a feature` since the newest release tag fails it (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`)

#### Scenario: The library's static tasks

- **WHEN** the boomdrive crate's rules test reads `policies/moon.yml`
- **THEN** `policies:format`, `policies:lint` and `policies:typecheck` are tagged `check-static` and `check-fast`, and `policies:test` is tagged `check-fast` alone

#### Scenario: The example's static tasks

- **WHEN** the boomdrive crate's rules test reads `examples/moon.yml`
- **THEN** `examples:format`, `examples:lint` and `examples:typecheck` are tagged `check-static` and `check-fast`, and `examples:test`, which signs nothing, is tagged `check-fast` alone

#### Scenario: The template's static tasks

- **WHEN** the boomdrive crate's rules test reads `templates/aws-codebuild/moon.yml`
- **THEN** `aws-codebuild:format`, `aws-codebuild:lint`, `aws-codebuild:typecheck`, `aws-codebuild:templates`, `aws-codebuild:security`, `aws-codebuild:size` and `aws-codebuild:workflow` are tagged `check-static` and `check-fast`, and `aws-codebuild:test` is tagged `check-fast` alone

### Requirement: The gate runs the count of a crew part's passes

`boomdrive:count` SHALL run `crates/boomdrive/tests/parts.rs` alone, the count of a crew part's passes on tokio's paused clock, so each landing runs it (`a-host-fetches-only-for-an-act-even-under-load`). It SHALL be tagged `check-static` alone, since `boomdrive:test`, tagged `check-fast`, runs every test of the crate, the count's among them (`one-task-per-check`).

#### Scenario: The count

- **WHEN** `crates/boomdrive/moon.yml` is read
- **THEN** `boomdrive:count` runs `cargo nextest run -p boomdrive --test parts`, tagged `check-static` alone, and `boomdrive:test` runs `cargo nextest run -p boomdrive`, the whole suite

### Requirement: One static task checks the drawing of the structure

`root:lint-structure` SHALL check the drawing under `structure/` with LikeC4, at the one version that `nix/packages/likec4/` pins: that it is valid with no warning, and that it is formatted. It SHALL fail where `structure/` is missing or holds no drawing. It SHALL be tagged `check-static` alone (`a-drives-structure-is-c4-files-that-boomdrive-draws-itself@c802e804dbbf`).

#### Scenario: An arrow to a box that isn't there

- **WHEN** an arrow of `structure/boomdrive.c4` ends at a box that no file under `structure/` draws
- **THEN** `root:lint-structure` fails, naming the file and the line

#### Scenario: No drawing

- **WHEN** `check-structure` runs in a checkout with no `structure/`, or with one that holds no `.c4` file
- **THEN** it fails, naming the folder

### Requirement: The drawing's check works on a copy and writes nothing in the checkout

`root:lint-structure` SHALL run `check-structure`, the one command that `nix/devenv/structure.nix` gives each repository for its drawing. It SHALL copy `structure/` as the checkout has it into a temporary folder, put the `structure/shared/` of the input `boomdrive` beside it at `.structure/boomdrive` where the repository has that input, and check there. It SHALL need no shell entered before it, write nothing in the checkout, and remove the copy at its end.

#### Scenario: A check in an environment that no shell made

- **WHEN** a repository that takes the shared part runs `check-structure` in the environment that `devenv print-dev-env` gives, in a checkout with no `.structure/`
- **THEN** the drawing is checked with the pinned version of the shared part, and the checkout still has no `.structure/`

#### Scenario: Two faults in one run

- **WHEN** the drawing has an arrow to no box, and a file that is not formatted
- **THEN** `check-structure` names both, each file as `structure/<file>`, and fails

#### Scenario: A run killed in the middle

- **WHEN** an earlier run was killed and left its copy in the temporary folder
- **THEN** the next `check-structure` reads nothing of that copy

### Requirement: The drawing's check finds the root with git or without

`check-structure` SHALL check the drawing at the root that git names, from any folder of the checkout. Where git names no root, it SHALL take the present folder as the root if that holds `structure/`. Otherwise it SHALL say that it can't find the root, check nothing and fail.

#### Scenario: A repository's files without .git

- **WHEN** `check-structure` runs at the root of a copy of a repository's files with no `.git`
- **THEN** it checks the whole drawing, as in a checkout

#### Scenario: Below the root, with git

- **WHEN** `check-structure` runs in a folder below the root of a checkout
- **THEN** it checks the drawing at the root

#### Scenario: Below the root, without git

- **WHEN** `check-structure` runs in a folder below the root of a copy with no `.git`, and that folder holds no `structure/`
- **THEN** it says that it can't find the root, names the folder, gives LikeC4 nothing, and fails

### Requirement: A shell shows the shared part of the drawing at its pin

In a repository with the input `boomdrive`, `nix/devenv/structure.nix` SHALL have devenv lay each file of the input's `structure/shared/`, in its folders too, as a link of its own at the same path under `.structure/boomdrive/`. Where the pin moves, forward or back, the next shell SHALL open with nothing cleared by hand, and `.structure/boomdrive/` SHALL hold the files of the new pin alone.

#### Scenario: The pin moves

- **WHEN** a repository whose shell was entered moves its pin to a commit where one shared file changed, one was added and one is gone
- **THEN** the next shell opens, and `.structure/boomdrive/` holds the changed file and the added one as that commit has them, and not the one that is gone

#### Scenario: One link to the whole folder

- **WHEN** `.structure/boomdrive` is the one link to the folder that an earlier version of `nix/devenv/structure.nix` laid, whether or not devenv's list of its files still names it
- **THEN** the next shell puts a folder with a link for each file in its place

### Requirement: One gate task checks the specs and the open changes

`root:openspec` SHALL run plugin-openspec's program `check-openspec`, which `devenv.yaml` pins at a version, over the specs and each open change, validated as it would archive (`the-open-changes-check-is-one-plugins-check-that-sluice-runs`, `the-specs-check-is-one-plugins-check-that-sluice-runs`). It SHALL be the one task tagged `check-openspec`, and carry no other tag.

#### Scenario: The task

- **WHEN** the boomdrive crate's rules test reads the `moon.yml` of each project `.moon/workspace.yml` lists
- **THEN** `root:openspec` alone is tagged `check-openspec`, with no other tag, and its command is `check-openspec`

### Requirement: One gate task writes the flake's lists and builds nothing

`nix:set-lists` SHALL write the flake's `lib.setLists.<system>`, the paths that timber's spec `nix-cache-target` states, unchanged, to `dist/set-<system>` for `x86_64-linux`, `aarch64-linux` and `aarch64-darwin`, by Nix's own evaluation of the flake at the checkout, and build nothing. Its key SHALL name the checkout's revision, so no run replays another commit's lists. It SHALL carry no layer's tag, since the gate requires it by its name (`the-flakes-merge-gate-builds-each-system-and-boots`).

#### Scenario: The task

- **WHEN** the nix project's test reads `nix/moon.yml`
- **THEN** the task `set-lists` evaluates `.#lib.setLists.<system>` of the workspace's flake into `dist/set-<system>` for each of the three systems, declares those three files as its outputs, reads `flake.nix`, `flake.lock`, `nix/**`, `Cargo.toml`, `Cargo.lock`, `.prototools` and `crates/**`, gives its environment moon's `$vcsRevision`, and carries no layer's tag

#### Scenario: A run on a checkout

- **WHEN** `nix:set-lists` runs through sluice on a checkout that holds no uncommitted change
- **THEN** it passes, and `dist/set-x86_64-linux`, `dist/set-aarch64-linux` and `dist/set-aarch64-darwin` each hold one store path to a line, the runner's `-boomdrive` path among them

#### Scenario: Not one of the static tasks

- **WHEN** the boomdrive crate's rules test reads the tasks tagged `check-static`
- **THEN** `nix:set-lists` is not among them, and the static tasks are still exactly the ones that the requirement *The static tasks are each project's format, lint and type check* names
