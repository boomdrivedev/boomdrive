## MODIFIED Requirements

### Requirement: The socket is flume host's own

The runner SHALL find flume host's socket as flume host makes it: `host-<key>.sock` in `$FLUME_USER_SCRATCH` where it is set, else in `flume-<uid>` under `/tmp` resolved, `<key>` the first 10 hex digits of the SHA-1 of flume's state folder, `$XDG_STATE_HOME/flume` or `~/.local/state/flume`, resolved. It SHALL take flume host's answer to its hello only where it names `protocol` 4, within ten seconds.

#### Scenario: The socket of a scratch home

- **WHEN** `XDG_STATE_HOME` names a folder holding `flume`, and `FLUME_USER_SCRATCH` names another folder
- **THEN** the socket is `host-<the first 10 hex digits of the SHA-1 of the resolved flume folder>.sock` in the second folder

#### Scenario: Another protocol

- **WHEN** flume host answers the hello with `protocol` 1, as flume host 0.38.3 does
- **THEN** the runner asks nothing on the connection, and Flume's status is unread, with words naming protocol 1 and protocol 4

#### Scenario: Protocol 4

- **WHEN** flume host answers the hello with `protocol` 4, then a document
- **THEN** the runner asks its status on the connection, and reads the document as Flume's status
