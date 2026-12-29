//! What the runner says of itself, in place of any version: the root tree
//! its program was built from and the build that made it
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
//! The library names no build of its own: the program hands it a [`Build`],
//! and each place that names the runner is given that value.

use std::fmt;

/// The build of the program that runs, as the program hands it to the
/// library. It prints as what `boomdrive --version` prints after the name:
/// `tree <id>, built by <build>`, and no version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Build {
    /// git's id of the root tree the program was built from, or `unknown`.
    /// A host holding two builds tells them apart by it.
    pub tree: &'static str,
    /// The build that made the program's bytes: the compiler's `rustc -V`
    /// and the target.
    pub built_by: &'static str,
}

impl fmt::Display for Build {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tree {}, built by {}", self.tree, self.built_by)
    }
}
