//! `boomdrive-hosted`, the hosted control plane's implementation of the
//! control-plane interface, and the one crate that holds the runner's
//! protocol with it: one JSON Schema per version, under `protocol/`, and
//! the runner's types for its messages
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version).
//! It holds the hosted table, the host's key and its stores, a
//! partition's enrollment, each partition's connection, the cut of each
//! tool's answer to its copy, the checks of version 4's messages, and
//! `Hosted`, the `ControlPlane` over a partition's connection, which
//! [`open`] opens as a part for each partition; and the control plane's
//! forge tokens, which [`forge_tokens`] opens
//! (a-repositorys-forge-tokens-come-from-the-control-plane-of-its-account).

pub mod check;
pub mod connection;
pub mod copy;
pub mod enrollment;
pub mod forge_token;
pub mod key;
pub mod plane;
pub mod protocol;
pub mod table;

pub use enrollment::{Enrolled, Refusal};
pub use plane::{open, Hosted};

use std::path::Path;
use std::sync::Arc;
use table::Table;
use weir_resident::children::Run;

/// The hosted control plane's forge tokens, from the hosted table,
/// `table`, of the configuration file `file`, each partition's key read
/// from the host's own credential store, opened at each token asked; a
/// store that cannot be opened is said by each ask, which then asks
/// nothing (the-hosts-key-is-kept-only-in-the-hosts-credential-store;
/// a-repositorys-forge-tokens-come-from-the-control-plane-of-its-account).
/// It reads the table alone, and opens no store, socket or part. The
/// store's program runs through the runner's child call, `run`
/// (the-runners-processes-go-through-weir-residents-child-call).
pub fn forge_tokens(
    table: &toml::Table,
    file: &Path,
    run: Arc<dyn Run>,
) -> Result<Box<dyn boomdrive_control::ForgeTokens>, String> {
    let table = Table::read(table, file)?;
    Ok(Box::new(forge_token::Tokens::new(
        table,
        Box::new(move || key::store_for_host(run.clone())),
    )))
}

/// Enrolls the partition `label` of the hosted table, `table`, of the
/// configuration file `file`, with the one-time token `token` gives once
/// the partition and the store are found, keeping its key in the host's
/// own credential store, whose program runs through the runner's child
/// call, `run`
/// (the-hosts-key-is-kept-only-in-the-hosts-credential-store;
/// the-runners-processes-go-through-weir-residents-child-call).
pub fn enroll(
    table: &toml::Table,
    file: &Path,
    label: &str,
    token: impl FnOnce() -> Result<String, String>,
    run: Arc<dyn Run>,
) -> Result<Enrolled, Refusal> {
    let table = Table::read(table, file).map_err(Refusal::host)?;
    enrollment::enroll(
        &table,
        label,
        token,
        move || key::store_for_host(run),
        &machine(),
    )
}

/// The host's name, as its operating system gives it, which an
/// enrollment carries for the control plane to show.
fn machine() -> String {
    gethostname::gethostname().to_string_lossy().into_owned()
}
