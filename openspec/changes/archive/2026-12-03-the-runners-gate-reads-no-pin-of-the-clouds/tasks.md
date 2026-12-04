# Tasks

## 1. The gate reads no pin of the cloud's

- [x] 1.1 `crates/boomdrive-hosted/check-cloud-protocol.sh` and `test-cloud-protocol.sh` are deleted, and `crates/boomdrive-hosted/moon.yml` holds no task `cloud-protocol` or `cloud-protocol-checks` (Decision 1). True when `devenv shell -- moon query tasks --project boomdrive-hosted` lists neither.
- [x] 1.2 `crates/boomdrive-hosted/protocol/README.md` names no pin of the cloud's, and `.config/sluice.toml` names no check that reaches past the host and keeps `network = true` (Decision 2). True when `grep -rn "cloud-protocol\|pin.json" crates/boomdrive-hosted .config` finds nothing.

## 2. The gate

- [x] 2.1 The projects' tasks pass. True when `sluice exec main -- moon run boomdrive-hosted:format boomdrive-hosted:lint root:specs root:changes` passes.
