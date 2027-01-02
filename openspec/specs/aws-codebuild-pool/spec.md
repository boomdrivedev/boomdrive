# aws-codebuild-pool Specification

## Purpose
The public template by which a team makes a pool on AWS CodeBuild in its own account: machines that check, one that signs and one that releases, kept apart from one another, with what each may do, how a computer starts them, and how the whole is shown to hold.

## Requirements

### Requirement: The template is a moon project of its own

`templates/aws-codebuild/` SHALL be the moon project `aws-codebuild`, in TypeScript, with one task for each check: `format`, `lint`, `typecheck`, `templates`, `security`, `size`, `workflow` and `test` (`each-part-is-a-moon-project`, `one-task-per-check`). Its packages SHALL be installed with no network, and no task of it SHALL call AWS.

#### Scenario: The project's tasks

- **WHEN** the boomdrive crate's rules test reads `.moon/workspace.yml` and `templates/aws-codebuild/moon.yml`
- **THEN** the project `aws-codebuild` holds those eight tasks, each with the tool's pins among its inputs, `test` tagged `check-unit` and `check-subcutaneous` and each other `check-static` alone

#### Scenario: No task calls AWS

- **WHEN** `aws-codebuild:test` runs
- **THEN** each `aws` that a test starts is the stand-in of the tests, and a call that the stand-in does not know fails the test

#### Scenario: The tasks that need a container daemon

- **WHEN** the boomdrive crate's rules test reads `templates/aws-codebuild/moon.yml`
- **THEN** `images` and `images-try` carry no layer's tag, and neither is cached

### Requirement: Two templates make the whole pool

`pool.yaml` SHALL make a whole pool with its first run machine, and `run-machine.yaml` SHALL add one run machine to a pool that stands. Each SHALL be a CloudFormation template that cfn-lint passes with no error and no warning, and that cfn-nag passes with no failure and no warning. A rule of cfn-nag that a resource leaves out SHALL be named at that resource with its reason.

#### Scenario: The templates' check

- **WHEN** `aws-codebuild:templates` runs
- **THEN** cfn-lint reads both templates and reports nothing

#### Scenario: The security check

- **WHEN** `aws-codebuild:security` runs
- **THEN** cfn-nag reads both templates and reports no failure and no warning

#### Scenario: A rule left out with no reason

- **WHEN** a copy of `pool.yaml` leaves out a rule of cfn-nag and gives no reason
- **THEN** the test names the resource and the rule

### Requirement: Each template fits in one call

CloudFormation takes a template of 51,200 bytes at most in a call, and the guide and `prove.ts` send each template so. `aws-codebuild:size` SHALL fail each template of the project that has more than 50,000 bytes, and SHALL say its size, CloudFormation's limit and what to do. It SHALL fail, by its name, a template that it can't read or that is empty, and a folder that holds none (`a-gate-check-fails-what-it-cannot-read@8591711fbf84`).

#### Scenario: A template that grew

- **WHEN** a template has 50,001 bytes
- **THEN** the check fails, and names the template, its size, the limit of 51,200 bytes and what to shorten

#### Scenario: A template that can't be read

- **WHEN** a folder of the name `pool.yaml` stands beside a good `run-machine.yaml`
- **THEN** the check names `pool.yaml` with the fault, judges `run-machine.yaml`, and fails

### Requirement: Every name follows from the pool's name

Each thing of the pool SHALL have the name that sluice and timber work out from `PoolName`: the projects and their doors `<pool>-run-<runner>`, `<pool>-sign` and `<pool>-release`, the bucket `<pool>-<account>-<region>`, the role `<pool>-starter`, the aliases `alias/<pool>-checks` and `alias/<pool>-versions`, and the secret `<pool>/forge-app`. The first run machine's runner SHALL be its `System`.

#### Scenario: The names of acme-pool

