//! The cases of the library's read of a `versions.json`: each scenario of
//! the requirement `The semver crate reads each tool's version and range`
//! (each-release-names-each-tools-version-range), and the property that a
//! range from a version to its next breaking release holds that version.

use boomdrive_versions::read;
use proptest::prelude::*;
use serde_json::json;

/// The findings of a read of `value`'s text, none where it reads.
fn findings(value: serde_json::Value) -> Vec<String> {
    match read(&value.to_string()) {
        Ok(_) => Vec::new(),
        Err(findings) => findings,
    }
}

/// One finding, holding each of `words`.
fn one(found: &[String], words: &[&str]) {
    assert_eq!(found.len(), 1, "{found:?}");
    for word in words {
        assert!(found[0].contains(word), "{found:?} names no {word:?}");
    }
}

#[test]
fn a_range_that_does_not_hold_the_sets_version() {
    let found = findings(json!({
        "flume": { "version": "0.53.0", "requires": ">=0.48.0, <0.53.0" },
    }));
    one(&found, &["flume", ">=0.48.0, <0.53.0", "0.53.0"]);
}

#[test]
fn what_is_no_range() {
    let found = findings(json!({
        "sluice": { "version": "0.126.0", "requires": "latest" },
    }));
    one(&found, &["sluice", "latest"]);
}

#[test]
fn what_is_no_version() {
    let found = findings(json!({
        "timber": { "version": "v0.16.0", "requires": ">=0.15.0, <0.17.0" },
    }));
    one(&found, &["timber", "v0.16.0"]);
}

#[test]
fn a_key_other_than_version_and_requires() {
    let found = findings(json!({
        "boom": { "version": "0.39.0", "requires": ">=0.38.0, <0.40.0", "minimum": "0.38.0" },
    }));
    one(&found, &["boom", "minimum"]);
}

#[test]
fn a_tool_with_no_range() {
    let found = findings(json!({ "herdr": { "version": "0.9.5" } }));
    one(&found, &["herdr", "requires"]);
}

#[test]
fn a_prerelease_in_its_range() {
    let read = read(
        &json!({
            "rex": { "version": "0.1.0-preview.14", "requires": ">=0.1.0-preview.14, <0.2.0" },
        })
        .to_string(),
    )
    .expect("rex's prerelease is in its range");
    assert_eq!(read["rex"].version.to_string(), "0.1.0-preview.14");
}

#[test]
fn each_tool_is_named_once() {
    let found = findings(json!({
        "boom": { "version": "0.39.0", "requires": ">=0.38.0, <0.40.0" },
        "flume": { "version": "0.53.0", "requires": ">=0.48.0, <0.53.0" },
        "sluice": { "version": "0.126.0", "requires": "latest" },
    }));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].starts_with("flume:"), "{found:?}");
    assert!(found[1].starts_with("sluice:"), "{found:?}");
}

#[test]
fn what_is_no_object_of_tools() {
    one(&findings(json!(["boom"])), &["versions.json"]);
    one(&findings(json!({})), &["versions.json", "no tool"]);
    one(&findings(json!({ "boom": "0.39.0" })), &["boom"]);
}

/// The next breaking release after `major.minor.patch`, as Cargo counts
/// it: the next minor while the major is 0, else the next major.
fn next_breaking(major: u64, minor: u64) -> String {
    if major == 0 {
        format!("0.{}.0", minor + 1)
    } else {
        format!("{}.0.0", major + 1)
    }
}

proptest! {
    /// Every version is held by the range from an older or equal release
    /// to its next breaking release, and by no range that ends below it.
    #[test]
    fn a_range_to_the_next_breaking_release_holds_its_version(
        major in 0u64..4,
        minor in 0u64..200,
        patch in 0u64..20,
        below in 0u64..20,
    ) {
        let version = format!("{major}.{minor}.{patch}");
        let low = format!("{major}.{minor}.{}", patch.saturating_sub(below));
        let held = json!({
            "tool": { "version": version, "requires": format!(">={low}, <{}", next_breaking(major, minor)) },
        });
        prop_assert_eq!(findings(held), Vec::<String>::new());
        let below_it = json!({
            "tool": { "version": version, "requires": format!(">={low}, <{version}") },
        });
        let found = findings(below_it);
        prop_assert_eq!(found.len(), 1);
        prop_assert!(found[0].contains("tool") && found[0].contains(&version));
    }
}
