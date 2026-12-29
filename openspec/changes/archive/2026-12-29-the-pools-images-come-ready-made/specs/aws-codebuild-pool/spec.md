# Spec Delta

## MODIFIED Requirements

### Requirement: The template is a moon project of its own

`templates/aws-codebuild/` SHALL be the moon project `aws-codebuild`, in TypeScript, with one task for each check: `format`, `lint`, `typecheck`, `templates`, `security`, `size`, `workflow` and `test` (`each-part-is-a-moon-project`, `one-task-per-check`). Its packages SHALL be installed with no network, and no task of it SHALL call AWS.

#### Scenario: The project's tasks

- **WHEN** the boomdrive crate's rules test reads `.moon/workspace.yml` and `templates/aws-codebuild/moon.yml`
- **THEN** the project `aws-codebuild` holds those eight tasks, each with the tool's pins among its inputs, `test` tagged `check-fast` alone and each other `check-fast` and `check-static`

#### Scenario: No task calls AWS

- **WHEN** `aws-codebuild:test` runs
- **THEN** each `aws` that a test starts is the stand-in of the tests, and a call that the stand-in does not know fails the test

#### Scenario: The tasks that need a container daemon

- **WHEN** the boomdrive crate's rules test reads `templates/aws-codebuild/moon.yml`
- **THEN** `images` and `images-try` carry no layer's tag, and neither is cached

### Requirement: A recipe makes the pool's two images

`images/Dockerfile` SHALL make the run image, with git and sluice, and the tools image, with git, sluice and timber, on AWS's own CodeBuild base, for `linux-x64` and `linux-arm64`. It SHALL name each base by its digest, take each tool's archive from the build's own folder, and check its SHA-256 before it unpacks it. It SHALL fetch nothing else, and leave no archive in a layer.

#### Scenario: What the recipe takes

- **WHEN** the test reads the recipe
- **THEN** each base is AWS's own, named by a digest for each processor, each archive is checked against its SHA-256 before it is unpacked, and the run image holds no timber

#### Scenario: No address in the recipe

- **WHEN** the test reads the recipe
- **THEN** it holds no address but the two bases', starts no program that fetches, and copies no archive into a layer

#### Scenario: No version in the image

- **WHEN** the test reads the recipe
- **THEN** it writes no label and no version into an image

## ADDED Requirements

### Requirement: One command makes both images for both processors

`images.ts` SHALL make the run image and the tools image from the recipe, for `linux-x64` and `linux-arm64`, or for the systems that `--system` names. `aws-codebuild:images` SHALL run it. Without `--push` the images SHALL stay on the computer that made them.

#### Scenario: Both images, both processors

- **WHEN** the command runs with a good file of programs and no other option, and `docker` is the tests' stand-in
- **THEN** docker is asked for four images, `pool-run` and `pool-tools` for each of `linux/amd64` and `linux/arm64`, each loaded and none pushed, and the exit is 0

#### Scenario: One system

- **WHEN** it runs with `--system linux-arm64`
- **THEN** it fetches no archive for `x86_64` and asks for the two images of `linux/arm64` alone

#### Scenario: A build that fails

- **WHEN** docker fails the second image
- **THEN** the command names that image with docker's words, asks for no further one, removes its scratch folder and exits 1

### Requirement: The command refuses a wrong command line before it acts

A wrong option SHALL end the command with its usage and exit 2, with nothing fetched and nothing run.

#### Scenario: Wrong command lines

- **WHEN** it runs with `--system macos-arm64`, with `--push` and no `--registry`, with a registry that has a scheme or a tag, with an option that it does not know, or with a word that is no option
- **THEN** each says what is wrong, exits 2, and starts no program

### Requirement: The programs are named by version and SHA-256

The command SHALL take sluice and timber from the versions that a file names, `images/programs.json` or the one of `--programs`, with the SHA-256 of each archive. It SHALL refuse, with exit 2 and nothing fetched, a file that lacks a tool, a version or a system to build, or that holds a key it does not know.

#### Scenario: Wrong files

