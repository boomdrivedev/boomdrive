# The cases on how timber's publish versions the flake
# (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).
# First, the flake's timber policy, .config/timber.toml, read as TOML,
# holds what the spec releases says of the component `flake`, its outputs,
# its bump and the signer whose provenance a version counts on
# (`timber-signs-in-a-ci-job-by-its-workflow-identity`;
# `each-release-carries-install-sh-and-versions-json-as-the-flakes-outputs`),
# and of the component `policies`, the policy library, beside it alone,
# its paths, its prefix and its one output
# (`a-policy-is-a-released-file-that-a-repository-extends`).
# One function,
# `findings`, gives a line for each break of those requirements, each
# naming its table or key, as channels.nix's does; the cases run it on the
# tree's policy and on copies that each case changes. timber reads the
# policy only at a landed revision
# (`the-policy-is-read-from-a-landed-revision`), so a case reads the
# worktree's file itself. Then the workflow `publish`,
# .github/workflows/publish.yml, read line by line as yamlfmt lays it out,
# as workflow.nix reads cache.yml: its job `publish` logs in to GitHub's
# registry with its own token, then publishes the head of each push, which
# timber refuses where sluice did not land it, reading no trailer of the
# head (`publish-refuses-a-revision-that-has-not-landed`), and follows
# each version it named, of the flake and of the library, each by its
# component's name
# (`mains-ci-job-runs-timber-follow-after-its-publish`), and its job
# `cache` calls the workflow `cache` with each release's tag of the flake
# (`the-set-reaches-a-host-from-the-familys-cache`), passing it the
# service account's token by name. The timber it runs is the flake's input
# `timber-publish`, a release's Linux file by the hash flake.lock holds,
# and nothing that a host takes names that input. GitHub runs it; the
# gate holds what it says. Last, moon.yml, nix/moon.yml and .gitignore,
# read line by line as they are laid out, with policies/moon.yml: the moon
# task that makes each output, and dist/, where each writes, which git
# ignores.
t:
let
  inherit (t) flake lib;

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

  # The flake's outputs, each a file of its own bytes, and the moon task
  # that makes each.
  outputs = [
    "install.sh"
    "versions.json"
  ];
  tasks = {
    "install.sh" = "root:release-install";
    "versions.json" = "nix:release-versions";
  };

  # The policy library's component: its paths, its prefix, and its one
  # output, a file that its moon task makes.
  library = {
    paths = [ "policies/**" ];
    prefix = "policies-v";
    outputs = [ "recommended.toml" ];
    projections = {
      "recommended.toml" = "file";
    };
    task = "policies:release-recommended";
  };

  # A line for each break of the releases requirements `The flake is one
  # component of timber's policy`, `The policy library is a component of
  # timber's policy`, `Each output of the flake is a file that its moon
  # task makes`, `timber's policy keeps the flake's bump` and `A version of
  # the flake counts on main's provenance` in `policy`.
  findings =
    policy:
    let
      components = policy.component or [ ];
      flakes = builtins.filter (component: (component.name or null) == "flake") components;
      flake = if flakes == [ ] then null else builtins.head flakes;
      libraries = builtins.filter (component: (component.name or null) == "policies") components;
      policies = if libraries == [ ] then null else builtins.head libraries;
      projections = if flake == null then { } else flake.projections or { };
      built = policy.build.outputs or { };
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
      t.expect (builtins.elem (component.name or null) [
        "flake"
        "policies"
      ]) "[[component]] ${name} is a component beside flake and policies"
    ) components
    ++ lib.optionals (flake != null) (
      t.expect ((flake.outputs or null) == outputs)
        "[[component]] flake gives outputs ${json (flake.outputs or null)}, not install.sh and versions.json"
      ++ t.expect (
        (flake.prefix or null) == "v"
      ) "[[component]] flake gives the prefix ${json (flake.prefix or null)}, not v"
    )
    # The library, the second component, beside the flake.
    ++ t.expect (
      policies != null
    ) "[[component]] policies is not declared: the policy names no component policies"
    ++ t.expect (
      builtins.length libraries <= 1
    ) "[[component]] policies is declared ${toString (builtins.length libraries)} times, not once"
    ++ lib.optionals (policies != null) (
      t.expect (
        (policies.paths or null) == library.paths
      ) "[[component]] policies gives the paths ${json (policies.paths or null)}, not policies/**"
      ++ t.expect (
        (policies.prefix or null) == library.prefix
      ) "[[component]] policies gives the prefix ${json (policies.prefix or null)}, not policies-v"
      ++
        t.expect ((policies.outputs or null) == library.outputs)
          "[[component]] policies gives outputs ${json (policies.outputs or null)}, not recommended.toml"
      ++
        t.expect ((policies.projections or null) == library.projections)
          "[[component]] policies packs by the projections ${
            json (policies.projections or null)
          }, not recommended.toml by file"
    )
    ++
      t.expect ((built."recommended.toml".task or null) == library.task)
        "build.outputs.\"recommended.toml\" names the task ${
          json (built."recommended.toml".task or null)
        }, not ${library.task}"
    # Each output, a file that its moon task makes.
    ++ lib.concatMap (
      output:
      t.expect ((projections.${output} or null) == "file")
        "[[component]] flake packs ${output} by the projection ${
          json (projections.${output} or null)
        }, not file"
      ++ (
        if built ? ${output} then
          t.expect ((built.${output}.task or null) == tasks.${output})
            "build.outputs.\"${output}\" names the task ${
              json (built.${output}.task or null)
            }, not ${tasks.${output}}"
        else
          [
            "build.outputs.\"${output}\" is not declared: no task makes ${output}, which ${tasks.${output}} makes"
          ]
      )
    ) outputs
    ++ lib.concatMap (
      name:
      t.expect (builtins.elem name outputs) "[[component]] flake packs by a projection ${name}, which is no output of it"
    ) (builtins.attrNames projections)
    ++ lib.concatMap (
      name:
      t.expect (builtins.elem name (outputs ++ library.outputs))
        "build.outputs.\"${name}\" names a task for ${name}, which is no output of the flake or the library"
    ) (builtins.attrNames built)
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
  # A copy of the tree's policy with `changed` laid over its component
  # `name`.
  copyComponent =
    name: changed:
    policy
    // {
      component = map (
        component:
        if (component.name or null) == name then lib.recursiveUpdate component changed else component
      ) policy.component;
    };
  copyFlake = copyComponent "flake";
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

  # The lines of the top-level block `key` of the workflow `workflow`,
  # after its own line, less the empty ones.
  blockIn =
    workflow: key:
    let
      from = lib.lists.findFirstIndex (l: l == "${key}:") null workflow;
      after = lib.drop (from + 1) workflow;
      end = lib.lists.findFirstIndex (
        l: l != "" && builtins.match " .*" l == null
      ) (builtins.length after) after;
    in
    if from == null then [ ] else builtins.filter (l: l != "") (lib.take end after);
  blockOf = blockIn lines;
  on = blockOf "on";
  jobs = blockOf "jobs";
  jobNames = captures "  ([a-z_-]+):.*" jobs;

  # The lines of the job `name` of the jobs `given`, after its own line, up
  # to the next line of the jobs' indent, a job's or a comment's.
  jobIn =
    given: name:
    let
      from = lib.lists.findFirstIndex (l: l == "  ${name}:") null given;
      after = lib.drop (from + 1) given;
      end = lib.lists.findFirstIndex (
        l: builtins.match "  [^ ].*" l != null
      ) (builtins.length after) after;
    in
    if from == null then [ ] else lib.take end after;
  jobOf = jobIn jobs;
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
  login = stepOf "login";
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

  # The publish's script, from its configuration to the tag. The line that
  # runs timber publish keeps its exit code in `published`.
  publishText = "timber publish \"$GITHUB_SHA\" --json >\"$RUNNER_TEMP/published.json\" || published=$?";
  publishLine = at publishText publish;
  # What the step does where the publish fails: it prints the answer
  # timber wrote, and nothing of its own, and ends with timber's exit code.
  failed = [
    "          if [ \"$published\" -ne 0 ]; then"
    "            cat \"$RUNNER_TEMP/published.json\""
    "            exit \"$published\""
    "          fi"
  ];
  followFlake = at "timber follow --component flake \"$flake\"" publish;
  followLibrary = at "timber follow --component policies \"$policies\"" publish;
  caseLine = at "case $flake in" publish;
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

  # A line for each break of the releases requirement `The publish runs a
  # timber of its own` in the step `step`: it reads the folder of the input
  # timber-publish by the lock, runs the timber in it, both before it
  # publishes, and runs no timber of the set.
  timberFindings =
    step:
    let
      read = at "timber_publish=$(nix eval --raw --file nix/inputs.nix paths.timber-publish)" step;
      run = at "timber() { \"$timber_publish/timber\" \"$@\"; }" step;
    in
    before read run
      "the step publish does not read timber-publish by the lock and then run the timber in it"
    ++
      before run (at publishText step)
        "the step publish runs timber publish before it names timber-publish's timber"
    ++ map (l: "the step publish runs the set's timber, .#timber, which hosts get: ${l}") (
      builtins.filter (lib.hasInfix ".#timber") step
    );
  # The step publish run by the set's timber.
  publishBySet = map (
    l: if lib.hasInfix "timber() {" l then "          timber() { nix run .#timber -- \"$@\"; }" else l
  ) publish;

  # A line for each line of the step `step` that runs timber follow with no
  # --component, which timber needs where the policy declares two.
  followFindings =
    step:
    map (l: "the step publish runs timber follow with no --component: ${l}") (
      builtins.filter (l: names "timber follow" l && !(names "--component" l)) step
    );
  # The step publish with its follow of the flake naming no component.
  followUnnamed = map (
    l:
    if holds "timber follow --component flake \"$flake\"" [ l ] then
      "            timber follow \"$flake\""
    else
      l
  ) publish;

  # A line for each break of the releases requirement `timber judges
  # whether sluice landed the head` in the job `job`
  # (`publish-refuses-a-revision-that-has-not-landed`): a line, not a
  # comment's, that reads a trailer of the head, Sluice-Tested among them,
  # and a step, or the job itself, run under an if.
  landingFindings =
    job:
    let
      code = builtins.filter (l: builtins.match " *#.*" l == null) job;
    in
    map (l: "the job publish reads a trailer of the head: ${l}") (
      builtins.filter (l: names "Sluice-Tested" l || lib.hasInfix "%(trailers" l) code
    )
    ++ map (l: "the job publish runs a step under an if, not at each push: ${l}") (
      builtins.filter (l: builtins.match " *(- )?if:.*" l != null) code
    );
  # Two copies of the job publish: one with a step that reads sluice's
  # trailer, and one with its step publish run under an if on that step's
  # answer.
  trailerRead = publishJob ++ [
    "      - name: Read whether sluice landed the head"
    "        id: landed"
    "        run: |"
    "          tested=$(git log -1 --format='%(trailers:key=Sluice-Tested,valueonly)' \"$GITHUB_SHA\" | sed -n '/./{p;q;}')"
    "          echo \"tested=$tested\" >>\"$GITHUB_OUTPUT\""
  ];
  publishUnder = lib.concatMap (
    l:
    [ l ] ++ lib.optional (l == "        id: publish") "        if: steps.landed.outputs.tested != ''"
  ) publishJob;

  # A line for each break of the releases requirement `The publish job runs
  # moon at the tree's pin` in the workflow `workflow`, a line each: its job
  # publish runs moonrepo/setup-toolchain, which installs proto and no tool
  # of .prototools, and then proto install moon, both before the line that
  # runs timber publish, and no line names a version of moon.
  moonFindings =
    workflow:
    let
      job = jobIn (blockIn workflow "jobs") "publish";
      setup = lib.lists.findFirstIndex (
        l: builtins.match " *(- )?uses: moonrepo/setup-toolchain@.*" l != null
      ) null job;
      install = at "run: proto install moon" job;
      published = at publishText job;
      versioned = builtins.filter (
        l: builtins.match ".*(moon-version|moon(@| *[=:]? *)v?[0-9]+\\.[0-9]+).*" l != null
      ) workflow;
    in
    t.expect (setup != null) "the job publish runs no moonrepo/setup-toolchain, which installs proto"
    ++ t.expect (
      install != null
    ) "the job publish runs no proto install moon, which installs the moon .prototools pins"
    ++ t.expect (
      setup == null || install == null || setup < install
    ) "the job publish runs proto install moon before moonrepo/setup-toolchain installs proto"
    ++ t.expect (
      install == null || published == null || install < published
    ) "the job publish installs moon after the step that runs timber publish"
    ++ t.expect (
      !(has " *auto-install: *'?true'?" job)
    ) "the job publish installs every tool of .prototools, Rust among them"
    ++ t.expect (
      versioned == [ ]
    ) "the workflow names a version of moon: ${lib.concatStringsSep "; " versioned}";

  # The tree's step that installs moon, and a copy of the workflow with it
  # moved after the step that runs timber publish.
  installStep = [
    "      - name: Install the moon .prototools pins"
    "        run: proto install moon"
  ];
  installAt = lib.lists.findFirstIndex (l: l == builtins.head installStep) null lines;
  moonAfterPublish =
    let
      without = lib.take installAt lines ++ lib.drop (installAt + builtins.length installStep) lines;
      # The step publish's last line, the last `fi` of the job's steps.
      lastAt =
        builtins.length without
        - 1
        - lib.lists.findFirstIndex (l: l == "          fi") null (lib.reverseList without);
    in
    lib.take (lastAt + 1) without ++ installStep ++ lib.drop (lastAt + 1) without;

  # A moon.yml, a line each, and the lines of its task `name`, after its
  # own line, up to the next line of the tasks' indent or less, a task's
  # or a comment's.
  moonOf = file: lib.splitString "\n" (builtins.readFile file);
  taskOf =
    from: name:
    let
      start = lib.lists.findFirstIndex (l: l == "  ${name}:") null from;
      after = lib.drop (start + 1) from;
      end = lib.lists.findFirstIndex (
        l: builtins.match " {0,2}[^ ].*" l != null
      ) (builtins.length after) after;
    in
    if start == null then [ ] else lib.take end after;
  rootMoon = moonOf ../../moon.yml;
  releaseInstall = taskOf rootMoon "release-install";
  releaseVersions = taskOf (moonOf ../moon.yml) "release-versions";
  releaseRecommended = taskOf (moonOf ../../policies/moon.yml) "release-recommended";
  format = taskOf rootMoon "format";
  ignored = lib.splitString "\n" (builtins.readFile ../../.gitignore);

  # An output task's breaks: it is declared, carries no layer's tag, and
  # runs from the workspace root by moon's system toolchain alone.
  outputTask =
    name: task:
    if task == [ ] then
      [ "moon declares no task ${name}" ]
    else
      t.expect (!(has " *tags:.*" task)) "the task ${name} carries a layer's tag"
      ++ t.expect (holds "toolchains: ['system']" task) "the task ${name} does not run by moon's system toolchain alone"
      ++ t.expect (holds "options: {runFromWorkspaceRoot: true}" task) "the task ${name} does not run from the workspace root";