- **WHEN** the test fills in `pool.yaml` for the pool `acme-pool`, the system `linux-x64`, the account `111122223333` and the region `us-west-2`
- **THEN** the projects and the doors are `acme-pool-run-linux-x64`, `acme-pool-sign` and `acme-pool-release`, the bucket is `acme-pool-111122223333-us-west-2`, and the role, the aliases and the secret have the names above

### Requirement: A pool's name can't reach into another pool

`PoolName` SHALL be 1 to 30 lower-case letters, digits and dashes, with a letter first and no dash last, and SHALL NOT hold the word `run` between dashes or at its end. So no pattern `<pool>-run-*` of one pool matches a name of another. The template SHALL refuse any other name.

#### Scenario: Names that are refused

- **WHEN** the test holds `PoolName`'s pattern and length to `Acme`, `1acme`, `acme_pool`, `acme-`, `acme-run`, `acme-run-b` and a name of 31 letters
- **THEN** each is refused, and `acme`, `acme-pool`, `acme-runner` and a name of 30 letters are taken

### Requirement: Nothing of the pool names a repository or a team

No resource, parameter's default, description or example of the template SHALL name a repository, a team, a customer or a real account (`a-pool-is-set-up-once-for-the-account@f444b49d8760`). An account's number in a test or an example SHALL be `111122223333`.

#### Scenario: The parameters

- **WHEN** the test reads the parameters of both templates
- **THEN** `PoolName`, `System`, `StarterPrincipals`, `ForgeAppId`, `RegistryRoot`, `ToolsImage` and `RunImage` have no default, and no parameter asks for a repository

#### Scenario: A twelve-digit number

- **WHEN** the test reads each tracked file of `templates/aws-codebuild/` but Markdown for a number of twelve digits
- **THEN** it finds `111122223333` alone

### Requirement: A computer starts a machine by its door alone

Each project SHALL have one door, a Standard Step Functions state machine of the project's name whose one state starts that project. A door SHALL write no log, since its input holds signed addresses. Its role SHALL be allowed `codebuild:StartBuild` on its own project and nothing else, and only Step Functions SHALL take it, for that state machine.

#### Scenario: The doors

- **WHEN** the test reads each state machine of both templates
- **THEN** each is Standard, has one state that starts the project of its own name, and logs nothing

#### Scenario: Another project

- **WHEN** the test asks the sign door's policies for `codebuild:StartBuild` on the release project
- **THEN** it is refused

### Requirement: A door hands on names and nothing else

A door SHALL give the build one variable of the type `PLAINTEXT` for each name of its machine, taken from the input's key of that name, and SHALL set nothing else of the build. It SHALL start nothing where the input lacks one of them, and SHALL pass over any other key.

#### Scenario: What a door starts

- **WHEN** the test reads the state of each door
- **THEN** its parameters are the project's name and the machine's variables, each with the value of the input's key of its own name, and no other parameter
- **AND** the run door's variables are `SLUICE_CLAIM`, `SLUICE_RUN`, `SLUICE_RUN_SHA256` and `SLUICE_SOURCE`
- **AND** the sign door's are `SLUICE_REPOSITORY`, `SLUICE_CLAIM`, `SLUICE_RUN`, `SLUICE_RUN_SHA256` and `SLUICE_RUN_BUILD`
- **AND** the release door's are `TIMBER_REPOSITORY`, `TIMBER_ACT`, `TIMBER_BRANCH`, `TIMBER_INSTALLATION` and `TIMBER_RECORDS`

#### Scenario: A name that is missing

- **WHEN** the test fills a door's parameters from an input that lacks one of its names
- **THEN** that path finds nothing, so the state fails before it starts a build, and no state catches the failure

#### Scenario: A key more

- **WHEN** the input also holds an image, a command, a role and a variable of another name
- **THEN** the parameters filled from it are the same as without them

### Requirement: A project fixes what no start may change

