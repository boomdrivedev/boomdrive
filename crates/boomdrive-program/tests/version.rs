//! The program built and run: it names the tree id and the build that its
//! build script gave, and no version
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

use std::process::Command;

#[test]
fn the_program_names_its_tree_and_its_build() {
    for flag in ["--version", "-V"] {
        let output = Command::new(env!("CARGO_BIN_EXE_boomdrive"))
            .arg(flag)
            .output()
            .expect("boomdrive runs");
        assert_eq!(output.status.code(), Some(0), "{flag}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            concat!(
                "boomdrive tree ",
                env!("BOOMDRIVE_TREE"),
                ", built by ",
                env!("BOOMDRIVE_BUILD"),
                "\n"
            ),
            "{flag}"
        );
    }
}