in
{
  "The component" =
    let
      found = of [ "[[component]]" ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A component with no versions.json" =
    let
      found = findings (copyFlake {
        outputs = [ "install.sh" ];
      });
    in
    t.expect (
      naming "versions.json" (naming "outputs" found) != [ ]
    ) "no finding names outputs and versions.json where the flake's outputs are install.sh alone";

  "The outputs' projections and tasks" =
    let
      found = of [
        "[[component]] flake packs"
        "build."
      ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "An output with no task" =
    let
      found = findings (
        policy
        // {
          build = policy.build // {
            outputs = removeAttrs policy.build.outputs [ "versions.json" ];
          };
        }
      );
    in
    t.expect (
      naming "nix:release-versions" (naming "versions.json" found) != [ ]
    ) "no finding names versions.json and nix:release-versions where no task makes versions.json";

  "An output of another projection" =
    let
      found = findings (copyFlake {
        projections."install.sh" = "npm";
      });
    in
    t.expect (
      naming "npm" (naming "install.sh" found) != [ ]
    ) "no finding names install.sh and npm where install.sh is packed by npm";

  # root:release-install copies the tree's install.sh, unchanged, to
  # dist/install.sh, reading install.sh alone.
  "The release's install.sh is the tree's" =
    outputTask "release-install" releaseInstall
    ++ t.expect (holds "script: 'mkdir -p dist && cp install.sh dist/install.sh'" releaseInstall) "the task release-install does not copy install.sh to dist/install.sh"
    ++ t.expect (holds "inputs: ['/install.sh']" releaseInstall) "the task release-install does not read install.sh alone"
    ++ t.expect (holds "outputs: ['/dist/install.sh']" releaseInstall) "the task release-install does not declare dist/install.sh as its one output";

  # nix:release-versions writes the flake's lib.versionsJson, unchanged, to
  # dist/versions.json, reading the flake's files.
  "The release's versions.json is the flake's" =
    outputTask "release-versions" releaseVersions
    ++ t.expect (has " *script: 'mkdir -p dist && .*nix eval --raw \\.#lib\\.versionsJson > dist/versions\\.json'" releaseVersions) "the task release-versions does not write the flake's lib.versionsJson to dist/versions.json"
    ++ t.expect (holds "inputs: ['/flake.nix', '/flake.lock', '/nix/**/*']" releaseVersions) "the task release-versions does not read the flake's files"
    ++ t.expect (holds "outputs: ['/dist/versions.json']" releaseVersions) "the task release-versions does not declare dist/versions.json as its one output";

  # policies:release-recommended copies the tree's recommended.toml,
  # unchanged, to dist/recommended.toml, reading it alone.
  "The library's release carries the recommended policy as it is" =
    outputTask "release-recommended" releaseRecommended
    ++ t.expect (holds "script: 'mkdir -p dist && cp policies/recommended.toml dist/recommended.toml'" releaseRecommended) "the task release-recommended does not copy policies/recommended.toml to dist/recommended.toml"
    ++ t.expect (holds "inputs: ['/policies/recommended.toml']" releaseRecommended) "the task release-recommended does not read policies/recommended.toml alone"
    ++ t.expect (holds "outputs: ['/dist/recommended.toml']" releaseRecommended) "the task release-recommended does not declare dist/recommended.toml as its one output";

  "git ignores what the output tasks write" =
    t.expect (builtins.elem "/dist" ignored) ".gitignore does not hold the line /dist"
    ++ t.expect (holds "- '!/dist/**/*'" format) "the task format does not give !/dist/**/* among its inputs";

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
    t.expect (
      naming "runner" found != [ ]
    ) "no finding names runner, a [[component]] beside flake and policies";

  "The library's component" =
    let
      found = of [
        "[[component]] policies"
        "build.outputs.\"recommended.toml\""
      ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "The library under the flake's prefix" =
    let
      found = findings (
        copyComponent "policies" {
          prefix = "v";
        }
      );
    in
    t.expect (
      naming "prefix" (naming "policies" found) != [ ]
    ) "no finding names policies and prefix where the library's prefix is v";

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

  # The publish runs at each push to main alone, publishes its head with
  # the publish's own timber, which judges whether sluice landed it, and then
  # follows each version it named, one run at a time.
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
        "      packages: write"
      ]
    ) "the job publish is not granted contents: write, id-token: write and packages: write alone"
    ++ t.expect (
      underOf publishJob "concurrency" == [
        "      group: timber-publish"
        "      cancel-in-progress: false"
      ]
    ) "the job publish is not in the concurrency group timber-publish with cancel-in-progress: false"
    ++ t.expect (
      holds "fetch-depth: 0" publishJob && holds "fetch-tags: true" publishJob
    ) "the job publish does not check out every commit and tag"
    ++ (landingFindings publishJob)
    ++ (timberFindings publish)
    ++ t.expect (
      publishLine != null
    ) "the step publish does not run timber publish \"$GITHUB_SHA\" --json"
    ++
      before publishLine followFlake
        "the step publish does not run timber follow --component flake \"$flake\" after timber publish"
    ++
      before followFlake followLibrary
        "the step publish does not run timber follow --component policies \"$policies\" after the flake's follow"
    ++ t.expect (
      holds "flake=$(version_of flake)" publish && holds "policies=$(version_of policies)" publish
    ) "the step publish does not take the flake's and the library's versions by their names"
    ++ (followFindings publish)
    ++
      t.expect
        (
          holds "TIMBER_DRIVE: \${{ vars.TIMBER_DRIVE }}" publish
          && holds "TIMBER_REGISTRY: \${{ vars.TIMBER_REGISTRY }}" publish
          && holds "GH_TOKEN: \${{ github.token }}" publish
        )
        "the step publish is not given TIMBER_DRIVE and TIMBER_REGISTRY from the repository's variables and GH_TOKEN"
    ++ t.expect (holds "signer = \"main\"" publish) "the step publish does not sign as main";

  "The publish by the set's timber" = t.expect (
    naming ".#timber" (timberFindings publishBySet) != [ ]
  ) "no finding names .#timber where the step publish runs the set's timber";

  # The input is the Linux file of one release of timber's, no flake, and
  # flake.lock holds the hash of what it unpacks to.
  "The publish's timber" =
    let
      input = flake.inputs.timber-publish or { };
      node = t.lock.nodes.${t.lock.nodes.${t.lock.root}.inputs.timber-publish or ""} or { };
      url = input.url or "";
    in
    t.expect
      (
        builtins.match "https://github\\.com/boomdrivedev/timber/releases/download/v[0-9]+\\.[0-9]+\\.[0-9]+/timber-x86_64-linux\\.tar\\.gz" url
        != null
      )
      "flake.nix's timber-publish is ${builtins.toJSON url}, not timber-x86_64-linux.tar.gz of a release of timber's"
    ++ t.expect (!(input.flake or true) && !(node.flake or true)) "timber-publish is taken as a flake"
    ++ t.expect (
      (node.locked.url or null) == url && lib.hasPrefix "sha256-" (node.locked.narHash or "")
    ) "flake.lock does not lock timber-publish's file by its hash";

  # Nothing that a host takes names the publish's timber (the releases
  # requirement `A host takes nothing of the publish's timber`): with the input
  # taken away, the flake gives the same packages on each system and the
  # same versions.json.
  "A host takes nothing of the publish's timber" =
    let
      without = flake.outputs (
        removeAttrs t.inputs [ "timber-publish" ]
        // {
          inherit (t) self;
        }
      );
      paths =
        outputs:
        lib.genAttrs t.systems (
          system:
          lib.mapAttrs (_: p: builtins.unsafeDiscardStringContext p.drvPath) outputs.packages.${system}
        );
    in
    t.expect (paths t.outputs == paths without) "a package of the flake takes timber-publish"
    ++ t.expect (
      t.outputs.lib.versionsJson == without.lib.versionsJson
    ) "versions.json takes timber-publish"
    ++ t.expect (
      !(lib.hasInfix "timber-publish" t.outputs.lib.versionsJson)
    ) "versions.json names timber-publish";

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

  # Before the publish, the job logs in to GitHub's registry with its own
  # GITHUB_TOKEN by docker login, which writes it to Docker's
  # configuration, where timber's registry profile reads it at use
  # (timber-keeps-no-credential;
  # the-registry-store-on-githubs-registry-asks-to-pull-and-push). No
  # other job may push to the registry.
  "The registry's login" =
    let
      granted = builtins.filter (name: holds "packages: write" (jobOf name)) jobNames;
    in
    t.expect (login != [ ]) "the job publish has no step login"
    ++ t.expect (holds "GITHUB_TOKEN: \${{ github.token }}" login) "the step login is not given GITHUB_TOKEN from the job's own token"
    ++ t.expect (holds "run: docker login ghcr.io --username \"$GITHUB_ACTOR\" --password-stdin <<<\"$GITHUB_TOKEN\"" login) "the step login does not log in to ghcr.io with GITHUB_TOKEN on standard input"
    ++
      before (at "id: login" publishJob) (at "id: publish" publishJob)
        "the step login does not come before the step publish"
    ++ t.expect (
      granted == [ "publish" ]
    ) "jobs ${toString granted} are granted packages: write, not publish alone";

  # The job cache calls the workflow cache with the release's tag, once
  # the publish has passed and given one. Its if names no status function,
  # so GitHub skips it where timber refused the publish.
  "The call" =
    t.expect (holds "tag: \${{ steps.publish.outputs.tag }}" (underOf publishJob "outputs")) "the job publish gives no output tag of its step publish"
    ++ t.expect (holds "needs: publish" cacheJob) "the job cache does not need publish"
    ++ t.expect (holds "if: needs.publish.outputs.tag != ''" cacheJob) "the job cache runs where publish gives no tag"
    ++ t.expect (
      !(has ".*(always|failure|cancelled)\\(\\).*" cacheJob)
    ) "the job cache names a status function, so it can run where timber refused the publish"
    ++ t.expect (holds "uses: ./.github/workflows/cache.yml" cacheJob) "the job cache does not use ./.github/workflows/cache.yml"
    ++ t.expect (
      underOf cacheJob "with" == [ "      tag: \${{ needs.publish.outputs.tag }}" ]
    ) "the job cache does not give the workflow cache the tag publish gives, and nothing else"
    ++ t.expect (
      underOf cacheJob "permissions" == [ "      contents: read" ]
    ) "the job cache is not granted contents: read alone";

  # The job cache passes the workflow cache the service account's token by
  # name: a called workflow gets no secret that its caller does not pass,
  # an environment's among them, and inherit would pass every secret.
  "The token passed by name" =
    t.expect
      (
        underOf cacheJob "secrets" == [
          "      OP_SERVICE_ACCOUNT_TOKEN: \${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}"
        ]
      )
      "the job cache does not pass the workflow cache OP_SERVICE_ACCOUNT_TOKEN by name, and no other secret"
    ++ t.expect (!has " *secrets: *inherit.*" lines) "a job passes every secret by secrets: inherit";

  # The publish gives a tag for a release alone: a version with a `-` is
  # a prerelease, and gives none.
  "A prerelease" =
    let
      outputs = builtins.filter (l: builtins.match ".*GITHUB_OUTPUT.*" l != null) publish;
    in
    before followFlake caseLine "the step publish does not give the tag after the flake's timber follow"
    ++
      t.expect
        (
          builtins.length caseOf == 4
          && builtins.match " *\\*-\\*\\) echo .*" (builtins.elemAt caseOf 1) != null
          && builtins.match ".*GITHUB_OUTPUT.*" (builtins.elemAt caseOf 1) == null
          && holds "*) echo \"tag=v$flake\" >>\"$GITHUB_OUTPUT\" ;;" [ (builtins.elemAt caseOf 2) ]
        )
        "the step publish's case on the flake's version does not give tag=v$flake for a version with no - alone"
    ++
      t.expect (outputs == [ (builtins.elemAt caseOf 2) ])
        "the step publish writes ${toString (builtins.length outputs)} lines to GITHUB_OUTPUT, not the release's tag alone";

  # The version the tag is made of is the flake's, selected by the
  # component's name from the publish's answer, never the first
  # component's.
  "The flake's version alone" =
    t.expect (holds "jq -r --arg component \"$1\" '[.value.components[]? | select(.component == $component) | .value.version // empty] | first // empty' \"$RUNNER_TEMP/published.json\"" publish) "the step publish does not select a component's version by its name"
    ++ t.expect (holds "flake=$(version_of flake)" publish) "the step publish does not take the flake's version by its name"
    ++ t.expect (
      !(lib.any (lib.hasInfix ".value.components[]?.value.version") publish)
    ) "the step publish takes a version of the first component, whatever its name";

  "A follow that names no component" = t.expect (
    naming "--component" (naming "timber follow" (followFindings followUnnamed)) != [ ]
  ) "no finding names timber follow and --component where the flake's follow names no component";

  # A job that reads sluice's trailer to learn whether sluice landed the
  # head is a second owner of timber's question, and reads the wrong fact:
  # Sluice-Tested names a tested tree, and a landing beside the chain
  # carries none (a-landing-beside-names-its-own-verdict-passed-with-nothing-run).
  "A publish job that reads sluice's trailer" = t.expect (
    naming "Sluice-Tested" (landingFindings trailerRead) != [ ]
  ) "no finding names Sluice-Tested where the job publish reads the head's Sluice-Tested trailer";

  "A publish step under an if" = t.expect (
    naming "if:" (landingFindings publishUnder) != [ ]
  ) "no finding names if: where the step publish runs only where a step found sluice's trailer";

  # Where timber's publish fails, the step prints the JSON answer timber
  # wrote, its refusal of a head that did not land among them, and ends
  # with timber's own exit code, before it reads a version
  # (absent-refused-and-unreadable-are-three-answers).
  "A publish that fails" =
    t.expect (
      publishLine != null
      && publishLine > 0
      && builtins.elemAt publish (publishLine - 1) == "          published=0"
    ) "the step publish does not set published=0 on the line before timber publish"
    ++
      t.expect
        (publishLine != null && lib.sublist (publishLine + 1) (builtins.length failed) publish == failed)
        "the step publish does not print the answer timber wrote and end with timber's exit code, and nothing else, where its publish fails";

  "The publish job's moon" =
    let
      found = moonFindings lines;
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "moon after the publish" =
    t.expect (
      installAt != null && lib.sublist installAt (builtins.length installStep) lines == installStep
    ) "the workflow's step that installs moon is not ${lib.concatStringsSep " / " installStep}"
    ++
      t.expect
        (
          installAt == null || naming "timber publish" (naming "moon" (moonFindings moonAfterPublish)) != [ ]
        )
        "no finding names moon and timber publish where moon is installed after the step that runs timber publish";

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
