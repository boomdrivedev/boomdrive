# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it.

## 1. The licenses and the manifests

- [x] 1.1 `LICENSE-MIT` holds the MIT license under the line `Copyright (c) 2026 MadSwan LLC`, and `LICENSE-APACHE` the Apache License, Version 2.0, each byte for byte boom's; `treefmt.nix` excludes both by name. True when `sluice exec main -- moon run root:format` passes.
- [x] 1.2 The Cargo workspace's `license` is `MIT OR Apache-2.0`, and each crate takes it with `license.workspace = true`; the `meta.license` of `boomdrive`, `boomdrive-launcher` and `herdr-plugins` lists `mit` and `asl20`; `site/package.json` and `site-address/package.json` state `MIT OR Apache-2.0`. True when `sluice exec main -- moon run boomdrive:typecheck nix:lint nix:typecheck root:format` passes.

## 2. The licenses of the runner's crates

- [x] 2.1 devenv.nix puts cargo-deny 0.20.2 in the shell, asserted of nixpkgs' build, and `check-toolchain.sh` holds it to that version. True when `sluice exec main -- moon run root:toolchain` passes.
- [x] 2.2 `deny.toml` lists the licenses that leave boomdrive free and reads every target and every feature; `root:licenses` runs `cargo deny --offline --locked --workspace check licenses` with `deny.toml`, `Cargo.toml`, `Cargo.lock` and each crate's `Cargo.toml` among its inputs, tagged `check-fast` and `check-static`. True when `sluice exec main -- moon run root:licenses` passes, and fails with a copy of `deny.toml` that lists no `Unicode-3.0`.
- [x] 2.3 The rules test names `root:licenses` among the static tasks. True when `sluice exec main -- moon run boomdrive:test-files -- --test rules` passes.

## 3. The words

- [x] 3.1 The README's license section names the two licenses and MadSwan LLC; `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and `git commit -s`; `CLAUDE.md` and `.moon/workspace.yml` name `root:licenses` among the static tasks. True when `sluice exec main -- moon run root:format` passes.

## 4. The gate

- [x] 4.1 Run `root:format`, `root:workflow`, `root:licenses`, `root:toolchain`, `root:specs`, `root:changes`, `root:versions`, each crate's `format`, `lint` and `typecheck`, `nix:format`, `nix:lint`, `nix:typecheck`, `site:check` and `site-address:format` through `sluice exec main`.
