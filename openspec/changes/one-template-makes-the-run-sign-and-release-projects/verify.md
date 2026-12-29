# Verification

Read at `828d501dd` against `bolt/boomdrive-next`. **The change is not archived: it goes back to its apply stage with two findings.**

## Findings

### 1. `aws-codebuild:test` fails

268 tests pass and 1 fails, in `templates/aws-codebuild/test/prove.test.ts:113`:

```
(fail) after a failure > in the middle, it removes what it made and names what stays
Expected: "shown"
Received: "failed, AWS answered InternalFailure: An error occurred (InternalFailure) when calling the operation: no"
```

The fault is the test's. Line 108 picks out point 7's build by the text `upload f` in its build specification. The prelude that every build gets holds `--multipart-upload file://parts.json` (`prove.ts:279`), which has that text too. So the stand-in fails points 4 and 8 as well, and point 4 does not read shown. The test has to pick the build by words that point 7's tries alone hold, such as `upload first`.

This is the one test of the scenario `A failure in the middle`, so that scenario is not shown.

### 2. `RegistryRoot` takes paths that ECR refuses

The requirement `The pool fixes the registry that it writes to` says that the template SHALL refuse a path that ECR takes for no repository. The pattern at `pool.yaml:37` takes any run of `_` and `-`, and after the first slash of `.` too. ECR's CreateRepository documents this pattern, whose separator is one `.`, `_` or `__`, or a run of `-`:

```
[a-z0-9]+((\.|_|__|-+)[a-z0-9]+)*(\/[a-z0-9]+((\.|_|__|-+)[a-z0-9]+)*)*
```

The two patterns, compared on ten paths, differ on these: `acme___x`, `acme_-x`, `acme-_x`, `acme/a..b`, `acme/a.-b` and `acme/a._b`. The template takes each, and ECR refuses each. `test/names.test.ts` has no such case. The separators have to be ECR's, with a case for them in the test.

## The checks

`sluice exec bolt/boomdrive-next` was started once on `828d501dd` and ended part way by its process ID, by the word of boomdrive-ops that no tests run on this computer. It is no pass of the gate, and it was not started again.

What had ended before the stop:

- failed: `aws-codebuild:test`, finding 1.
- passed: `aws-codebuild`'s `format`, `lint`, `typecheck`, `templates` and `security`, all five from moon's cache; `nix:format`, `nix:lint`, `nix:typecheck`, `nix:mac-sh` and `nix:set-lists`; `boomdrive-control`'s `format`, `lint` and `test`; `boomdrive-crew:format`; `examples`' `format`, `lint` and `typecheck`; `models:typecheck`; and every task of `policies`, `site` and `site-address` that the run started.

Owed, on the Mac Studio, on the bolt's newest head: the whole gate. Of what this change touches, these had not ended or not started here:

- `aws-codebuild:test`, once finding 1 is mended
- `nix:test`, which holds the component, the signers and the two output tasks
- `boomdrive:format`, `boomdrive:lint` and `boomdrive:test`, which hold `tests/rules.rs`
- `root:releases`, `root:component`, `root:format`, `root:commits` and `root:openspec`

## OpenSpec

- `openspec instructions apply --json`: state `all_done`, 28 of 28 tasks.
- `openspec validate --strict`: the change is valid.
- Task 6.1 is ticked, and its check, `test/prove.test.ts`, fails by finding 1.

## The requirements, read against the work

The templates, the tests, the script, the settings and the documents were read. Nothing in this section was shown by a run but where the checks above say so.

- `aws-codebuild-pool`: each requirement is met by the text of the templates, the recipe and `prove.ts`, but the one of finding 2. Each scenario has its test, and the one of finding 1 fails.
- `merge-gate`: the two branches require the four layers and lists. The four file tasks stand as comments in both, and in `[place]` and `systems_for`. The rules test holds all four or none, the same on each branch, and refuses one alone.
- `releases`: `.config/timber.toml`, `cliff.toml`, `check-releases.sh` and `nix/tests/publish.nix` say what the requirements say, and each new scenario has its case.

`pool.yaml` has 51,019 bytes, under the 51,200 that its test allows, so a mend of the pattern has 181 bytes of room.

Nothing here ran in AWS, as the change's design says.
