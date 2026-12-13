//! The binary's cases: it reads the text on standard input, prints each
//! finding on a line and exits 1 where any stands, else 0 with no output
//! (each-release-names-each-tools-version-range).

use std::io::Write;
use std::process::{Command, Stdio};

/// The binary's exit code and standard output for `text` on its input.
fn run(text: &str) -> (Option<i32>, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_boomdrive-versions"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    child
        .stdin
        .take()
        .expect("its standard input")
        .write_all(text.as_bytes())
        .expect("the text is written");
    let output = child.wait_with_output().expect("the binary ends");
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("its output is UTF-8"),
    )
}

#[test]
fn ranges_that_hold_print_nothing() {
    let (code, out) = run(
        r#"{"boom":{"requires":">=0.38.0, <0.40.0","version":"0.39.0"},"rex":{"requires":">=0.1.0-preview.14, <0.2.0","version":"0.1.0-preview.14"}}"#,
    );
    assert_eq!(code, Some(0));
    assert_eq!(out, "");
}

#[test]
fn each_finding_is_a_line() {
    let (code, out) = run(
        r#"{"flume":{"requires":">=0.48.0, <0.53.0","version":"0.53.0"},"sluice":{"requires":"latest","version":"0.126.0"}}"#,
    );
    assert_eq!(code, Some(1));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(lines[0].starts_with("flume:"), "{out}");
    assert!(lines[1].starts_with("sluice:"), "{out}");
}
