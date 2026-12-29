# Proposal

## Why

A team can run its checks and its releases on AWS CodeBuild, in its own AWS account, only where the machine that runs its code can reach no key, and where whoever starts a build that signs can change nothing of it. Each team would have to find those limits for itself, and one gap lets a check sign its own pass. So boomdrive keeps one public template that holds them (`one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17`). sluice's and timber's halves of the pool are being built now, and each needs the template to run in.

## What Changes

- A CloudFormation template, `templates/aws-codebuild/pool.yaml`, makes a pool: a machine that runs checks, one that signs their results, one that releases, a door to start each, one bucket and two keys. `run-machine.yaml` beside it adds one more run machine to a pool.
- Computers start a door with names alone, and hold no right to start a build (`a-confined-executor-is-started-with-names-alone@64f5ab7b5ac8`).
- What a build made comes back in the pool's bucket, each file written once and by that build alone. No build holds a credential of a drive's store (`no-build-of-a-codebuild-pool-reaches-a-drives-store@d617226aa51a`).
- The template is a component of timber's policy beside the flake and the site, `aws-codebuild`, with versions of its own, tagged `aws-codebuild-v<version>`. A landing that changes only the template makes no version of the flake.
- The gate checks the template with cfn-lint and cfn-nag, and tests what each role may and may not do by the text of its policies. No check calls AWS.
- A script beside the template shows its twelve points in a real account that a person names. Nothing of this change runs it.
- A recipe beside the template makes the pool's two images. `RunImage` and `ToolsImage` have no default, since boomdrive publishes no image yet.
- The gate's rules test follows the settings: beside the site's file, each branch requires all four tasks that make the files of the flake and of the template, or none of them while they are off.

## Capabilities

### New Capabilities

- `aws-codebuild-pool`: the public template of a pool on AWS CodeBuild: its machines, doors, bucket, keys and roles, what each may do, its parameters and outputs, its images' recipe, and the script that shows it in a real account.

### Modified Capabilities

- `releases`: timber's policy declares the component `aws-codebuild`, with its own paths, prefix, outputs and tasks; the flake's paths and notes leave the template out; a version counts on the pool's verdict of each task that makes a file.
- `merge-gate`: the gate requires the template's two tasks with the flake's two, or none of the four, which are off now; the pool runs them; the static tasks hold the template's.

## Impact

- New: `templates/aws-codebuild/`, the moon project `aws-codebuild`, in TypeScript on bun.
- Changed: `.config/timber.toml`, `.config/sluice.toml`, `cliff.toml`, `check-component.sh`, `check-releases.sh`, `nix/tests/publish.nix`, `crates/boomdrive/tests/rules.rs`, `.moon/workspace.yml`, `treefmt.nix`, `devenv.nix`, `.gitignore`, `CLAUDE.md`, `README.md` and `openspec/config.yaml`.
- New tools in the shell: cfn-lint 1.43.3 and cfn-nag 0.8.10, from the pinned nixpkgs.
- Left out, each to be planned work before this lands: the images' build, their publishing and the two defaults; and the run of the proof in a real account.
- The runner, the flake's packages and its modules don't change. A host takes no step.
