# The cases on how timber's publish versions the flake
# (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).
# First, the flake's timber policy, .config/timber.toml, read as TOML,
# holds what the spec releases says of the component `flake`, its bump and
# the signer whose provenance a version counts on
# (`timber-signs-in-a-ci-job-by-its-workflow-identity`). One function,
# `findings`, gives a line for each break of those requirements, each
# naming its table or key, as channels.nix's does; the cases run it on the
# tree's policy and on copies that each case changes. timber reads the
# policy only at a landed revision
# (`the-policy-is-read-from-a-landed-revision`), so a case reads the
# worktree's file itself. Then the workflow `publish`,
# .github/workflows/publish.yml, read line by line as yamlfmt lays it out,
# as workflow.nix reads cache.yml: its job `publish` publishes and follows
# each landing that sluice made
# (`mains-ci-job-runs-timber-follow-after-its-publish`), and its job
# `cache` calls the workflow `cache` with each release's tag
# (`the-set-reaches-a-host-from-the-familys-cache`). GitHub runs it; the
# gate holds what it says.
t:
let
  inherit (t) lib;

  policy = builtins.fromTOML (builtins.readFile ../../.config/timber.toml);

  # Whether `line` names `word`, standing on its own: a word's letters,
  # digits, `_` and `-` never run on into it.
  names =
    word: line:
    builtins.match ".*(^|[^A-Za-z0-9_-])${lib.escapeRegex word}([^A-Za-z0-9_-]|$).*" line != null;

  # The signer `main`, the workflow identity of the job `publish` of
  # publish.yml on main, and the one acceptance, a provenance it signed.
  main = {
    workflow = "https://github.com/boomdrivedev/boomdrive/.github/workflows/publish.yml@refs/heads/main";
    kinds = [
      "promotion"
      "provenance"
    ];
  };
  acceptance = [
    {
      kind = "provenance";
      signers = [ "main" ];
    }
  ];

  # A line for each break of the releases requirements `The flake is one
  # component of timber's policy`, `timber's policy keeps the flake's bump`
  # and `A version of the flake counts on main's provenance` in `policy`.
  findings =
    policy:
    let
      components = policy.component or [ ];
      flakes = builtins.filter (component: (component.name or null) == "flake") components;
      flake = if flakes == [ ] then null else builtins.head flakes;
      version = policy.version or { };
      signer = policy.signers.main or null;
      json = builtins.toJSON;
    in
    # The flake, the one component.
    t.expect (flake != null) "[[component]] flake is not declared: the policy names no component flake"
    ++ t.expect (
      builtins.length flakes <= 1
    ) "[[component]] flake is declared ${toString (builtins.length flakes)} times, not once"
    ++ lib.concatMap (
      component:
      let
        name = toString (component.name or "with no name");
      in
      t.expect (
        (component.name or null) == "flake"
      ) "[[component]] ${name} is a second component beside flake"
    ) components
    ++ lib.optionals (flake != null) (
      t.expect (
        (flake.outputs or null) == [ ]
      ) "[[component]] flake gives outputs ${json (flake.outputs or null)}, not none"
      ++ t.expect (
        (flake.prefix or null) == "v"
      ) "[[component]] flake gives the prefix ${json (flake.prefix or null)}, not v"
    )
    # Its bump, the one cliff.toml's [bump] gave.
    ++
      t.expect ((version.features_always_bump_minor or null) == true)
        "version.features_always_bump_minor is ${
          json (version.features_always_bump_minor or null)
        }, not true: a feature does not bump the minor version"
    ++
      t.expect ((version.breaking_always_bump_major or null) == false)
        "version.breaking_always_bump_major is ${
          json (version.breaking_always_bump_major or null)
        }, not false: a breaking change makes 1.0.0"
    # main's provenance.
    ++ (
      if signer == null then
        [ "signers.main is not declared: no workflow signs the flake's provenance" ]
      else
        t.expect (
          (signer.workflow or null) == main.workflow
        ) "signers.main is the workflow ${json (signer.workflow or null)}, not ${main.workflow}"
        ++ t.expect (
          lib.sort lib.lessThan (signer.kinds or [ ]) == main.kinds
        ) "signers.main may sign ${json (signer.kinds or null)}, not provenance and promotion alone"
        ++
          t.expect
            (
              lib.attrNames (
                removeAttrs signer [
                  "workflow"
                  "kinds"
                ]
              ) == [ ]
            )
            "signers.main is also named by ${
              json (
                lib.attrNames (
                  removeAttrs signer [
                    "workflow"
                    "kinds"
                  ]
                )
              )
            }"
    )
    ++
      t.expect ((policy.acceptance or { }) == { require = acceptance; })
        "acceptance is ${json (policy.acceptance or null)}, not a provenance that main signed alone";

  # A copy of the tree's policy with `changed` laid over it.
  copy = changed: lib.recursiveUpdate policy changed;
  # The lines of `found` that name `word`.
  naming = word: found: builtins.filter (names word) found;
  # The lines of `found` that open with one of `tables`.
  of = tables: builtins.filter (line: lib.any (table: lib.hasPrefix table line) tables);

  # The workflow publish, a line each.
  lines = lib.splitString "\n" (builtins.readFile ../../.github/workflows/publish.yml);

  # The first capture of `re` on each line that matches it.
  captures =
    re: from:
    lib.concatMap (
      l: lib.optional (builtins.match re l != null) (builtins.head (builtins.match re l))
    ) from;
  has = re: from: lib.any (l: builtins.match re l != null) from;
  # Whether a line of `from` is `text`, after its indent.
  holds = text: has " *${lib.escapeRegex text}";
  # The index of the first line of `from` that is `text`, after its
  # indent, or null.
  at = text: lib.lists.findFirstIndex (l: builtins.match " *${lib.escapeRegex text}" l != null) null;

  # The lines of the top-level block `key`, after its own line, less the
  # empty ones.
  blockOf =
    key:
    let
      from = lib.lists.findFirstIndex (l: l == "${key}:") null lines;
      after = lib.drop (from + 1) lines;
      end = lib.lists.findFirstIndex (
        l: l != "" && builtins.match " .*" l == null
      ) (builtins.length after) after;
    in
    if from == null then [ ] else builtins.filter (l: l != "") (lib.take end after);
  on = blockOf "on";
  jobs = blockOf "jobs";
  jobNames = captures "  ([a-z_-]+):.*" jobs;

  # The lines of the job `name`, after its own line, up to the next line
  # of the jobs' indent, a job's or a comment's.
  jobOf =
    name:
    let
      from = lib.lists.findFirstIndex (l: l == "  ${name}:") null jobs;
      after = lib.drop (from + 1) jobs;
      end = lib.lists.findFirstIndex (
        l: builtins.match "  [^ ].*" l != null
      ) (builtins.length after) after;
    in
    if from == null then [ ] else lib.take end after;
  publishJob = jobOf "publish";
  cacheJob = jobOf "cache";

  # The lines of the publish's step whose `id` is `id`, none where it has
  # no such step.
  stepOf =
    id:
    let
      from = lib.lists.findFirstIndex (l: l == "    steps:") null publishJob;
      split =
        acc: l:
        if lib.hasPrefix "      - " l then
          acc ++ [ [ l ] ]
        else if acc == [ ] then
          acc
        else
          lib.init acc ++ [ (lib.last acc ++ [ l ]) ];
      steps = if from == null then [ ] else builtins.foldl' split [ ] (lib.drop (from + 1) publishJob);
      found = builtins.filter (has " *(- )?id: ${id}") steps;
    in
    if found == [ ] then [ ] else builtins.head found;
  landed = stepOf "landed";
  publish = stepOf "publish";

  # The lines of the job `name` under its key `key`, at the job's keys'
  # indent, less the key's own line.
  underOf =
    job: key:
    let
      from = lib.lists.findFirstIndex (l: l == "    ${key}:") null job;
      after = lib.drop (from + 1) job;
      end = lib.lists.findFirstIndex (
        l: builtins.match "      .*" l == null
      ) (builtins.length after) after;
    in
    if from == null then [ ] else lib.take end after;

  # The publish's script, from its configuration to the tag.
  publishLine = at "timber publish \"$GITHUB_SHA\" --json >\"$RUNNER_TEMP/published.json\"" publish;
  followLine = at "timber follow \"$version\"" publish;
  caseLine = at "case $version in" publish;
  # The lines of the case that gives the tag, from its own line to esac.
  caseOf =
    let
      after = lib.drop caseLine publish;
      end = lib.lists.findFirstIndex (l: builtins.match " *esac" l != null) (builtins.length after) after;
    in
    if caseLine == null then [ ] else lib.take (end + 1) after;
  before =
    a: b: what:
    t.expect (a != null && b != null && a < b) what;
