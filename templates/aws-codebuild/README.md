# A pool on AWS CodeBuild

Two CloudFormation templates that make a pool in your own AWS account. The pool runs a repository's checks, signs what they came to, and publishes and deploys its versions. No machine of GitHub's takes part.

**Nobody has shown these templates in a real account yet.** Their text is tested here. `prove.ts` asks AWS itself. Until it ran, take the pool as unproven.

| File | What it is |
|---|---|
| `pool.yaml` | a whole pool, with its first run machine |
| `run-machine.yaml` | one more run machine, for another system or another image |
| `images/Dockerfile` | the recipe of the two images |
| `prove.ts` | shows the twelve points of a pool in an account |

## What a pool is

| Machine | What it does | What it may never do |
|---|---|---|
| run | runs a repository's checks | sign, read a secret, read another run |
| sign | signs what a run came to, and pushes its files to your registry | deploy, or sign a version |
| release | publishes, moves channels and deploys | sign a check, or change anything of the pool |

A computer of the team never starts a machine itself. It starts a door, a Step Functions state machine with one step, which starts one CodeBuild project with names and nothing else.

Every name follows from the pool's name. `acme-pool` has the projects `acme-pool-run-linux-x64`, `acme-pool-sign` and `acme-pool-release`, each with a door of the same name, the bucket `acme-pool-<account>-<region>`, the keys `alias/acme-pool-checks` and `alias/acme-pool-versions`, and the role `acme-pool-starter`.

## Before you make one

- **Everyone who may start the pool can read what every repository on it hands over, and each repository can deploy what the pool may deploy.** Repositories that don't trust one another take two pools.
- **An administrator of the account can start a build past the doors, or change a key's policy.** No template can stop that. Let the computers work by a role that administers nothing, and name that role in `StarterPrincipals`.
- **`DeployPolicies` say what a release may do in AWS.** Name narrow policies. The pool refuses a release each change of the pool that its denials name, and a way that AWS adds later may be none of them.

## 1. Make the images

`RunImage` and `ToolsImage` have no default yet, so you make both. `run` holds git and sluice. `tools` holds timber too. You need a version of sluice and one of timber that have the command `job` with `--codebuild`.

Take the SHA-256 of each archive for your processor, `x86_64` for `linux-x64` and `aarch64` for `linux-arm64`, from its release on GitHub. Then, in this folder:

```sh
docker build --platform linux/amd64 --target run \
  --build-arg SLUICE_VERSION=<version> --build-arg SLUICE_SHA256=<sha256> \
  -t <registry>/pool-run images
docker build --platform linux/amd64 --target tools \
  --build-arg SLUICE_VERSION=<version> --build-arg SLUICE_SHA256=<sha256> \
  --build-arg TIMBER_VERSION=<version> --build-arg TIMBER_SHA256=<sha256> \
  -t <registry>/pool-tools images
```

Use `--platform linux/arm64` for `linux-arm64`. Push both, and keep the digest that each push prints. A pool takes an image by its digest alone.

A release deploys with the programs of the tools image. Add yours in an image that starts from it.

Where an image lies in ECR in this account, name its repository in `ImageRepositoryArns`. A check can read every repository that you name there, so none of them may lie under `RegistryRoot`, where the pool's files are. CloudFormation can't compare the two, so the template does not refuse it.

## 2. Make the pool

```sh
aws cloudformation deploy --profile <profile> --region us-west-2 \
  --stack-name acme-pool --template-file pool.yaml \
  --capabilities CAPABILITY_NAMED_IAM \
  --parameter-overrides PoolName=acme-pool System=linux-x64 \
    StarterPrincipals=arn:aws:iam::<account>:role/<role> \
    ForgeAppId=<id> RegistryRoot=acme \
    RunImage=<registry>/pool-run@sha256:<digest> \
    ToolsImage=<registry>/pool-tools@sha256:<digest>
```

| Parameter | What it says |
|---|---|
| `PoolName` | at most 30 lower-case letters, digits and dashes. `run` is no word at its end or between dashes |
| `System` | `linux-x64` or `linux-arm64`, of the three machines and both images |
| `StarterPrincipals` | the roles and users that may take the starter role |
| `ForgeAppId` | the GitHub App that the pool reads repositories as |
| `RegistryRoot` | the path in this account's ECR under which the pool writes, such as `acme` |
| `RunImage`, `ToolsImage` | the images, by their digests |
| `Release` | `no` leaves the release machine out |
| `DeployPolicies` | the managed policies that a release deploys by |
| `RunSize`, `RunMinutes`, `RunsAtOnce`, `RunPrivileged` | the run machine's size and limits, and whether a check may start containers |
| `ReleaseMinutes` | the limit of a release |
| `Vpc`, `Subnets`, `SecurityGroups` | your own network, all three or none, the lists with commas |
| `ImageRepositoryArns` | the ECR repositories of the machines' images |
| `KeepRunsDays`, `KeepLogsDays` | how long results and logs are kept |
| `PermissionsBoundary` | the boundary of every role that the stack makes |

