# Tasks

Every task's check is written as it runs. `test-files` runs the tests of the file that it names.

## 1. The gate follows the settings

- [x] 1.1 The branch holds the newest `bolt/boomdrive-next`, read with `sluice refresh bolt/boomdrive-next`, with the settings of ops for the pool's checks where they stand there. `every_branch_requires_the_layers_the_flakes_lists_and_a_versions_files` in `crates/boomdrive/tests/rules.rs` holds each branch to `#check-static`, `#check-fast`, `#check-openspec` and `nix:set-lists`, and to every task that makes a version's file or none, the same on each branch (D11). A case with one file's task alone fails, naming the branch. Check: `sluice exec main -- cargo test -p boomdrive --test rules every_branch_requires_the_layers_the_flakes_lists_and_a_versions_files`

## 2. The project

- [x] 2.1 `devenv.nix` puts cfn-lint 1.43.3 and cfn-nag 0.8.10 on `PATH` from the pinned nixpkgs, each with its version asserted as the other tools' are. Check: `devenv shell -- sh -c 'cfn-lint --version && cfn_nag --version'` prints both
- [x] 2.2 `templates/aws-codebuild/` holds `package.json`, `bun.lock`, `tsconfig.json`, `biome.json` and `scripts/install.sh` as `site-address` has them, its packages fetched by the shell and given as `BOOMDRIVE_AWS_CODEBUILD_PACKAGES`; `.gitignore`, `treefmt.nix` and `root:format`'s inputs leave its `node_modules/` out, and Biome formats its TypeScript. Check: `sluice exec main -- moon run aws-codebuild:typecheck`
- [x] 2.3 `.moon/workspace.yml` lists the project `aws-codebuild`, and its `moon.yml` gives `install`, `format`, `lint`, `typecheck`, `templates` (cfn-lint on both templates, a warning an error), `security` (cfn-nag on both, a warning an error), `test` and `test-files`, each with its tools' pins and only the files that it reads among its inputs, tagged as the merge-gate spec says. `the_aws_codebuild_template_is_a_moon_project_of_its_own` in the rules test holds this. Check: `sluice exec main -- cargo test -p boomdrive --test rules the_aws_codebuild_template_is_a_moon_project_of_its_own`
- [x] 2.4 The rules test's list of static tasks holds the project's five. Check: `sluice exec main -- cargo test -p boomdrive --test rules the_static_checks_are_each_projects_format_lint_and_type_check`

## 3. The reader of templates and policies

- [x] 3.1 `test/pool.ts` fills in a template with parameters, conditions, rules and intrinsics for `111122223333` in `us-west-2`, holds each parameter to its pattern, length and allowed values, and fails on an intrinsic that it does not know, or a reference to a thing that is not made (D2). Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/pool.test.ts`
- [x] 3.2 `test/policy.ts` answers whether a role may do an act on a thing with given values, by the role's policies, the thing's own policy and the boundary: a denial wins, a missing value matches no policy variable, and an unknown condition operator fails. Its tests hold each rule on small policies of their own. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/policy.test.ts`

## 4. The pool

- [x] 4.1 `pool.yaml` holds the parameters of the spec and D7, with their patterns, defaults and rules, `RegistryRoot` among them, and the names that follow from `PoolName`, refusing a name that reaches into another pool. No parameter, default or description names a repository or a team. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/names.test.ts`
- [x] 4.2 `pool.yaml` holds the bucket with its settings, its rules for each folder and its policy: no plain connection, and no write under `in/` or `runs/` without its condition, the parts of an upload let through (D6). Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/bucket.test.ts`
- [x] 4.3 `pool.yaml` holds the two keys with their aliases and policies, and the secret with its policy and no value. The bucket and the keys are retained. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/keys.test.ts`
- [x] 4.4 `pool.yaml` holds the three projects with their fixed variables, `POOL_REGISTRY` among them, one command each, image by digest, processor, size, limits and queue time, no fleet and no cache, and a log group each. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/projects.test.ts`
- [x] 4.5 `pool.yaml` holds the three doors with their roles, each one state that hands on its machine's names and nothing else, with no log, no retry and no catch (D4). Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/doors.test.ts`
- [x] 4.6 `pool.yaml` holds the starter, the run, the sign and the release role as D5 gives them. The tests ask for each right of the spec and each refusal, the release role also with a deploy policy that allows everything. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/roles.test.ts`
- [x] 4.7 `Release` `no` makes no release machine and leaves no reference to one; `PermissionsBoundary` is on every role; `Vpc`, `Subnets` and `SecurityGroups` go together, with the rights for a network interface in those subnets alone; `ImageRepositoryArns` gives each machine its images and no more. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/choices.test.ts`
- [x] 4.8 `pool.yaml` gives the outputs of the spec. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/outputs.test.ts`
- [x] 4.9 `run-machine.yaml` holds one more run machine, equal to the pool's first where the values are, and the pool's starter and sign role reach it with no change. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/run-machine.test.ts`
- [x] 4.10 cfn-lint reports nothing on either template. Check: `sluice exec main -- moon run aws-codebuild:templates`
- [x] 4.11 cfn-nag reports nothing on either template, and each rule left out stands at its resource with a reason, which `test/names.test.ts` holds too. Check: `sluice exec main -- moon run aws-codebuild:security`
- [x] 4.12 `RegistryRoot`'s pattern takes only ECR's separators between two words, one of `.`, `_` and `__` or a run of `-`, with no dot in the first part, and `test/names.test.ts` holds a case for each that ECR refuses. `pool.yaml` stays within 51,200 bytes. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/names.test.ts`

## 5. The images' recipe

- [x] 5.1 `images/Dockerfile` holds the targets `run` and `tools` on AWS's own CodeBuild base, by its digest for each processor, each tool's archive an argument checked against its SHA-256 before it is unpacked (D9). `treefmt.nix` leaves the file out with its reason. The test reads the recipe's text. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/images.test.ts`

