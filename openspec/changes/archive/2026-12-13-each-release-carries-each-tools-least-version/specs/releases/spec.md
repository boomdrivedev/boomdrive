## MODIFIED Requirements

### Requirement: The flake is one component of timber's policy

`.config/timber.toml` SHALL declare one `[[component]]`, named `flake`, with the outputs `install.sh` and `versions.json` and the tag `prefix` `v`. timber's publish SHALL name each version of the flake from this component, from the commits since its newest release tag that touch its paths (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).

#### Scenario: The component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** it holds one `[[component]]`, named `flake`, whose `outputs` are `install.sh` and `versions.json` and whose `prefix` is `v`

#### Scenario: A second component

- **WHEN** a copy of the policy also declares a `[[component]]` named `runner`
- **THEN** the nix project's publish case names `runner`

#### Scenario: A component with no versions.json

- **WHEN** a copy of the policy gives the component `flake` the outputs `["install.sh"]`
- **THEN** the nix project's publish case names `outputs` and `versions.json`

## ADDED Requirements

### Requirement: Each output of the flake is a file that its moon task makes

The component `flake` SHALL pack each of its outputs with timber's `file` projection, as its own bytes. `.config/timber.toml` SHALL name the moon task that makes each output: `root:release-install` for `install.sh` and `nix:release-versions` for `versions.json`, and no other task (`each-release-names-each-tools-least-version@6bf7d878f195`).

#### Scenario: The outputs' projections and tasks

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** the component `flake`'s `projections` give `file` for `install.sh` and for `versions.json`, `[build.outputs."install.sh"]` gives the task `root:release-install`, and `[build.outputs."versions.json"]` gives the task `nix:release-versions`

#### Scenario: An output with no task

- **WHEN** a copy of the policy names no `[build.outputs."versions.json"]`
- **THEN** the nix project's publish case names `versions.json` and `nix:release-versions`

#### Scenario: An output of another projection

- **WHEN** a copy of the policy gives `install.sh` the projection `npm`
- **THEN** the nix project's publish case names `install.sh` and `npm`

### Requirement: The release's install.sh is the tree's

`root:release-install` SHALL copy the tree's `install.sh`, unchanged, to `dist/install.sh`, its one declared output, and read only `install.sh`. So the `install.sh` that a release attaches holds the bytes that `root:install` tested, and names no version.

#### Scenario: The task

- **WHEN** the nix project's test reads `moon.yml`
- **THEN** the task `release-install` copies `install.sh` to `dist/install.sh`, declares `dist/install.sh` as its one output and `install.sh` as its one input, and carries no layer's tag

### Requirement: The release's versions.json is the flake's

`nix:release-versions` SHALL write the text of the flake's `lib.versionsJson`, unchanged, to `dist/versions.json`, its one declared output. So each release's `versions.json` lists each tool of the set, its version and its least version, as the flake that the release tags gives them (`each-release-names-each-tools-least-version@6bf7d878f195`).

#### Scenario: The task

- **WHEN** the nix project's test reads `nix/moon.yml`
- **THEN** the task `release-versions` writes `lib.versionsJson` of the workspace's flake to `dist/versions.json`, declares `dist/versions.json` as its one output, reads the flake's files, and carries no layer's tag

### Requirement: git ignores what the output tasks write

`.gitignore` SHALL ignore `/dist`, where the output tasks write, and `root:format`'s inputs SHALL leave it out, so no commit holds a file that a task made and no check hashes one.

#### Scenario: The ignored folder

- **WHEN** the nix project's test reads `.gitignore` and `moon.yml`
- **THEN** `.gitignore` holds the line `/dist`, and the task `format` gives `!/dist/**/*` among its inputs

### Requirement: The publish job runs moon at the tree's pin

The job `publish` of `.github/workflows/publish.yml` SHALL install proto, and then moon at the version that `.prototools` pins, before the step that runs `timber publish`, so timber's publish runs each output's task with the moon that the tree pins (`tools-at-their-pinned-versions`). It SHALL name no version of moon of its own.

#### Scenario: The publish job's moon

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** a step of the job `publish` before the step that runs `timber publish` installs moon from `.prototools`, and no line of the workflow names a version of moon

#### Scenario: moon after the publish

- **WHEN** a copy of the workflow installs moon in a step after the step that runs `timber publish`
- **THEN** the nix project's publish case names moon and the step that runs `timber publish`
