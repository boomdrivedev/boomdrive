//! `boomdrive`, the runner on each host: the program over the library's
//! command line, which it hands the tree id and the build that its build
//! script gave.

fn main() -> std::process::ExitCode {
    boomdrive::command::main(boomdrive::version::Build {
        tree: env!("BOOMDRIVE_TREE"),
        built_by: env!("BOOMDRIVE_BUILD"),
    })
}
