# Proposal

## Why

A pool on CodeBuild starts its machines from two images, and today each team makes them by hand from a recipe: four values to look up, a build for each image, and no check of who built the programs that sign its results and deploy its versions. This change gives one command that makes both images from checked programs, and writes the job by which Boomdrive will publish them (`one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17`).

## What Changes

- `templates/aws-codebuild/images.ts` builds the images `run` and `tools` for `linux-x64` and `linux-arm64`, by one command and as the moon task `aws-codebuild:images`. With a registry and `--push` it pushes them and prints each image by its digest, as the template's parameters take it.
- A file, `images/programs.json`, names the version of sluice and of timber and the SHA-256 of each archive. The command takes no archive whose bytes are others.
- The command checks each archive's proof before it builds: `timber verify --proof` on the release's `timber-proof.json`, under a policy of this repository that names who may build the tool.
- The recipe takes the checked archives from the build's own folder and fetches nothing itself.
- `aws-codebuild:images-try` builds the real recipe with a made-up archive for each tool, and runs what came out. It needs a container daemon, and no account and no published release.
- A workflow, `.github/workflows/pool-images.yml`, holds the job that would publish the images. It is off: it runs only by hand and only where a variable of the repository names a registry, which none does. It names no registry and holds no credential.
- The guide says that a team builds the images with the one command until Boomdrive publishes them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `aws-codebuild-pool`: how the two images are made: the command, the named programs, the check of their proof, the recipe's source, the try with made-up archives, and the job that would publish them.
- `merge-gate`: the static tasks hold `aws-codebuild:workflow`.
- `releases`: the images' workflow is no path of the flake and in none of its notes.

## Impact

- New: `templates/aws-codebuild/images.ts`, `images/trust/sluice.toml` and `images/trust/timber.toml`, `test/images-command.test.ts`, `test/images-try.ts` and `test/images-workflow.test.ts` beside the project's others, and `.github/workflows/pool-images.yml`.
- Changed: `images/Dockerfile`, `test/images.test.ts`, `moon.yml` and `README.md` of the project; `cliff.toml`, `check-releases.sh`, `check-component.sh`'s words, `crates/boomdrive/tests/rules.rs` and `CLAUDE.md`.
- `pool.yaml` and `run-machine.yaml` don't change. `RunImage` and `ToolsImage` stay without a default.
- Left out, a unit of its own on the list: the first publish, with the registry and its credential, and the two defaults. It waits for a person's word on where the images lie, for a released sluice with `job run --codebuild` and `job sign --codebuild`, and for a released timber with `job --codebuild`.
- No new dependency, and no host takes a step.