ECR makes no repository at a push by itself. Make each one that sluice and timber write under `RegistryRoot` before the first run. The pool may write there and make none.

## 3. Fill the secret

The stack makes the secret `acme-pool/forge-app` empty. Put the App's private key in it:

```sh
aws secretsmanager put-secret-value --profile <profile> --region us-west-2 \
  --secret-id acme-pool/forge-app --secret-string file://<the key's file>
```

Only the sign and the release machine can read it back.

## 4. Show it in this account

Show each of the twelve points once in each account before a pool's first use there. Point 4 matters most: a build writes in its own folder alone, and AWS's documentation does not say that this holds.

```sh
bun prove.ts --account <account> --region us-west-2 --profile <profile>
```

The script makes a pool of its own beside yours, shows the points and takes its pool down. The profile has to administer the account, and it costs a few builds. `bun prove.ts` alone prints what each option is, and which ones points 10, 11 and 12 need. Without theirs, these read not shown. Give the options later, with `--only` and the points still to show, and use the pool once all twelve are shown.

It exits 0 where each point is shown, 1 where one failed, 2 for a wrong command line or another account, and 3 where one is not shown. At its end it names what AWS keeps for some days, such as its two keys.

## 5. Let a repository in

The stack's outputs give each key's ARN, and the command that prints its public half:

```sh
aws cloudformation describe-stacks --profile <profile> --region us-west-2 \
  --stack-name acme-pool --query 'Stacks[0].Outputs'
```

In the repository's `.config/sluice.toml`:

```toml
[signers.aws]
kms = "<ChecksKeyArn>"
public = "<what ChecksKeyPublicHalf prints>"

[pools.aws]
codebuild = { region = "us-west-2", pool = "acme-pool" }
signer = "aws"
runners = { linux-x64 = "linux-x64" }
setup = ["proto"]
```

And where the pool releases, in `.config/timber.toml`:

```toml
[publish]
runs = { ci = "codebuild" }

[ci.codebuild]
project = "acme-pool-release"
region = "us-west-2"

[signers.release]
kms = "<VersionsKeyArn>"
```

`[signers.release]` also names the kinds of record that the key may sign, as timber's guide on signers gives them. The App has to be installed on the repository. Nothing of the pool changes.

## Add a run machine

```sh
aws cloudformation deploy --profile <profile> --region us-west-2 \
  --stack-name acme-pool-java --template-file run-machine.yaml \
  --capabilities CAPABILITY_NAMED_IAM \
  --parameter-overrides PoolName=acme-pool Runner=linux-x64-java \
    System=linux-x64 RunImage=<registry>/pool-java@sha256:<digest>
```

Its door is `acme-pool-run-linux-x64-java`. A policy names it by its last part: `runners = { linux-x64 = "linux-x64-java" }`. `Runner` differs from the pool's own `System`, whose name the first run machine has.

## Update it

Deploy the new template, or the same one with other parameters, over the stack. `aws cloudformation deploy` keeps each parameter that you don't name. A new image is a new digest in `RunImage` or `ToolsImage`. A new `PoolName` makes another pool.

A version of the templates is a tag of this repository, `aws-codebuild-v<version>`. Include the file at that tag, or by its digest.

## Remove it

Remove the stacks of the added run machines, and then the pool's:

```sh
aws cloudformation delete-stack --profile <profile> --region us-west-2 --stack-name acme-pool
```

The bucket and the two keys stay. The bucket's `applied/` holds the last move of each installation, without which an old chain could deploy again. The keys check each signature made before. Remove them by hand once nothing needs them. AWS keeps a removed key for 7 days at least, and can keep the secret's name for its recovery time.

## Take a name again

AWS makes no second bucket of a name that is there, so a stack that makes the pool anew fails at its bucket. To take the old name again:

1. Where AWS still keeps the secret for its recovery time, wait until that ended, or remove the secret for good with `--force-delete-without-recovery`.
2. Import what stayed into a new stack, by a change set of the type `IMPORT`. Its template is `pool.yaml` with `Bucket`, `ChecksKey` and `VersionsKey` as its only resources, and with no rules and no outputs.
3. Deploy the whole `pool.yaml` over that stack.

Then each repository's policy still names the right keys. Else take another name. Each policy then names the new pool and its new keys.