- **WHEN** the file is no JSON, lacks `timber`, has the version `latest`, has a SHA-256 of 63 digits, lacks the SHA-256 of a system to build, or holds the key `flume`
- **THEN** each is refused, naming the file and what is wrong in it

#### Scenario: No file yet

- **WHEN** no `--programs` is given and `images/programs.json` is not there
- **THEN** the command says that Boomdrive names no programs yet and that `--programs` takes a team's own file, and exits 2

### Requirement: No image holds a program that was not checked

Before it builds any image, the command SHALL hold each archive to its SHA-256 and SHALL have `timber verify` check the release's proof for those archives, under a policy of this repository that names the tool's own workflow (`an-install-runs-a-release-only-once-its-provenance-is-verified`). Where either fails it SHALL build nothing, name the tool and exit 1. No option SHALL leave the check out.

#### Scenario: Programs that count

- **WHEN** both tools' archives have their SHA-256 and `timber verify` exits 0 for each
- **THEN** the images are built from those very bytes

#### Scenario: Other bytes

- **WHEN** timber's archive for `linux-arm64` has another SHA-256 than the file names
- **THEN** the command names the archive and both digests, builds no image, not even the run image, and exits 1

#### Scenario: A proof that does not count

- **WHEN** `timber verify` exits 1 for sluice
- **THEN** the command names sluice with timber's words, builds no image and exits 1

#### Scenario: A release with no proof

- **WHEN** the release of timber holds no `timber-proof.json`
- **THEN** the command says that this release carries no proof, builds no image and exits 1

#### Scenario: Whom the policies trust

- **WHEN** the test reads `images/trust/sluice.toml` and `images/trust/timber.toml`
- **THEN** each names its own tool as the component, the workflow `timber.yml` of that tool's repository on `main` as its one signer, and asks for that signer's provenance

### Requirement: A push gives each image as the template takes it

With `--registry` and `--push`, the command SHALL push each image and print it as the template's parameter with its digest. It SHALL sign in nowhere: docker's own sign-in stands or the push fails.

#### Scenario: What a person pastes

- **WHEN** it runs with `--registry registry.example/acme --push`, and docker gives a digest for each image
- **THEN** its last lines give, for each system, `RunImage=registry.example/acme/pool-run@sha256:<digest>` and `ToolsImage=registry.example/acme/pool-tools@sha256:<digest>`, and the template's own patterns take both values

#### Scenario: A push with no digest

- **WHEN** docker pushes an image and gives no digest
- **THEN** the command names the image, prints no parameter for it and exits 1

### Requirement: The recipe is tried with made-up archives

`aws-codebuild:images-try` SHALL build the real recipe by the command's own code, with a made-up archive for each tool, for both processors, and run what the images hold. It SHALL need no account and no published release, and remove the images that it made and no other.

#### Scenario: The images work

- **WHEN** `aws-codebuild:images-try` runs beside a container daemon that runs both processors
- **THEN** each run image runs git and the made-up sluice and has no timber, each tools image runs all three, and the task passes

#### Scenario: The recipe's own check

- **WHEN** the try builds the recipe with a SHA-256 that is not the archive's
- **THEN** the build fails before anything is unpacked

#### Scenario: No daemon

- **WHEN** no container daemon answers
- **THEN** the task fails and says so

### Requirement: The job that publishes the images is off until a person chose

`.github/workflows/pool-images.yml` SHALL hold the job that builds and pushes the images by the same command. It SHALL start by hand alone, and its job SHALL run only on `main` and only where the repository's variable `POOL_IMAGES_REGISTRY` is set. The file SHALL name no registry, read no secret, and be granted nothing but to read the repository.

#### Scenario: The job as it stands

- **WHEN** the test reads the workflow
- **THEN** its one trigger is `workflow_dispatch`, its one job has that condition and runs `images.ts` with `--push` once for each system, its only permission is `contents: read`, and it names no secret, no environment and no registry's address

#### Scenario: Its tools

- **WHEN** the test reads the workflow, `.prototools` and `.github/workflows/cache.yml`
- **THEN** bun has the version that `.prototools` pins, Nix comes by the action and commit of `cache.yml`, timber comes from the tree's flake, and each action is named by a full commit
