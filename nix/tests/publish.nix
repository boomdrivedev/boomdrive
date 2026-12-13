# The cases on how timber's publish versions the flake
# (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`): the
# flake's timber policy, .config/timber.toml, read as TOML, holds what the
# spec releases says of the component `flake`, its bump and the signer
# whose provenance a version counts on
# (`timber-signs-in-a-ci-job-by-its-workflow-identity`). One function,
# `findings`, gives a line for each break of those requirements, each
# naming its table or key, as channels.nix's does; the cases run it on the
# tree's policy and on copies that each case changes. timber reads the
# policy only at a landed revision
# (`the-policy-is-read-from-a-landed-revision`), so a case reads the
# worktree's file itself.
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

  "The flake's publish policy has no finding" =
    let
      found = findings policy;
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);
}