Each project SHALL hold `POOL_NAME` and `POOL_BUCKET`. The sign and the release project SHALL also hold `POOL_KEY`, the ARN of the one key that the machine signs with, `POOL_APP_ID`, `POOL_APP_SECRET`, the ARN of the secret, and `POOL_REGISTRY`. The sign project SHALL also hold `POOL_PUSH`, `timber push {folder}`. No variable SHALL hold a secret's value.

#### Scenario: The projects' variables

- **WHEN** the test reads the variables of each project
- **THEN** each has the names above and no other, each of the type `PLAINTEXT`, and `POOL_KEY` is the key for checks on the sign project and the key for versions on the release project

### Requirement: The pool fixes the registry that it writes to

`RegistryRoot` SHALL be the path in the ECR registry of the pool's own account and region under which the sign and the release machine may write, such as `acme`. `POOL_REGISTRY` SHALL be that registry's address and the path. The template SHALL refuse a path that ECR takes for no repository, one that ends in a slash, and a whole address.

#### Scenario: The registry of acme

- **WHEN** the test fills in `pool.yaml` with `RegistryRoot` `acme`
- **THEN** `POOL_REGISTRY` is `111122223333.dkr.ecr.us-west-2.amazonaws.com/acme` on the sign and the release project, and the run project has no such variable

#### Scenario: Paths that are refused

- **WHEN** the test holds the parameter's pattern to `acme/`, `/acme`, `Acme`, `*` and `111122223333.dkr.ecr.us-west-2.amazonaws.com/acme`
- **THEN** each is refused, and `acme` and `acme/pool` are taken

#### Scenario: The separators of ECR

- **WHEN** the test holds the parameter's pattern to `acme___x`, `acme_-x`, `acme-_x`, `acme/a..b`, `acme/a.-b` and `acme/a._b`
- **THEN** each is refused, and `a_b`, `a__b`, `a---b` and `acme/a.b_c__d--e` are taken

### Requirement: Each machine runs one fixed command

Each project SHALL have no source, and a build specification of version 0.2 with one command that holds no variable: `sluice job run --codebuild`, `sluice job sign --codebuild` or `timber job --codebuild`. So no name of a start reaches a command line.

#### Scenario: The commands

- **WHEN** the test reads the build specification of each project of both templates
- **THEN** it is version 0.2 with that one command, and the project's source is `NO_SOURCE`

### Requirement: Each build has a machine of its own

No project SHALL name a reserved fleet or a cache, so no build starts on a machine where another ran. A build SHALL wait 30 minutes at most for its machine, since the signed addresses that it reads live for 60.

#### Scenario: A fresh machine

- **WHEN** the test reads each project of both templates
- **THEN** none names a fleet or a cache, and each gives up after 30 minutes in the queue

### Requirement: Each image is named by its digest

`RunImage` and `ToolsImage`, the one image of the sign and the release machine, SHALL each be an address that ends in `@sha256:` and 64 hex digits, and the template SHALL refuse any other. Each project's machine SHALL be of the image's processor, by `System`.

#### Scenario: An image by a tag

- **WHEN** the test holds each image parameter's pattern to `registry.example/pool-run:latest`
- **THEN** it is refused, and the same address with a digest is taken

#### Scenario: The processor

- **WHEN** the test fills in `pool.yaml` for `linux-arm64`
- **THEN** all three projects are of CodeBuild's type for arm64 containers

### Requirement: Parameters set the size and the limits of the machines

`RunSize`, `RunMinutes` and `RunsAtOnce` SHALL set a run machine's size, the length of its builds and how many run at once, `medium`, 90 and 4 where none is given. `ReleaseMinutes` SHALL set the release machine's length, 90 where none is given. `RunPrivileged`, `no` where none is given, SHALL let the run machine's checks start containers, and SHALL change neither of the other two machines.

#### Scenario: The defaults

- **WHEN** the test fills in `pool.yaml` with no size and no limit
- **THEN** the run project is medium, ends a build after 90 minutes and runs 4 at once, the release project ends one after 90 minutes, and none is privileged

#### Scenario: Checks that start containers

