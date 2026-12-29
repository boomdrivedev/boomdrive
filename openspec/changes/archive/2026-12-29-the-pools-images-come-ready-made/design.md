# Design

## Context

See proposal.md for why. `images/Dockerfile` has the targets `run` and `tools` on AWS's own CodeBuild base, by digest for each processor. It fetches each tool's archive from its GitHub release and checks the SHA-256 that the caller gives. No check builds it, since the gate has no container daemon.

What each part outside this repository gives today:

| Part | State |
|---|---|
| `sluice job run --codebuild`, `sluice job sign --codebuild` | built, in no release |
| `timber job --codebuild` | not begun: `timber-builds-a-release-in-codebuild` |
| `timber-proof.json` in a GitHub release, `timber verify --proof` with `--file` | designed in timber's change `a-release-carries-its-proof-as-files`, in no release |
| a public registry for the images | not chosen |

So no real image can be made today that a pool could use. This change makes everything up to that point, and shows it with made-up archives.

The claims it rests on:

- `one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17`: the project fixes its tools and its image.
- `an-install-runs-a-release-only-once-its-provenance-is-verified@0fa17aef963c`: a program is run only after the check of who built it, against the identity that Boomdrive names for the tool. An image that holds a program is held to the same.
- `each-file-is-built-once-and-taken-everywhere-by-its-digest@97508fb9185e`: the image holds the released archive's own programs. It writes no label with a version.
- `a-pool-is-set-up-once-for-the-account@f444b49d8760` and `no-credential-in-the-repository@a349a974ad13`.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: the rest is a unit on the list.
- `each-part-is-a-moon-project@561ca40fb85c`, `one-task-per-check@b09b9c7af93a`, `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`, `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and `no-task-reads-markdown@a25dda6425d7` for the project's tasks and tests.

## Goals / Non-Goals

**Goals:**

- One command, the same for a team, for the task and for the job.
- No program reaches an image unless its bytes and its maker were both checked.
- What the later unit has left is values and a sign-in, and no new design of the build.

**Non-Goals:**

- The registry, a credential, the first publish, `images/programs.json` with real releases, and the defaults of `RunImage` and `ToolsImage`. They are the later unit's.
- Any change of `pool.yaml` or `run-machine.yaml`.
- Deploy tools in the tools image. A team adds its own in an image that starts from it.

## Decisions

### D1. A script in the project, `images.ts`

```sh
bun images.ts [--programs <file>] [--system <system>]... [--registry <address>] [--push]
```

It is a script on bun beside `prove.ts`, with no package. Like `prove.ts` it gets what it needs of the machine as one value, a `World`: run `docker` or `timber` with words and no shell, fetch an address, say a line. The tests give it a stand-in.

| Option | What it says |
|---|---|
| `--programs` | the file of D2, `images/programs.json` beside the script where none is given |
| `--system` | `linux-x64` or `linux-arm64`, both where none is given |
| `--registry` | what comes before `/pool-run` and `/pool-tools` in the images' names |
| `--push` | push each image and print its digest. It needs `--registry` |
| `--help` | print the usage and exit 0 |

It works in this order: read the command line and the file; fetch and check every program (D3); only then build. So nothing is built where one program is refused. It builds the run image and then the tools image of each system, one `docker buildx build` each, with `--platform`, `--target`, `--provenance=false` and `--sbom=false`. The two last keep the digest that of the image itself, and not of a list with buildx's own records. The name is `<registry>/pool-run:<version of sluice>-<system>` or `<registry>/pool-tools:<version of timber>-<system>`, without the registry where none is given.

Without `--push` each image is loaded into the local daemon. With it, the digest comes from buildx's metadata file, and the last lines are what the template takes:

```text
linux-x64  RunImage=registry.example/acme/pool-run@sha256:…
linux-x64  ToolsImage=registry.example/acme/pool-tools@sha256:…
```

It exits 0 once every image is made, 1 where a program is refused, a fetch fails or a build fails, and 2 for a wrong command line or a wrong file. It works in a scratch folder and removes it, also after a failure.

- Not taken: one image name for both processors. `System` picks the processor in the template, and an image by its digest is then exactly what runs.
- Not taken: a shell script. The file, the digests and the stand-ins need types.
- Not taken: `docker buildx bake`. The check of the programs would still be a program before it.

### D2. `images/programs.json` names the programs

```json
{
  "sluice": {
    "version": "1.2.3",
    "sha256": { "linux-x64": "<64 hex digits>", "linux-arm64": "<64 hex digits>" }
  },
  "timber": {
    "version": "4.5.6",
    "sha256": { "linux-x64": "<64 hex digits>", "linux-arm64": "<64 hex digits>" }
  }
}
```

The script refuses a key that it does not know, a missing tool, a version that is not three numbers, and a system to build that has no SHA-256. A system that is not built may be left out.

This change commits no such file, since no release has the commands that a pool runs. Without it, the script says that Boomdrive names no programs yet and that `--programs` takes a team's own file. The later unit commits it, and from then on the command needs no option.

- Not taken: today's newest releases in the file. The images would build, and every build of a pool made from them would fail.
- Not taken: the versions and digests as options. Two tools for two processors are six values on one line.
- Not taken: the digests from the flake's lock. The lock names each archive by Nix's hash of its unpacked files, not by the archive's own bytes.

### D3. The check of a program

For each tool the script fetches the archive of each system, `<tool>-x86_64-linux.tar.gz` or `<tool>-aarch64-linux.tar.gz`, and `timber-proof.json` from `https://github.com/boomdrivedev/<tool>/releases/download/v<version>/`. Then:

1. Each archive's SHA-256 has to be the one of D2's file.
2. The release's proof has to count for those archives, by timber's own command:

```sh
timber verify --proof timber-proof.json --file <archive>... \
  --policy-file images/trust/<tool>.toml --policy channel:beta \
  --repository https://github.com/boomdrivedev/<tool> --component <tool>
```

Exit 0 alone counts. Any other ends the script with timber's own words and the tool's name, and a timber that lacks the option is told as one that is too old. A release with no `timber-proof.json` is refused by name. There is no option that leaves the check out.

The SHA-256 says which bytes were reviewed, and the proof says who built them. `images/trust/sluice.toml` and `images/trust/timber.toml` are the reader's own policy: the component with its archives, the signer by its workflow, `https://github.com/boomdrivedev/<tool>/.github/workflows/timber.yml@refs/heads/main`, and an acceptance that asks for its provenance. The channel is `beta`, which each tool's GitHub release follows.

The command and the file's name are those of timber's change `a-release-carries-its-proof-as-files`, which is not in a release. Task 2.2 reads them again where timber's bolt has them by then, and takes that form.

- Not taken: a reader of the proof here. timber owns that check (`a-rule-two-tools-apply-has-one-owner`).
- Not taken: `gh attestation verify`. The two releases carry no attestation at GitHub.
- Not taken: `timber verify <version>` in a checkout. It reads the drive's registry, which is not public.

### D4. The recipe takes the archives from its own folder

The script gives docker a context folder that holds the checked archives alone, with the recipe by `--file`. The recipe binds that folder for the step that unpacks (`RUN --mount=type=bind,target=/programs`), so no layer holds an archive. It keeps the argument with the SHA-256 and checks it again before it unpacks. It holds no address but the bases' and fetches nothing.

- Not taken: the recipe's own `curl`, as today. The bytes whose proof was checked and the bytes in the image would be two downloads.

### D5. The tests

| What | Where | Needs |
|---|---|---|
| the command line, the file, the order, each refusal, the words to docker and timber, the lines at the end | `test/images-command.test.ts`, in `aws-codebuild:test` | nothing: `docker`, `timber` and the fetch are stand-ins, the archives made up in the test |
| the recipe's text | `test/images.test.ts` | nothing |
| the workflow is off | `test/images-workflow.test.ts` | nothing |
| the recipe builds and its programs run | `test/images-try.ts`, the task `aws-codebuild:images-try` | a container daemon that runs both processors, and AWS's public bases |

