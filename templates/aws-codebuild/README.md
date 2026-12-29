# A pool on AWS CodeBuild

Two CloudFormation templates that make a pool in your own AWS account. The pool runs a repository's checks, signs what they came to, and publishes and deploys its versions. No machine of GitHub's takes part.

**Nobody has shown these templates in a real account yet.** Their text is tested here. `prove.ts` asks AWS itself. Until it ran, take the pool as unproven.

| File | What it is |
|---|---|
| `pool.yaml` | a whole pool, with its first run machine |
| `run-machine.yaml` | one more run machine, for another system or another image |
| `images.ts` | the one command that makes the two images |
| `images/Dockerfile` | the recipe of the two images |
| `images/trust/` | who may build the sluice and the timber of an image |
| `size.ts` | the check that each template fits in one call |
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

Boomdrive publishes no image yet, so `RunImage` and `ToolsImage` have no default and you make both. `run` holds git and sluice. `tools` holds timber too.

**No released sluice and timber have the pool's commands yet.** A pool runs `sluice job run --codebuild`, `sluice job sign --codebuild` and `timber job --codebuild`. An image with an older version builds, and every build of its pool then fails.

You need docker with buildx, [bun](https://bun.sh), and a timber whose command `verify` takes `--proof` and `--file`. No released timber takes both yet.

Name the two programs in a file, such as `programs.json`. Each SHA-256 is of the archive in the tool's release on GitHub, `x86_64` for `linux-x64` and `aarch64` for `linux-arm64`. A system that you don't build may be left out.

```json
{
  "sluice": {
    "version": "<version>",
    "sha256": { "linux-x64": "<sha256>", "linux-arm64": "<sha256>" }
  },
  "timber": {
    "version": "<version>",
    "sha256": { "linux-x64": "<sha256>", "linux-arm64": "<sha256>" }
  }
}
```

Sign docker in to your registry. Then, in this folder:

```sh
bun images.ts --programs programs.json --registry <registry> --push
```

It makes both images for both systems, and ends with the lines that part 2 takes:

```text
linux-x64    RunImage=<registry>/pool-run@sha256:<digest>
linux-x64    ToolsImage=<registry>/pool-tools@sha256:<digest>
```

`--system linux-arm64` makes the images of that system alone. Without `--push` the images stay on your computer. `moon run aws-codebuild:images -- <options>` runs the same command, from this folder too. A computer builds for the other processor only where its docker can run it.

Nothing is built until each program passed two checks: its SHA-256 is the one in your file, and `timber verify` counts the proof of its release under the policy in `images/trust/`. No option leaves a check out.

| What it says | What it means |
|---|---|
| `has the SHA-256 …, and the file of programs names …` | the archive is not the one that you named: look at the release, and don't copy the new digest before you know why |
| `timber verify does not count the proof of its release` | the archive was not built by the tool's own workflow on `main`, or the proof is of another release: don't use it |
| `carries no proof` | the release is older than the proofs: take a newer one |
| `this timber is too old` | your timber can't check a release's proof: take a newer one |
| `can't be fetched` | the server or the network failed: run it again |
| `was not made` | docker failed, in its own words |
| `docker gave no digest for it` | the push is not to be trusted: run it again |

It exits 1 for each of these, and 2 for a wrong option or a wrong file.

`moon run aws-codebuild:images-try` shows that the recipe works on your computer, with a made-up archive in place of each tool. It needs docker alone, and removes the images that it made.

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

A run that was killed leaves its stack standing, named `proof-` and six digits or as `--pool` said, with the tag `prove`. This finds it:

```sh
aws cloudformation describe-stacks --profile <profile> --region us-west-2 \
  --query "Stacks[?Tags[?Key=='prove']].StackName"
```

Take the ids of its keys, then remove the stack, its bucket and its two keys, which outlive it:

```sh
aws cloudformation describe-stack-resources --profile <profile> --region us-west-2 --stack-name <stack> \
  --query "StackResources[?ResourceType=='AWS::KMS::Key'].PhysicalResourceId"
aws cloudformation delete-stack --profile <profile> --region us-west-2 --stack-name <stack>
aws cloudformation wait stack-delete-complete --profile <profile> --region us-west-2 --stack-name <stack>
aws s3 rb s3://<stack>-<account>-us-west-2 --force --profile <profile> --region us-west-2
aws kms schedule-key-deletion --pending-window-in-days 7 --profile <profile> --region us-west-2 --key-id <key>
```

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

## Why the template is as it is

`pool.yaml` says little of its reasons, since CloudFormation takes a template of 51,200 bytes at most in a call. `aws-codebuild:size` fails a template over 50,000. A larger one would need a bucket before the pool has one.

- **Its names.** sluice and timber work each name out from `PoolName`, so the template fixes them. It names its roles too, which is why it needs `CAPABILITY_NAMED_IAM`.
- **A build's own folder.** The right to write is for the folder of `codebuild:buildArn`. Where AWS gives no value for it, the folder matches nothing, and the write is refused.
- **Each file once.** The bucket refuses a write to `in/` and `runs/` without `If-None-Match`. The parts of a large upload can't carry that header, and the call that ends it can, so the condition leaves the parts out.
- **What a release may write.** The bucket's policy says it, and not the role. At the role, the denial would refuse each other bucket that a release deploys to.
- **What a release never does.** Whatever `DeployPolicies` allow, a release changes nothing of the pool and starts none of its machines. Most denials name what stays allowed, so an act that AWS adds later is refused too. `NoStack` is there since a stack with a role of its own would change the pool for whoever may update it.
- **Each key's policy.** The account manages the key, and has neither `kms:Sign` nor `kms:CreateGrant`, which would hand `kms:Sign` on. The right to sign stands apart from the machine's role, since the key's policy names that role.
- **The doors write no log.** Their input holds signed addresses, and whoever has one can read what it is for.
- **`applied/` has no end.** No lifecycle rule covers it, since it holds the last move of each installation.

The template leaves out these rules of cfn-nag and cfn-lint, each at its resource:

| Rule | Why |
|---|---|
| W28 | sluice and timber work each name out from the pool's |
| W35 | a log of each access to the bucket needs a bucket of its own, which a team that wants one keeps for its whole account |
| F19 | AWS rotates no key that signs, and a policy names this one key |
| W77 | Secrets Manager encrypts the secret with the account's own key, and the secret's policy lets two roles read it |
| W76 | each statement is one right of the machine, so a reader finds each by its name |
| W11, W12 | AWS takes no narrower resource for `ecr:GetAuthorizationToken` and for the rights to a network interface |
| W84 | CloudWatch Logs encrypts the log with its own key, and a log holds no secret |
| W32 | a project leaves no artifact and has no cache, so there is nothing to encrypt |
| W1033 | it reads the empty defaults of `Subnets` and `SecurityGroups`, with which the template leaves the network out |
