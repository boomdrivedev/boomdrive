//! `boomdrive`, the runner on each host: the program over the library's
//! command line, which it hands its build.

fn main() -> std::process::ExitCode {
    boomdrive::command::main(boomdrive::version::Build {
        tree: env!("BOOMDRIVE_REVISION"),
        built_by: env!("BOOMDRIVE_BUILD"),
    })
}
