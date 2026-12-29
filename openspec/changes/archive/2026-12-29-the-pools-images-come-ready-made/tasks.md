# Tasks

One agent works these in order, after reading the proposal, the design and the specs. Every check is written as it runs, from the checkout's root. `test-files` runs the tests of the file that it names. `pool.yaml` and `run-machine.yaml` are not edited.

## 1. The branch

- [x] 1.1 The branch holds the newest `bolt/boomdrive-next`, read with `sluice refresh bolt/boomdrive-next`, with the commit `3b56a1f1ed` in it. Where the bolt lacks that commit, stop with `flume needs`, naming it. Check: `git merge-base --is-ancestor 3b56a1f1ed HEAD`

## 2. The command

- [x] 2.1 `templates/aws-codebuild/images.ts` reads its command line and the file of programs (design D1, D2), on a `World` that the tests stand in for. `test/images-command.test.ts` has one table of wrong command lines and one of wrong files, each ending with exit 2, nothing fetched and nothing run, and the case of no file yet. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/images-command.test.ts`
- [x] 2.2 `images.ts` fetches each archive and the release's proof, holds each archive to its SHA-256, and has `timber verify` check the proof under `images/trust/sluice.toml` or `images/trust/timber.toml`, all before any build (D3). The option names and the proof's name are those of timber's newest `bolt/timber-next`, or of its change `a-release-carries-its-proof-as-files` where the bolt lacks them. `test/images-command.test.ts` holds, with archives that it makes up, programs that count, other bytes, a proof that does not count, a timber with no such option, a release with no proof, a fetch that fails, and whom the two policies trust. No digest is written out in a test. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/images-command.test.ts`
- [x] 2.3 `images/Dockerfile` binds the build's own folder for the step that unpacks, checks the SHA-256 again and fetches nothing (D4). `test/images.test.ts` holds the recipe's text to the spec's "A recipe makes the pool's two images". Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/images.test.ts`
- [x] 2.4 `images.ts` builds the run and the tools image of each system from the checked bytes, loads them, or pushes them with `--push` and prints each as the template's parameter by the digest that buildx gives, and removes its scratch folder also after a failure (D1). `test/images-command.test.ts` holds the words to docker, both systems and one, a failed build, the last lines against the patterns of `RunImage` and `ToolsImage` in `pool.yaml`, and a push with no digest. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/images-command.test.ts`

## 3. The tasks and the try

- [x] 3.1 `test/images-try.ts` builds the real recipe by `images.ts`'s own code with a made-up archive for each tool, stand-ins for the fetch and for `timber`, and the real `docker`. It runs each image's programs, sees the recipe refuse a wrong SHA-256, fails where no daemon answers, and removes the images that it named and no other (D5). `moon.yml` gives `images`, `bun images.ts`, and `images-try`, `bun test/images-try.ts`, with no layer's tag, not cached and not run in CI, each with a comment that says it needs a container daemon. Check: `devenv shell -- moon run aws-codebuild:images-try`, on a computer with a container daemon that runs both processors
- [x] 3.2 `the_aws_codebuild_template_is_a_moon_project_of_its_own` in `crates/boomdrive/tests/rules.rs` holds `images` and `images-try` to no tag and no cache. Check: `sluice exec main -- cargo test -p boomdrive --test rules the_aws_codebuild_template_is_a_moon_project_of_its_own`

## 4. The job, off

- [x] 4.1 `.github/workflows/pool-images.yml` holds the job of D6: by hand alone, on `main` and where `POOL_IMAGES_REGISTRY` is set, `contents: read` alone, once for each system on that processor's runner. It names no registry, secret or environment, and a comment says what turns it on. `test/images-workflow.test.ts` holds both scenarios of the spec's "The job that publishes the images is off until a person chose", and breaks each in a copy: a push trigger, the condition left out, a secret, one more permission. `moon.yml`'s `test` names the workflow and `cache.yml` among its inputs. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/images-workflow.test.ts`
- [x] 4.2 `moon.yml` gives `workflow`, `actionlint ../../.github/workflows/pool-images.yml`, tagged `check-fast` and `check-static`, with the workflow and the shell's pins among its inputs (D7). Check: `sluice exec main -- moon run aws-codebuild:workflow`
- [x] 4.3 The rules test's list of static tasks and its list of the project's checks hold `aws-codebuild:workflow`. Check: `sluice exec main -- cargo test -p boomdrive --test rules the_static_checks_are_each_projects_format_lint_and_type_check`
- [x] 4.4 `cliff.toml`'s `exclude_paths` holds `.github/workflows/pool-images.yml`, and `check-component.sh`'s words name it. `check-releases.sh` holds the two new cases of the releases spec, the workflow in neither and a commit of the workflow alone. Check: `sluice exec main -- moon run root:releases`
- [x] 4.5 Exactly one side holds each tracked file, the new workflow among them. Check: `sluice exec main -- moon run root:component`

## 5. What people read

- [x] 5.1 The project's `README.md` gives the images' part as D8 says: the one command, what it needs, the file to fill, what each refusal means, the lines to paste, and that Boomdrive publishes no image yet and no released sluice and timber have the pool's commands yet. Its table of files names `images.ts`. No task reads it (`no-task-reads-markdown`), so whoever writes it reads each option and name against the script's own usage. Check: `devenv shell -- bun templates/aws-codebuild/images.ts --help` prints each option that the part names
- [x] 5.2 `CLAUDE.md` names the command, `images-try`, `aws-codebuild:workflow` in the layers' table and the workflow's owner, and says beside `cache` and `pages` that `pool-images` departs from the claims of D6 and is off, with what turns it on. Check: `sluice exec main -- moon run root:format`
- [x] 5.3 The project's TypeScript is formatted, linted and typed. Check: `sluice exec main -- moon run aws-codebuild:format aws-codebuild:lint aws-codebuild:typecheck`