in
{
  "The component" =
    let
      found = of [ "[[component]]" ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A second component" =
    let
      found = findings (copy {
        component = policy.component ++ [
          {
            name = "runner";
            outputs = [ ];
            paths = [ "crates/**" ];
            prefix = "runner-v";
          }
        ];
      });
    in
    t.expect (naming "runner" found != [ ]) "no finding names runner, a second [[component]]";

  "The bump" =
    let
      found = of [ "version." ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A breaking change that makes 1.0.0" =
    let
      found = findings (copy {
        version.breaking_always_bump_major = true;
      });
    in
    t.expect (
      naming "breaking_always_bump_major" found != [ ]
    ) "no finding names breaking_always_bump_major where it is true";

  "The signer and the acceptance" =
    let
      found = of [
        "signers."
        "acceptance"
      ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A signer of another workflow" =
    let
      found = findings (copy {
        signers.main.workflow = "https://github.com/boomdrivedev/boomdrive/.github/workflows/cache.yml@refs/heads/main";
      });
    in
    t.expect (
      naming "signers.main" found != [ ]
    ) "no finding names signers.main where it is cache.yml's identity";

  # The publish runs at each push to main alone, and where the head
  # carries sluice's trailer, publishes it with the flake's own timber and
  # then follows the version it named, one run at a time.
  "The publish job" =
    t.expect (
      captures "  ([a-z_]+):.*" on == [ "push" ]
    ) "the workflow runs on ${toString (captures "  ([a-z_]+):.*" on)}, not push alone"
    ++ t.expect (
      captures "    ([a-z_-]+):.*" on == [ "branches" ]
    ) "the push's filters are ${toString (captures "    ([a-z_-]+):.*" on)}, not branches alone"
    ++ t.expect (
      captures "      - (.*)" on == [ "main" ]
    ) "the push's branches are ${toString (captures "      - (.*)" on)}, not main alone"
    ++ t.expect (
      jobNames == [
        "publish"
        "cache"
      ]
    ) "the workflow's jobs are ${toString jobNames}, not publish and cache"
    ++ t.expect (
      underOf publishJob "permissions" == [
        "      contents: write"
        "      id-token: write"
      ]
    ) "the job publish is not granted contents: write and id-token: write alone"
    ++ t.expect (
      underOf publishJob "concurrency" == [
        "      group: timber-publish"
        "      cancel-in-progress: false"
      ]
    ) "the job publish is not in the concurrency group timber-publish with cancel-in-progress: false"
    ++ t.expect (
      holds "fetch-depth: 0" publishJob && holds "fetch-tags: true" publishJob
    ) "the job publish does not check out every commit and tag"
    ++ t.expect (has ".*git log -1 --format='%\\(trailers:key=Sluice-Tested,valueonly\\)' \"\\$GITHUB_SHA\".*" landed) "the step landed does not read the head's Sluice-Tested trailer"
    ++ t.expect (holds "if: steps.landed.outputs.tested != ''" publish) "the step publish does not run only where landed found the trailer"
    ++ t.expect (holds "timber() { nix run .#timber -- \"$@\"; }" publish) "the step publish does not run the timber the flake's lock pins"
    ++ t.expect (
      publishLine != null
    ) "the step publish does not run timber publish \"$GITHUB_SHA\" --json"
    ++
      before publishLine followLine
        "the step publish does not run timber follow \"$version\" after timber publish"
    ++
      t.expect
        (
          holds "TIMBER_DRIVE: \${{ vars.TIMBER_DRIVE }}" publish
          && holds "TIMBER_REGISTRY: \${{ vars.TIMBER_REGISTRY }}" publish
          && holds "GH_TOKEN: \${{ github.token }}" publish
        )
        "the step publish is not given TIMBER_DRIVE and TIMBER_REGISTRY from the repository's variables and GH_TOKEN"
    ++ t.expect (holds "signer = \"main\"" publish) "the step publish does not sign as main";

  "A second job with the identity token" =
    let
      granted = builtins.filter (name: holds "id-token: write" (jobOf name)) jobNames;
    in
    t.expect (
      granted == [ "publish" ]
    ) "jobs ${toString granted} are granted id-token: write, not publish alone"
    ++ t.expect (
      blockOf "permissions" == [ "  contents: read" ]
    ) "the workflow's permissions are not contents: read alone";

  # The job cache calls the workflow cache with the release's tag, once
  # the publish has ended and given one.
  "The call" =
    t.expect (holds "tag: \${{ steps.publish.outputs.tag }}" (underOf publishJob "outputs")) "the job publish gives no output tag of its step publish"
    ++ t.expect (holds "needs: publish" cacheJob) "the job cache does not need publish"
    ++ t.expect (holds "if: needs.publish.outputs.tag != ''" cacheJob) "the job cache runs where publish gives no tag"
    ++ t.expect (holds "uses: ./.github/workflows/cache.yml" cacheJob) "the job cache does not use ./.github/workflows/cache.yml"
    ++ t.expect (
      underOf cacheJob "with" == [ "      tag: \${{ needs.publish.outputs.tag }}" ]
    ) "the job cache does not give the workflow cache the tag publish gives, and nothing else"
    ++ t.expect (
      underOf cacheJob "permissions" == [ "      contents: read" ]
    ) "the job cache is not granted contents: read alone";

  # The publish gives a tag for a release alone: a version with a `-` is
  # a prerelease, and gives none.
  "A prerelease" =
    let
      outputs = builtins.filter (l: builtins.match ".*GITHUB_OUTPUT.*" l != null) publish;
    in
    before followLine caseLine "the step publish does not give the tag after timber follow"
    ++ t.expect (
      builtins.length caseOf == 4
      && builtins.match " *\\*-\\*\\) echo .*" (builtins.elemAt caseOf 1) != null
      && builtins.match ".*GITHUB_OUTPUT.*" (builtins.elemAt caseOf 1) == null
      && holds "*) echo \"tag=v$version\" >>\"$GITHUB_OUTPUT\" ;;" [ (builtins.elemAt caseOf 2) ]
    ) "the step publish's case on the version does not give tag=v$version for a version with no - alone"
    ++
      t.expect (outputs == [ (builtins.elemAt caseOf 2) ])
        "the step publish writes ${toString (builtins.length outputs)} lines to GITHUB_OUTPUT, not the release's tag alone";

  "Each action of the publish pinned by its commit" =
    let
      uses = captures " *-? *uses: (.*)" lines;
      pinned = builtins.filter (
        u: u != "./.github/workflows/cache.yml" && builtins.match "[^@]+@[0-9a-f]{40} # v[0-9.]+" u == null
      ) uses;
    in
    t.expect (pinned == [ ]) "an action is not pinned by its commit with its tag: ${toString pinned}";

  "The flake's publish policy has no finding" =
    let
      found = findings policy;
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);
}