- **WHEN** `RunPrivileged` is `yes`
- **THEN** the run project alone is privileged

### Requirement: A pool can stand without a release machine

`Release`, `yes` where none is given, SHALL say whether the pool has a release machine. With `no`, the template SHALL make no release project, door, role, log group or key for versions, and SHALL name none in a policy or an output.

#### Scenario: Checks alone

- **WHEN** the test fills in `pool.yaml` with `Release` `no`
- **THEN** the pool has the run and the sign machine with their doors, one key and the secret, and nothing refers to a thing that is not made

### Requirement: The bucket is closed to all but the pool

The bucket SHALL take no public access and no access lists, encrypt what it holds, refuse each call without TLS, and drop an unfinished upload after 1 day.

#### Scenario: A call without TLS

- **WHEN** the test asks the bucket's policy for any act of the starter role over a plain connection
- **THEN** it is refused

#### Scenario: The bucket's settings

- **WHEN** the test reads the bucket of `pool.yaml`
- **THEN** it blocks each form of public access, is encrypted, and ends an unfinished upload after 1 day

### Requirement: Each folder is kept for its own time

What lies under `in/` SHALL be removed after 1 day and what lies under `runs/` after `KeepRunsDays`, 14 where none is given. Nothing SHALL remove what lies under `applied/`, since it holds the last move of each installation. Each project's log SHALL be kept for `KeepLogsDays`, 30 where none is given.

#### Scenario: The folders

- **WHEN** the test reads the bucket's rules and the log groups
- **THEN** a rule removes `in/` after 1 day and one `runs/` after 14, no rule covers `applied/` or the whole bucket but the one for unfinished uploads, and each log is kept 30 days

### Requirement: Each file is written once

The bucket's policy SHALL refuse everyone each write under `in/` and `runs/` that makes an object and carries no `If-None-Match`. It SHALL let the parts of an upload through, which can't carry the header, and hold the upload's end to it.

#### Scenario: A write with no condition

- **WHEN** the test asks the bucket's policy for `s3:PutObject` under `in/` and under `runs/`, with `s3:ObjectCreationOperation` `true` and no `s3:if-none-match`
- **THEN** both are refused

#### Scenario: A part of an upload

- **WHEN** the same write has `s3:ObjectCreationOperation` `false`
- **THEN** the bucket's policy does not refuse it

#### Scenario: The line of a deploy

- **WHEN** the release role writes under `applied/` with `If-Match`
- **THEN** it is allowed

### Requirement: A build writes in its own folder alone

The run, the sign and the release role SHALL each be allowed to write under `runs/${codebuild:buildArn}/` and in no other folder of `runs/`. Where AWS gives no such value, the write SHALL be refused.

#### Scenario: Another build's folder

- **WHEN** the test asks each of the three roles' policies for a write under the ARN of another build
- **THEN** each is refused, and a write under its own ARN is allowed

#### Scenario: No build's ARN

- **WHEN** the test asks with no value for `codebuild:buildArn`
- **THEN** the write is refused

### Requirement: The starter role starts doors and reads how they went

`StarterPrincipals` alone SHALL take `<pool>-starter`, for sessions of one hour at most. It SHALL be allowed to start the pool's doors and read their executions, read the pool's builds and projects, stop a run build, write and read `in/`, read `runs/`, and read the public half and the state of both keys. It SHALL be allowed nothing else.

#### Scenario: What the starter may do

- **WHEN** the test asks the role's policies for each act above on `acme-pool`
- **THEN** each is allowed

#### Scenario: What the starter may never do

- **WHEN** the test asks for `codebuild:StartBuild` on each project, a stop of a sign and of a release build, a write under `runs/` and `applied/`, `kms:Sign`, a read of the secret, and a change of a project, a door, a role or the bucket's policy
- **THEN** each is refused

### Requirement: The run role reaches its own run and no other