`images-try` makes an archive for each tool whose program is a short shell script that says its name. It runs `images.ts`'s own code with the real `docker` and with stand-ins for the fetch and for `timber`. It then runs `sluice --version` and `git --version` in each run image, `timber --version` too in each tools image, sees that the run image has no `timber`, and builds once with a wrong SHA-256 to see the recipe refuse it. It removes the images that it made, by the names that it gave them, which hold a random part.

It is in no layer and no gate, as the gate has no daemon. The two tasks that run docker have `cache: false` and `runInCI: false`.

- Not taken: the try inside `aws-codebuild:test`, passed over where no daemon is. A check that passes on what it did not see is worth nothing (`a-gate-check-fails-what-it-cannot-read@8591711fbf84`).

### D6. The job is written and off

`.github/workflows/pool-images.yml` starts by `workflow_dispatch` alone. Its one job has the condition that the branch is `main` and that the repository's variable `POOL_IMAGES_REGISTRY` is not empty. No one has set the variable, so the job is skipped. It is granted `contents: read` alone, and reads no secret and no environment. It runs once for each system, on GitHub's runner of that processor, so nothing is emulated. Its steps: the checkout, bun at the version of `.prototools`, Nix, timber from this tree's flake, and `images.ts --system <system> --registry "$REGISTRY" --push`.

Three things turn it on, all the later unit's: `images/programs.json`, a step that signs in, and the variable.

It departs from three claims, as `cache` and `pages` do, and `CLAUDE.md` says so beside them:

- `a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins@007084705ab0` and `every-merge-and-each-deploy-runs-one-timber-workflow@89ada45d8400`: a job beside timber's publishes. timber packs an image as an output of a version, and no target of it puts one into a public registry.
- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@75893d620782`: the script runs `timber verify --proof`, for which timber's action has no step.
- `a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names@bfd2b9fe70dd`: no policy covers a job that is neither a pool's nor timber's, so a step installs Nix, by the action and commit that `cache.yml` names.

The later unit weighs again whether timber can publish the images, before the job first runs.

- Not taken: `if: false`. A person who turns the job on would change a condition instead of giving the one value that it lacks, and actionlint refuses a constant condition.
- Not taken: no workflow until the registry is chosen. The planner asked for the job in this half, so that the choice is the only thing left open.

### D7. The workflow belongs to the template and is linted there

`cliff.toml`'s `exclude_paths` holds the workflow, as it holds `pages.yml`, so a change of it makes no version of the flake. It is no path of the component `aws-codebuild` either, since neither template is built from it (`a-components-paths-hold-every-file-its-release-is-built-from@bffd7b8b4ee9`). The new task `aws-codebuild:workflow` lints it with actionlint, in `check-static` and `check-fast`, as `site:workflow` does for the site's.

### D8. The guide

Its part "Make the images" becomes one command, with what it needs (docker, bun, a timber with `verify --proof`), the file of D2 to fill, what each refusal means, and the two lines to paste. It says plainly that Boomdrive publishes no image yet, that no released sluice and timber have the pool's commands yet, and that a team builds its own until then.

## Risks / Trade-offs

- [timber's command or the proof's name changes before its release] → Task 2.2 reads timber's newest form. The call stands in one function, and the policies in two files.
- [The stand-ins for docker accept words that docker refuses] → `images-try` runs the same code with the real docker.
- [Nobody runs `images-try`, since no gate does] → operations runs it on the bolt's head with the whole tests, and the later unit runs it before the first publish.
- [Someone sets the variable too early] → The script stops for want of `images/programs.json` before it builds, and the job has no credential to push with.
- [A made-up program says nothing of a real one] → By design. That a real image works in a pool is for the later unit and for the twelve points of `prove.ts`.

## Migration Plan

Nothing stands, so nothing moves. The branch takes in `bolt/boomdrive-next` with `3b56a1f1ed`, which leaves `pool.yaml` 4,419 bytes under CloudFormation's limit, before the first edit. To go back, the script, its tasks and the workflow are taken out.
