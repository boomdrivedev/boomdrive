//! `boomdrive-versions`: reads the text of a `versions.json` on standard
//! input with the `semver` crate, prints each finding on a line, and exits
//! 1 where any stands, else 0 with no output. nix:test runs it over the
//! tree's lib.versionsJson (each-release-names-each-tools-version-range).

use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut text = String::new();
    if let Err(error) = std::io::stdin().read_to_string(&mut text) {
        eprintln!("boomdrive-versions: standard input: {error}");
        return ExitCode::from(2);
    }
    match boomdrive_versions::read(&text) {
        Ok(_) => ExitCode::SUCCESS,
        Err(findings) => {
            for finding in findings {
                println!("{finding}");
            }
            ExitCode::from(1)
        }
    }
}