A run machine's role SHALL be allowed to write its build's own folder and its own log, and to fetch its image from `ImageRepositoryArns`. It SHALL be allowed no read or list of the bucket, no key, no secret, no write to a registry, no role and no act on a build. Its build reads its source by signed addresses.

#### Scenario: What a check can't reach

- **WHEN** the test asks the run role of each template for a read and a list of the bucket, `kms:Sign` with both keys, `secretsmanager:GetSecretValue`, `ecr:PutImage`, `sts:AssumeRole`, `iam:PassRole` and `codebuild:StartBuild`
- **THEN** each is refused

### Requirement: The sign role signs checks and deploys nothing

The sign machine's role SHALL be allowed to read `in/`, `runs/` and the pool's run builds and run projects, sign with the key for checks, read the App's secret, read and write the repositories under `RegistryRoot`, and write its own folder and log.

#### Scenario: What the sign machine may do

- **WHEN** the test asks the role for each act above
- **THEN** each is allowed

#### Scenario: What the sign machine may never do

- **WHEN** the test asks for a signature with the key for versions, a read or a write under `applied/`, a write to a repository `acme-other/files` where `RegistryRoot` is `acme`, a repository of another account, and a start of a build
- **THEN** each is refused

### Requirement: The release role signs versions and changes nothing of the pool

The release machine's role SHALL be allowed to read `in/`, read, write and list `applied/`, read the builds of its own project, sign with the key for versions, read the App's secret, read and write the repositories under `RegistryRoot`, and write its own folder and log. `DeployPolicies` SHALL add the managed policies that it names. Whatever they allow, the role SHALL be refused each change of the pool and each start of its machines.

#### Scenario: What the release machine may do

- **WHEN** the test asks the role for each act above
- **THEN** each is allowed

#### Scenario: A deploy policy that allows everything

- **WHEN** `DeployPolicies` names a policy that allows every act, and the test asks for a start of a build or a door of the pool, a change of a project, a role, a key's policy or the bucket's policy of the pool, a signature with the key for checks, and a write in another build's folder
- **THEN** each is refused

### Requirement: One role alone signs with each key

Each key SHALL be `ECC_NIST_P256` for `SIGN_VERIFY`. Its own policy SHALL let one role sign, with `ECDSA_SHA_256` and the message type `DIGEST` alone: the sign role with the key for checks, the release role with the key for versions. The account's administrators SHALL manage it without `kms:Sign` and without `kms:CreateGrant`.

#### Scenario: Who may sign

- **WHEN** the test asks each key's policy for `kms:Sign` by each role of the pool and by an administrator of the account
- **THEN** it allows the one role, with that algorithm and that message type, and refuses every other

#### Scenario: A grant

- **WHEN** the test asks each key's policy for `kms:CreateGrant` by an administrator
- **THEN** it is refused

### Requirement: The App's key lies in one secret that two machines read

The template SHALL make the secret `<pool>/forge-app` with no value, for a person to fill. The secret's own policy SHALL refuse `secretsmanager:GetSecretValue` to everyone but the sign and the release role.

#### Scenario: Who reads the App's key

- **WHEN** the test asks the secret's policy for its value by the run role, the starter role and an administrator
- **THEN** each is refused, and the sign and the release role are not

#### Scenario: No value in the template

- **WHEN** the test reads the secret of `pool.yaml`
- **THEN** it holds no value, generates none, and no parameter asks for one

### Requirement: An image can come from a registry of the account

`ImageRepositoryArns`, empty where none is given, SHALL name the account's ECR repositories that hold the pool's images. Each machine's role SHALL be allowed to fetch from these and to write to none of them. With none, no role SHALL hold a right for them. The parameter SHALL say that none of them may lie under `RegistryRoot`, where a check could read the pool's files.

#### Scenario: An image of the team's own registry

- **WHEN** `ImageRepositoryArns` names one repository
- **THEN** each machine's role may fetch an image from it, and the run role may fetch from no other

#### Scenario: A repository under the registry's path

