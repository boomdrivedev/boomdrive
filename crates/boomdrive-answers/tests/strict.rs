//! What the check names, over a reader of the tests' own that refuses each
//! field it does not know.

use std::path::Path;

use boomdrive_answers::{check, Pair, Reader, Said, Tool};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Sends {
    head: u64,
    sends: Vec<Send>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Send {
    entry: u64,
    person: String,
}

/// Reads the answers to `sends` with [`Sends`]; `silent` gives no words of
/// why one does not read, as a reader that drops serde's.
struct Strict {
    silent: bool,
}

impl Reader for Strict {
    fn read(&self, folder: &Path) -> Result<Vec<Said>, String> {
        let entries = std::fs::read_dir(folder.join("sends")).map_err(|e| e.to_string())?;
        Ok(entries
            .map(|entry| {
                let entry = entry.expect("an entry");
                let text = std::fs::read_to_string(entry.path()).expect("an answer");
                let refused = serde_json::from_str::<Sends>(&text).err();
                Said {
                    file: format!("sends/{}", entry.file_name().to_string_lossy()),
                    refused: refused.map(|error| match self.silent {
                        true => "it does not read".to_owned(),
                        false => error.to_string(),
                    }),
                }
            })
            .collect())
    }
}

/// What the check says of a folder whose one answer to `sends` is `answer`,
/// for a reader of `sends` and `commands`.
fn found(answer: &Value, silent: bool, commands: &[&str]) -> Vec<String> {
    let folder = tempfile::tempdir().expect("a folder");
    std::fs::create_dir(folder.path().join("sends")).expect("the command's folder");
    std::fs::write(folder.path().join("sends/two.json"), answer.to_string()).expect("the answer");
    let tool = |name: &str, version: &str| Tool {
        name: name.to_owned(),
        version: version.to_owned(),
    };
    let pair = Pair {
        tool: tool("boom", "0.48.0"),
        reader: tool("page", "1.2.0"),
        commands: std::iter::once("sends")
            .chain(commands.iter().copied())
            .map(str::to_owned)
            .collect(),
    };
    check(&pair, folder.path(), &Strict { silent })
        .expect("the check ends")
        .iter()
        .map(|finding| finding.to_string())
        .collect()
}

fn answer() -> Value {
    json!({"head": 9, "sends": [
        {"entry": 3, "person": "ada"},
        {"entry": 8, "person": "bo"},
    ]})
}

#[test]
fn an_answer_that_reads_gives_no_finding() {
    assert_eq!(found(&answer(), false, &[]), Vec::<String>::new());
}

/// One field more in what a tool prints is named with the tool, the reader,
/// the file and its place, whether the reader's words name it or not.
#[test]
fn a_made_up_field_that_a_strict_reader_refuses_is_named() {
    let mut more = answer();
    more["sends"][1]["mood"] = json!("glad");
    let named = "page 1.2.0 does not read sends/two.json of boom 0.48.0, at the field sends[].mood";
    let said = found(&more, true, &[]);
    assert_eq!(said, [format!("{named}: it does not read")]);
    let said = found(&more, false, &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with(&format!("{named}: unknown field `mood`")),
        "{said:?}"
    );
}

/// A field that the tool no longer prints is named by the reader's words,
/// and one that names none is told as such.
#[test]
fn a_field_that_lacks_is_named_by_the_readers_words() {
    let mut less = answer();
    less.as_object_mut().expect("an object").remove("head");
    let named = "page 1.2.0 does not read sends/two.json of boom 0.48.0, ";
    let said = found(&less, false, &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with(&format!("{named}at the field head: missing field `head`")),
        "{said:?}"
    );
    assert_eq!(
        found(&less, true, &[]),
        [format!("{named}and names no field: it does not read")]
    );
}

#[test]
fn a_command_with_no_answer_is_named() {
    assert_eq!(
        found(&answer(), false, &["wait"]),
        ["page 1.2.0 does not read wait of boom 0.48.0, and names no field: the folder holds no answer to it"]
    );
}
