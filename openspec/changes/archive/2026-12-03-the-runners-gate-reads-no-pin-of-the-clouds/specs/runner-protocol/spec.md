## REMOVED Requirements

### Requirement: The gate refuses a runner that offers a version the cloud's main does not speak

**Reason**: boomdrive-cloud's `main` no longer holds `workers/control-plane/runner-protocol/pin.json`: a host has no runner, so the cloud pins no runner's protocol (`a-host-has-no-runner`; boomdrive-cloud's change `the-cloud-drops-the-runners-path`). The claim the check held, `the-runner-and-the-cloud-share-a-protocol-version`, has no accepted version, and `the-cloud-leads-each-stores-schema` supersedes `the-cloud-leads-the-runners-protocol`.

**Migration**: None. The gate runs no check against the cloud's `main`. A runner already released keeps speaking the version its `spoken.json` marks.