- **WHEN** the test reads the description of `ImageRepositoryArns` in each template
- **THEN** it says that none of the repositories may lie under `RegistryRoot`

### Requirement: One boundary holds every role

Where `PermissionsBoundary` is given, each role of both templates SHALL have it, the doors' and the starter's among them. With none, no role SHALL have a boundary.

#### Scenario: A boundary

- **WHEN** the test fills in each template with a `PermissionsBoundary`
- **THEN** every role that it makes has that boundary

### Requirement: The machines can stand in the team's own network

`Vpc`, `Subnets` and `SecurityGroups` SHALL put each machine into the team's network, and the template SHALL refuse one of them without the others. Each machine's role SHALL then hold the rights that CodeBuild asks for a network interface, in those subnets alone. With none of them, the machines SHALL use AWS's own network and no role SHALL hold such a right.

#### Scenario: A network of the team's

- **WHEN** the test fills in each template with all three
- **THEN** every project has them, and a role may allow a network interface's use to CodeBuild in those subnets and in no other

#### Scenario: Subnets with no network

- **WHEN** the test holds the template's rules to `Subnets` with no `Vpc`
- **THEN** the rule that names the three fails

### Requirement: One more run machine changes nothing of the pool

`run-machine.yaml` SHALL make one run project, its door, its role and its log group from `PoolName` and `Runner`, such as `linux-x64-java`, with the limits and rights of the first run machine. The pool's starter, sign role and bucket SHALL cover it by its name, with no change to the pool.

#### Scenario: A machine with an image of the team's own

- **WHEN** the test fills in `run-machine.yaml` for `acme-pool` and `linux-x64-java`
- **THEN** the project and its door are `acme-pool-run-linux-x64-java`, and the policies of `pool.yaml` let the starter start that door and the sign role read its builds

#### Scenario: The two run machines are alike

- **WHEN** the test fills in both templates with the same values and one runner
- **THEN** the run project, the door and their roles are the same in both

### Requirement: What a pool must not lose outlives its stack

The bucket and both keys SHALL stay when the stack is removed or when an update would replace or drop them, so `applied/` keeps the last move of each installation, and a signature made before can still be checked.

#### Scenario: The stack is removed

- **WHEN** the test reads the bucket and both keys of `pool.yaml`
- **THEN** each is retained on a removal and on a replacement

### Requirement: The outputs say what a repository needs

`pool.yaml` SHALL give the ARN of each key with the command that prints its public half, the starter role's ARN and the name of the secret to fill.

#### Scenario: The outputs

- **WHEN** the test fills in the outputs for `acme-pool`
- **THEN** each key has its ARN and an `aws kms get-public-key` command that names it and the region, the role's ARN is given, and the secret is `acme-pool/forge-app`

### Requirement: A recipe makes the pool's two images

`images/Dockerfile` SHALL make the run image, with git and sluice, and the tools image, with git, sluice and timber, on AWS's own CodeBuild base, for `linux-x64` and `linux-arm64`. It SHALL name each base by its digest, take each tool's archive from the build's own folder, and check its SHA-256 before it unpacks it. It SHALL fetch nothing else, and leave no archive in a layer.

#### Scenario: What the recipe takes

- **WHEN** the test reads the recipe
- **THEN** each base is AWS's own, named by a digest for each processor, each archive is checked against its SHA-256 before it is unpacked, and the run image holds no timber

#### Scenario: No address in the recipe

- **WHEN** the test reads the recipe
- **THEN** it holds no address but the two bases', starts no program that fetches, and copies no archive into a layer

#### Scenario: No version in the image

- **WHEN** the test reads the recipe
- **THEN** it writes no label and no version into an image

### Requirement: A script shows the pool in an account that a person names

`prove.ts` SHALL show the twelve points of the design in a real account, one line for each. It SHALL need `--account`, `--region` and `--profile`, ask AWS first which account it reached, and change nothing where that is another. No task of moon SHALL run it but the tests, which give it a stand-in for `aws`.

