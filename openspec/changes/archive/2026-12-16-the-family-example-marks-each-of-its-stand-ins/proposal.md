# Proposal

## Why

The family's example, `examples/claim-to-main.sh`, takes four steps in place of pieces of the family that are not built yet, and only one of them, the launch by hand, says so. A person who runs it, or reads its page, takes the other three for the way the family works. Each of the four should say that it stands in, what replaces it, and the claim that the replacement follows, so the example teaches the design and not its gaps.

## What Changes

- The script marks each of its four stand-ins where it takes it, with a comment and one line of output that starts `stand-in: `. Each mark names the step that replaces it and the claim it follows:
  - `--drive local` on each boom and Rollway command, where each tool takes the host's default drive (`a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082`);
  - `--key` on each act that the person's key signs, where the person names their key once, in timber's key store (`timbers-key-store-decides-which-key-signs@3c79a1fb881d`);
  - a draft of the plan handed to `rollway propose`, where a planning run proposes from the accepted claims (`a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets@d65d32e41037`, the accepted version that supersedes `a-planning-run-is-one-kind-whose-stages-climb-the-ladder@af07e2abcd40`);
  - `flume launch` by hand, where Rollway asks Flume to run each unit (`flume-never-names-a-bolt@a9ad73ec942e`).
- The launch's stand-in line takes the place of the line that says Rollway takes the step itself.
- `examples/README.md` marks each stand-in at the step that takes it, and lists the four in one table, each with the step that replaces it and its claim.
- The script's test proves the four lines, each under its step's heading and before the command that it marks.
- No command, flag, store or step of the run changes, and the help stays as it is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `family-example`: the run and its page mark each of the four stand-ins; the launch's line about Rollway becomes the launch's stand-in mark.

## Impact

- `examples/claim-to-main.sh`: four `stand-in: ` lines with their comments, the launch's line among them.
- `examples/check-claim-to-main.sh`: one scenario for the four lines, and the launch's scenario reads Rollway from the launch's stand-in line.
- `examples/README.md`: a mark at each step and a table of the four.
- No case of `examples/cases/usage/` changes, since the help does not.
- No crate, module, package or other project changes, and no release of boom, Rollway, Flume, sluice or timber is needed.
