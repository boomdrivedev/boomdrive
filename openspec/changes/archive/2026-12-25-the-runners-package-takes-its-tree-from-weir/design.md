# Design

## Context

See proposal.md for why. Today `crates/boomdrive` holds the runner's library, its program `src/main.rs`, its tests and `build.rs`. `build.rs` takes `BOOMDRIVE_REVISION` where it is given, else HEAD's commit, and `src/version.rs` holds the answer as constants of the library. The package `nix/packages/boomdrive.nix` works the tree out in a derivation of its own, `boomdrive-tree`.

weir at `b3a12ed09e39a29def2a326c390894f74bc5ea65`, its v0.13.0, holds `crates/weir-git-tree`:

- `stamp("<NAME>", &[<paths>])`, a build script's one call. It gives the program `<NAME>_TREE` and `<NAME>_BUILD`, takes the id from `<NAME>_TREE` where that is given, else from the checkout, else names the build `unknown`, and refuses text that is no tree id.
- `source-tree.sh <folder>`, which prints the same id for a flake's source inside a Nix build.

This design relies on these claims:

- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@96349d88f992`, the newest accepted version: a program names its root tree and its build, and is a package of its own that hands the id to its library as a value.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: weir owns the way, and the runner takes it at a revision that it names.
- `a-tool-reads-its-version-from-the-package-that-installed-it@aaa7de0c898b`, the newest accepted version: the form of `--version`, where no installer wrote a version.
- `each-pin-on-main-is-on-its-dependency-channel@b1867a6e4b5f`: see the pin below.
- `each-part-is-a-moon-project`, `one-task-per-check` and `each-tools-tests-run-under-cargo-nextest`: the form of the new crate.
- `a-test-tasks-key-changes-only-with-what-its-tests-read`: no test reads this repository's HEAD.
- `a-host-has-no-runner`: what the boot can compare.

## Goals / Non-Goals

**Goals:**

- One id for one set of files, from cargo and from Nix, by one owner's code.
- The fewest files moved, since other work changes `crates/boomdrive` at the same time.

**Non-Goals:**

- A move of any other crate of weir. A newer weir refuses the older form of the policy's rules.
- A reader of `boomdrive.version`. No installer writes that file for the runner: crew's flake takes the package as this flake builds it. The rule has a tool print its tree and its build alone where there is no such file, and that is what the runner prints.
- A change of what the boot compares for the set's own tools.

## Decisions

### `weir-git-tree` is taken alone, at weir's v0.13.0

`Cargo.toml` names it in `[workspace.dependencies]` at `b3a12ed09e39a29def2a326c390894f74bc5ea65`, beside weir's other crates at their revision. Cargo takes one repository at two revisions as two sources. The crate has no dependency, so `Cargo.lock` gains its one entry and nothing that follows it. `nix/packages/git-crates.nix` gains `weir-git-tree-0.0.0`, with that revision and the hash of weir's tree there, `sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=`, as timber's own flake holds it.

The revision is the commit of a release, v0.13.0, so the pin is on a version that weir published, and departs from no rule.

- Not taken: every crate of weir at the newer revision. It would change how the runner reads policies, which is no part of this work.

### The program is a new package, and the library keeps its folder

| Package | Holds |
|---|---|
| `crates/boomdrive-program` | `build.rs`, `src/main.rs`, one test, and the program named `boomdrive` |
| `crates/boomdrive` | the library with the command line, every test of today, and the example `boomdrive` |

`build.rs`, whole but for its comment:

```rust
fn main() {
    weir_git_tree::stamp(
        "BOOMDRIVE",
        &["crates", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".prototools"],
    );
}
```

`src/main.rs`, whole but for its comment:

```rust
fn main() -> std::process::ExitCode {
    boomdrive::command::main(boomdrive::version::Build {
        tree: env!("BOOMDRIVE_TREE"),
        built_by: env!("BOOMDRIVE_BUILD"),
    })
}
```

The command line of today's `main.rs`, with its unit tests, becomes the library's module `command`. `crates/boomdrive/build.rs`, `crates/boomdrive/build/revision.rs` and the tests of it in `src/version.rs` go: weir's crate holds that logic and its tests. So the `running` spec's scenarios of a build given its id, in a checkout and outside one are proved by weir's tests at the pinned revision, with this repository's test that the build script is weir's one call.

- Not taken: the library in a crate `boomdrive-command`, as weir and timber have it. The rule asks for the program's package alone, and either layout keeps it. That one renames some 90 files that other work is changing, and the paths that the specs, the rules test and the moon tasks name.
- Not taken: `weir_git_tree::stamp` in `crates/boomdrive/build.rs` as the package stands. The library would share a package with the build script that reads the id, which the rule names as a break, and each commit would compile the library and link some 50 tests again.

### The id reaches the library as a value

`boomdrive::version` holds `Build { tree, built_by }`, a `Copy` value of two `&'static str`, and gives from it the words `tree <id>, built by <build>`. No constant of the library names a build. The value goes from `command::main` by argument to each place that names the runner:

- clap's `--version` and `-V`;
- the line that `boomdrive run` starts with, and the hello of a control pass, by the `Runner` that `run::main` starts, as `boomdrive tree <id>, built by <build>`;
- the hello to flume host, `boomdrive/<id>`, by each function of `flume_host` that opens a connection: a status ask, a give and a subscription.

- Not taken: a variable of the process that `main` sets once. A test could not give two values in one process, and a missed set would be found only as the program runs.

A test gives a value of its own. The tests that start the program start the example `crates/boomdrive/examples/boomdrive.rs`, whose `main` hands the library the empty tree's id, `4b825dc642cb6eb9a060e54bf8d69288fbee4904`, and `rustc 0.0.0 for a-test`. A test finds it in the folder `examples` beside the tests' own. cargo-nextest builds a package's examples for the whole suite and not for a run narrowed to one test file, so the task `boomdrive:test-files` depends on a task `boomdrive:examples` that builds them. `boomdrive:count` runs `tests/parts.rs`, which starts no program.

### The package runs weir's script from the vendored crate

```nix
nativeBuildInputs = [ rustPlatform.bindgenHook gitMinimal ];
preBuild = ''
  BOOMDRIVE_TREE=$(sh "$cargoDeps/weir-git-tree-0.0.0/source-tree.sh" ${source})
  export BOOMDRIVE_TREE
'';
```

`source` is `self.outPath`, the flake's whole source, as today, and `cargoBuildFlags` names `boomdrive-program`. The derivation `boomdrive-tree` and the package's attribute `tree` go. The script and the crate come from the one revision that `Cargo.lock` names, so there is no second pin.

The id does not change for the same files. Both ways give every file of the source to git with `add --all --force` in an empty SHA-1 repository, under no configuration, and print `write-tree`'s id. `nix:tree` holds the built runner's id to git's own `rev-parse <commit>^{tree}`, as it does today.

- Not taken: keeping `tree` as a derivation that runs weir's script. Its one reader is `nix:tree`, which reads the id from the built runner.

### What the boot compares for the runner

Nothing. `nix/boot.nix` runs `--version` of each tool that the modules install on the box, and holds the answer to the commit of the tool's pin, from the list `revisions` in `flake.nix`, for the six tools whose program names its commit. The runner is in neither list. The box runs no runner (`a-host-has-no-runner`), and the runner is built from this tree and is no input of the lock, so it has no pin to compare. Its name is held by `nix:tree` instead, which compares the built runner's `--version` with git's tree of the commit that it was built at. The comment over `revisions` in `nix/boot.nix` says so.

A tool of the set that starts to name its tree fails the boot at the move of its pin, since its answer then holds no commit. That move takes the tool out of `revisions` and gives the boot the tree to compare. It belongs to the change that moves the pin.

### `nix:tree` is in no layer

`nix:tree` builds the runner with Nix. Every branch's gate requires `check-fast`, and no gate builds a package of the flake (`the-flakes-merge-gate-builds-each-system-and-boots`). So the task carries no tag, and is run by its name through sluice.

## Risks / Trade-offs

- [A reader looks for `boomdrive revision`] → crew's, Flume's and the cloud's sources hold no reader of those words. The protocol gives `runner_version` as text of any form.
- [A build after an edit of a document, not committed, names the tree before the edit] → The runner's code is the same, and the next commit names it. The build script watches HEAD and the files under its paths alone.
- [A test starts an example that a narrowed run did not build] → `boomdrive:test-files` builds the examples first, and a test that finds none says which file is missing.
- [nixpkgs changes the layout of `$cargoDeps`] → The package's build fails at the missing file, and gives no wrong id.
- [Another change edits `crates/boomdrive/src/main.rs` at the same time] → That is the one source file that moves, so the merge has one place to look.

## Migration Plan

The change lands as one. Nothing is stored, so going back is a revert. A host takes the runner with its next move of the flake, and does no step by hand.