#### Scenario: Another account

- **WHEN** `prove.ts --account 111122223333` runs and AWS answers another account
- **THEN** it stops with a refusal that names both, and its one call was the question

#### Scenario: No account

- **WHEN** `prove.ts` runs with no `--account`
- **THEN** it prints its usage, exits 2 and calls nothing

### Requirement: The script tells a point shown from one that is not

The script SHALL say for each point that it is shown, that it failed with what AWS answered, or that it is not shown and what it lacks. It SHALL exit 0 only where all the points asked for are shown. A refusal SHALL count as shown only where AWS refused for lack of a right or by the file's condition, never for another fault.

#### Scenario: A point that fails

- **WHEN** the stand-in lets a build write under another build's ARN
- **THEN** point 4 reads failed with that write, and the script exits 1

#### Scenario: A fault that is no refusal

- **WHEN** the stand-in answers the starter's `StartBuild` with a throttle
- **THEN** point 3 does not read shown

#### Scenario: A point with nothing to show it on

- **WHEN** no repository is given with `--repository`
- **THEN** points 10 and 11 read not shown, naming the option, and the script exits 3

### Requirement: The script leaves what it found

The script SHALL make a pool of a name of its own, and SHALL remove at its end, also after a failure, each thing that it made and that AWS lets it remove. It SHALL name what stays, the keys with the day of their removal among it, and touch nothing that it did not make.

#### Scenario: A failure in the middle

- **WHEN** the stand-in fails a call of point 7
- **THEN** the script still removes the stack and the bucket that it made, and names each thing that stays

#### Scenario: A pool that stands already

- **WHEN** a stack or a bucket of the script's name is there before it starts
- **THEN** it stops, names it, and changes nothing

#### Scenario: A run that was killed

- **WHEN** a run is killed before its end and leaves its stack
- **THEN** the script's usage gives the stack's name and its tag, `prove`, and the guide gives the commands that find the stack by that tag and remove it with its bucket and its keys

### Requirement: One command makes both images for both processors

`images.ts` SHALL make the run image and the tools image from the recipe, for `linux-x64` and `linux-arm64`, or for the systems that `--system` names. `aws-codebuild:images` SHALL run it. Without `--push` the images SHALL stay on the computer that made them.

#### Scenario: Both images, both processors

- **WHEN** the command runs with a good file of programs and no other option, and `docker` is the tests' stand-in
- **THEN** docker is asked for four images, `pool-run` and `pool-tools` for each of `linux/amd64` and `linux/arm64`, each loaded and none pushed, and the exit is 0

#### Scenario: One system

- **WHEN** it runs with `--system linux-arm64`
- **THEN** it fetches no archive for `x86_64` and asks for the two images of `linux/arm64` alone

#### Scenario: A build that fails

- **WHEN** docker fails the second image
- **THEN** the command names that image with docker's words, asks for no further one, removes its scratch folder and exits 1

### Requirement: The command refuses a wrong command line before it acts

A wrong option SHALL end the command with its usage and exit 2, with nothing fetched and nothing run.

#### Scenario: Wrong command lines

- **WHEN** it runs with `--system macos-arm64`, with `--push` and no `--registry`, with a registry that has a scheme or a tag, with an option that it does not know, or with a word that is no option
- **THEN** each says what is wrong, exits 2, and starts no program

### Requirement: The programs are named by version and SHA-256

The command SHALL take sluice and timber from the versions that a file names, `images/programs.json` or the one of `--programs`, with the SHA-256 of each archive. It SHALL refuse, with exit 2 and nothing fetched, a file that lacks a tool, a version or a system to build, or that holds a key it does not know.

#### Scenario: Wrong files

- **WHEN** the file is no JSON, lacks `timber`, has the version `latest`, has a SHA-256 of 63 digits, lacks the SHA-256 of a system to build, or holds the key `flume`
- **THEN** each is refused, naming the file and what is wrong in it

#### Scenario: No file yet

