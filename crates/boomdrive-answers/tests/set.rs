//! Each reader of the set over the answers that the set's own tools print:
//! the reader is its tool's own, built from the source that the set pins,
//! and each answer is the printing tool's own bytes. A move of either pin
//! runs it again, so a set whose tools do not read each other fails here,
//! before it reaches a host.

mod common;

use boomdrive_answers::{check, Finding, Pair, Program};
use common::{boom, given, pinned};
use serde_json::Value;
use std::path::Path;

/// What the check finds of the set's Flume over the answers in `folder` of
/// the set's Boom.
fn flume_over(folder: &Path) -> Vec<Finding> {
    let (tool, _) = pinned("boom");
    let (reader, _) = pinned("flume");
    let program = Program {
        path: given("BOOMDRIVE_SET_FLUME_READS_BOOM").into(),
        printed_by: tool.version.clone(),
    };
    let commands = ["query", "sends", "wait"].map(str::to_owned).to_vec();
    let pair = Pair {
        tool,
        reader,
        commands,
    };
    check(&pair, folder, &program).expect("the check ends")
}

fn of_the_sets_boom() -> boom::Answers {
    let (_, source) = pinned("boom");
    boom::answers(Path::new(&given("BOOMDRIVE_SET_BOOM")), &source)
}

#[test]
fn flume_reads_each_answer_of_boom() {
    let answers = of_the_sets_boom();
    let said: Vec<String> = flume_over(answers.folder())
        .iter()
        .map(|finding| finding.to_string())
        .collect();
    assert!(said.is_empty(), "{}", said.join("\n"));
}

/// Flume's reader takes a field that it does not know, and not an answer
/// that lacks one it needs, so the test above fails for a real loss.
#[test]
fn flume_does_not_read_a_send_with_no_entry() {
    let answers = of_the_sets_boom();
    let sends = answers.folder().join("sends");
    let file = std::fs::read_dir(&sends)
        .expect("the answers to sends")
        .map(|entry| entry.expect("an entry").path())
        .find(|path| {
            let text = std::fs::read_to_string(path).expect("an answer");
            let answer: Value = serde_json::from_str(&text).expect("JSON");
            answer["sends"].get(0).is_some()
        })
        .expect("an answer that holds a send");
    let text = std::fs::read_to_string(&file).expect("the answer");
    let changed = tempfile::tempdir().expect("a folder");
    let write = |command: &str, name: &str, text: &str| {
        let of = changed.path().join(command);
        std::fs::create_dir_all(&of).expect("the command's folder");
        std::fs::write(of.join(name), text).expect("the answer");
    };
    let mut more: Value = serde_json::from_str(&text).expect("JSON");
    more["sends"][0]["mood"] = "glad".into();
    write("sends", "more.json", &more.to_string());
    let mut less = more;
    less["sends"][0]
        .as_object_mut()
        .expect("a send")
        .remove("entry");
    write("sends", "less.json", &less.to_string());

    let findings = flume_over(changed.path());
    let of_sends: Vec<&Finding> = findings
        .iter()
        .filter(|finding| finding.file.starts_with("sends/"))
        .collect();
    assert_eq!(of_sends.len(), 1, "{findings:?}");
    assert_eq!(of_sends[0].file, "sends/less.json");
    assert_eq!(of_sends[0].tool.name, "boom");
    assert_eq!(of_sends[0].reader.name, "flume");
}
