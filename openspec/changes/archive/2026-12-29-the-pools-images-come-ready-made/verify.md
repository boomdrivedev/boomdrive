# Verification

The work on `change/the-pools-images-come-ready-made` at `10ccd2495` holds against the change, by reading. No test was run in this stage: the person's word of 29 December 2026 is that tests of a next bolt run on the Mac Studio, on the bolt's newest head.

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/boomdrive-next` | not run: it waited for room on the host and was ended before any check began |
| `aws-codebuild:format`, `:lint`, `:typecheck`, `:workflow` | pass |
| `boomdrive:format`, `boomdrive:lint` | pass |
| `root:format`, `root:workflow` | pass |

## Runs that are owed

- the whole gate of `bolt/boomdrive-next`, with `aws-codebuild:test`, `boomdrive:test`, `root:releases` and `root:component`
- `aws-codebuild:images-try`, which no gate runs, on a computer whose container daemon runs both processors. It alone shows that the recipe builds.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 15 of 15 tasks. The ticks were not proved again by their test runs here.
- `openspec validate --strict`: valid.

## Requirements, by reading

| Requirement | What meets it |
|---|---|
| The template is a moon project of its own | `moon.yml` gives the eight checks, and `images` and `images-try` with no tag and no cache; `rules.rs` holds both |
| A recipe makes the pool's two images | `images/Dockerfile` names two bases by digest, binds the build's folder, checks each SHA-256 before `tar`, and fetches, copies and labels nothing; `images.test.ts` |
| One command makes both images | `make` and `build` in `images.ts`; tests of four builds, one system, and a build that fails |
| A wrong command line | `read` ends in exit 2 before any fetch; the table `images-refusals.json` holds each case of the spec |
| Programs by version and SHA-256 | `programsOf` and `readPrograms`; the same table, and the test of no file yet |
| No image holds an unchecked program | `make` checks every program before the first build; tests of other bytes, a proof that does not count and a release with no proof; no option leaves the check out |
| A push gives each image as the template takes it | the digest is read from buildx's metadata; tests against the patterns of `pool.yaml`, and of a push with no digest |
| The recipe is tried with made-up archives | `test/images-try.ts` holds each scenario, and removes only the names of its own run |
| The job is off | `pool-images.yml` starts by hand, on `main` and with the variable alone, and reads no secret; `images-workflow.test.ts` breaks each in a copy |
| The static tasks | `aws-codebuild:workflow` has both tags and is in the list of `rules.rs` |
| The flake's paths, and its notes | `cliff.toml` leaves the workflow out; `check-releases.sh` holds both new scenarios |

The call of `timber verify` has the options and the proof's name of timber's change `a-release-carries-its-proof-as-files`, where `--file` is designed and not yet built. The two trust policies name the signer that sluice's and timber's own policies name.

`pool.yaml` and `run-machine.yaml` do not change, and `3b56a1f1ed` is in the branch.

## To know at the landing

sluice says that `.config/sluice.toml` and `crates/boomdrive/tests/rules.rs` would conflict with #233 where this branch goes to `main`.
