//! The runner's program with a fixed build, which the library's tests
//! start: its tree is git's empty tree, so no commit builds it again
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
//! The program that a host runs is the package `boomdrive-program`.

fn main() -> std::process::ExitCode {
    boomdrive::command::main(boomdrive::version::Build {
        tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        built_by: "rustc 0.0.0 for a-test",
    })
}