## 6. The script for a real account

- [x] 6.1 `prove.ts` reads its command line, asks AWS which account it reached and stops at another, stops at a stack or bucket of its name that stands already, makes its pool, and removes what it made also after a failure, naming what stays (D8). The tests' `aws` is a stand-in that fails on a call that it does not know. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/prove.test.ts`
- [x] 6.2 `prove.ts` holds points 1 to 9 as D8's table gives them, and counts a refusal only by AWS's code for it. Each point has a case that it is shown and one that it fails. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/prove-limits.test.ts`
- [x] 6.3 `prove.ts` holds points 10 to 12, each apply's start naming the installation and the branch whose policy declares it, 10 and 11 reading `not shown` with the option that they lack, and exits 0, 1, 2 and 3 as D8 says. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/prove-whole.test.ts`
- [x] 6.4 `README.md` in the project says how a team makes the two images, sets a pool up, fills the secret, lets a repository in, adds a run machine, updates and removes a pool and takes its name again, which point each account shows before its first use, and that the template is unproven until the script ran. No task reads it (`no-task-reads-markdown`), so its commands and names are the templates' and the script's own, read against them by whoever writes it. Check: `sluice exec main -- moon run root:component` holds the file to one side
- [x] 6.5 The case of a failure in the middle in `test/prove.test.ts` fails point 7's build alone, picked by the words `upload first`, which no other build holds. Check: `sluice exec main -- moon run aws-codebuild:test-files -- test/prove.test.ts`

## 7. The component

- [x] 7.1 `aws-codebuild:release-pool` and `aws-codebuild:release-run-machine` copy the two templates to `dist/`, by moon's system toolchain alone, with no layer's tag. `.config/timber.toml` declares the component `aws-codebuild` with its paths, prefix, outputs, projections and tasks, and `[signers.forge]` and `[acceptance]` hold the two tasks. `nix/tests/publish.nix` holds all of it, refuses any third component, and has the cases of the releases spec. Check: `sluice exec main -- moon run nix:test`
- [x] 7.2 `.config/sluice.toml` gives both tasks a place in the pool `forge` and the system `linux-x64`, and names them in each branch's `require` beside the flake's two, in force or as comments as those stand (D11). The rules test holds the four in `[place]` and `systems_for`. Check: `sluice exec main -- cargo test -p boomdrive --test rules every_branch_requires_the_layers_the_flakes_lists_and_a_versions_files`
- [x] 7.3 `cliff.toml` leaves `templates/**` out and gives a version tagged `aws-codebuild-v` its groups alone, the flake's notes unchanged byte for byte. `check-releases.sh` holds the three new cases of the releases spec: the template alone, a template version's notes, and the template in the flake's paths. Check: `sluice exec main -- moon run root:releases`
- [x] 7.4 The flake's paths and `exclude_paths` hold each tracked file once, the template's among the latter, and `check-component.sh`'s words name it. Check: `sluice exec main -- moon run root:component`
- [x] 7.5 `CLAUDE.md`, the root's `README.md` and the context of `openspec/config.yaml` name the template, its project, its component and its checks, where they name the flake's. Check: `sluice exec main -- check-openspec`
