//! Gives the program its tree id, BOOMDRIVE_TREE, and its build,
//! BOOMDRIVE_BUILD, by weir's one way to name a build
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
//! `a-rule-two-tools-apply-has-one-owner`). Cargo compiles every target of
//! a package again once its build script has run, so this package holds
//! the program alone.

fn main() {
    weir_git_tree::stamp(
        "BOOMDRIVE",
        &[
            "crates",
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
            ".prototools",
        ],
    );
}