- **WHEN** no `--programs` is given and `images/programs.json` is not there
- **THEN** the command says that Boomdrive names no programs yet and that `--programs` takes a team's own file, and exits 2

### Requirement: No image holds a program that was not checked

Before it builds any image, the command SHALL hold each archive to its SHA-256 and SHALL have `timber verify` check the release's proof for those archives, under a policy of this repository that names the tool's own workflow (`an-install-runs-a-release-only-once-its-provenance-is-verified`). Where either fails it SHALL build nothing, name the tool and exit 1. No option SHALL leave the check out.

#### Scenario: Programs that count

- **WHEN** both tools' archives have their SHA-256 and `timber verify` exits 0 for each
- **THEN** the images are built from those very bytes

#### Scenario: Other bytes

- **WHEN** timber's archive for `linux-arm64` has another SHA-256 than the file names
- **THEN** the command names the archive and both digests, builds no image, not even the run image, and exits 1

#### Scenario: A proof that does not count

- **WHEN** `timber verify` exits 1 for sluice
- **THEN** the command names sluice with timber's words, builds no image and exits 1

#### Scenario: A release with no proof

- **WHEN** the release of timber holds no `timber-proof.json`
- **THEN** the command says that this release carries no proof, builds no image and exits 1

#### Scenario: Whom the policies trust

- **WHEN** the test reads `images/trust/sluice.toml` and `images/trust/timber.toml`
- **THEN** each names its own tool as the component, the workflow `timber.yml` of that tool's repository on `main` as its one signer, and asks for that signer's provenance

### Requirement: A push gives each image as the template takes it

With `--registry` and `--push`, the command SHALL push each image and print it as the template's parameter with its digest. It SHALL sign in nowhere: docker's own sign-in stands or the push fails.

#### Scenario: What a person pastes

- **WHEN** it runs with `--registry registry.example/acme --push`, and docker gives a digest for each image
- **THEN** its last lines give, for each system, `RunImage=registry.example/acme/pool-run@sha256:<digest>` and `ToolsImage=registry.example/acme/pool-tools@sha256:<digest>`, and the template's own patterns take both values

#### Scenario: A push with no digest

- **WHEN** docker pushes an image and gives no digest
- **THEN** the command names the image, prints no parameter for it and exits 1

### Requirement: The recipe is tried with made-up archives

`aws-codebuild:images-try` SHALL build the real recipe by the command's own code, with a made-up archive for each tool, for both processors, and run what the images hold. It SHALL need no account and no published release, and remove the images that it made and no other.

#### Scenario: The images work

- **WHEN** `aws-codebuild:images-try` runs beside a container daemon that runs both processors
- **THEN** each run image runs git and the made-up sluice and has no timber, each tools image runs all three, and the task passes

#### Scenario: The recipe's own check

- **WHEN** the try builds the recipe with a SHA-256 that is not the archive's
- **THEN** the build fails before anything is unpacked

#### Scenario: No daemon

- **WHEN** no container daemon answers
- **THEN** the task fails and says so

### Requirement: The job that publishes the images is off until a person chose

`.github/workflows/pool-images.yml` SHALL hold the job that builds and pushes the images by the same command. It SHALL start by hand alone, and its job SHALL run only on `main` and only where the repository's variable `POOL_IMAGES_REGISTRY` is set. The file SHALL name no registry, read no secret, and be granted nothing but to read the repository.

#### Scenario: The job as it stands

- **WHEN** the test reads the workflow
- **THEN** its one trigger is `workflow_dispatch`, its one job has that condition and runs `images.ts` with `--push` once for each system, its only permission is `contents: read`, and it names no secret, no environment and no registry's address

#### Scenario: Its tools

- **WHEN** the test reads the workflow, `.prototools` and `.github/workflows/cache.yml`
- **THEN** bun has the version that `.prototools` pins, Nix comes by the action and commit of `cache.yml`, timber comes from the tree's flake, and each action is named by a full commit
