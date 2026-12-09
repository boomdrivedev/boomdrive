## ADDED Requirements

### Requirement: A folder whose clone records another repository is named as that repository's clone

Where the folder at a configured repository's container is a bare repository that records, under `boomdrive.address`, another repository's address than the container's, ignoring case, the pass SHALL name it `<owner>/<name>: left: <folder> is a clone the runner made of <other>, so none is made`, and leave it as a folder the runner did not make. No move SHALL be followed (`the-runner-reports-each-repository-it-leaves-and-why`).

#### Scenario: A clone of a repository that moved

- **WHEN** `<data>/repositories/example/app` holds a bare repository `app.git` whose own git config records `boomdrive.address` as `elsewhere/app`, and `example/app` is configured
- **THEN** the pass says `example/app: left: <data>/repositories/example/app is a clone the runner made of elsewhere/app, so none is made`, makes no clone and no view of `example/app`, fetches nothing into the folder, and its config still records `boomdrive.address` as `elsewhere/app`

#### Scenario: A folder that records no address

- **WHEN** `<data>/repositories/agentplot/flume` holds a bare repository `flume.git` whose own git config records no `boomdrive.address`, and `agentplot/flume` is configured
- **THEN** the pass says `agentplot/flume: left: <data>/repositories/agentplot/flume is not a clone the runner made, so none is made`, and makes no clone and no view of `agentplot/flume`
