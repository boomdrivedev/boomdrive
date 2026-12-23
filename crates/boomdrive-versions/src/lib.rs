//! A release's `versions.json`, read with the `semver` crate: each tool of
//! the set to its `version` in the set and `requires`, the range of its
//! versions that the set runs with, in Cargo's version-requirement syntax
//! (each-release-names-each-tools-version-range). No code of the tree
//! parses a range by hand; this crate hands each range to `semver`.

use std::collections::BTreeMap;

use semver::{Version, VersionReq};
use serde::Deserialize;
use serde_json::Value;

/// One tool of the file, as the `semver` crate reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    /// The tool's version in the set.
    pub version: Version,
    /// The range of the tool's versions that the set runs with.
    pub requires: VersionReq,
}

/// One tool's object as the file writes it, before `semver` reads it:
/// the two keys alone.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    version: String,
    requires: String,
}

/// The tools of the text of a `versions.json`, by name, where each tool's
/// object holds the keys `version` and `requires` alone, the `semver`
/// crate reads its version as a version and its range as a requirement,
/// and the range holds the version. Otherwise each finding, one for each
/// such tool, naming the tool and what it found, or one for a text that
/// is no JSON object of tools.
pub fn read(text: &str) -> Result<BTreeMap<String, Tool>, Vec<String>> {
    let objects: BTreeMap<String, Value> = serde_json::from_str(text)
        .map_err(|error| vec![format!("versions.json is no JSON object of tools: {error}")])?;
    if objects.is_empty() {
        return Err(vec!["versions.json names no tool".to_owned()]);
    }
    let mut tools = BTreeMap::new();
    let mut findings = Vec::new();
    for (name, object) in objects {
        match tool(&name, object) {
            Ok(tool) => {
                tools.insert(name, tool);
            }
            Err(finding) => findings.push(finding),
        }
    }
    if findings.is_empty() {
        Ok(tools)
    } else {
        Err(findings)
    }
}

/// One tool's object, or the finding that names it and what it found.
fn tool(name: &str, object: Value) -> Result<Tool, String> {
    let written: Written = serde_json::from_value(object).map_err(|error| {
        format!("{name}: its object is not `version` and `requires` alone: {error}")
    })?;
    let version = Version::parse(&written.version).map_err(|error| {
        format!(
            "{name}: its version {:?} is no SemVer version: {error}",
            written.version
        )
    })?;
    let requires = VersionReq::parse(&written.requires).map_err(|error| {
        format!(
            "{name}: its range {:?} is no range the semver crate reads: {error}",
            written.requires
        )
    })?;
    if !requires.matches(&version) {
        return Err(format!(
            "{name}: its range {:?} does not hold the set's {name} {version}",
            written.requires
        ));
    }
    Ok(Tool { version, requires })
}
