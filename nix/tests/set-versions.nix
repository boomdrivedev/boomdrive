# The cases on the set's versions reaching Flume's configuration
# (flume-reads-the-sets-versions-from-its-managed-layers-set-table;
# the-set-gives-flume-its-versions-in-host-set): the option
# services.boomdrive.version, and Flume's `settings.set`, read from each
# platform's system, against the set's tag that the option holds and the
# flake's lib.versions of the platform's system. Each case runs on
# nix-darwin and on NixOS.
t:
let
  inherit (t) lib;

  # Flume's `settings.set` in `evaluated`: null where its settings hold
  # none, and the string "unread" where reading it fails.
  setOf =
    evaluated:
    let
      settings = evaluated.config.services.flume.settings;
      read = builtins.tryEval (builtins.deepSeq (settings.set or null) (settings.set or null));
    in
    if read.success then read.value else "unread";

  # services.boomdrive.version in `evaluated`, and the string "unread"
  # where reading it fails.
  optionOf =
    evaluated:
    let
      read = builtins.tryEval (
        builtins.deepSeq evaluated.config.services.boomdrive.version evaluated.config.services.boomdrive.version
      );
    in
    if read.success then read.value else "unread";

  # The messages of the assertions `evaluated` fails, or one saying it does
  # not evaluate.
  failuresOf =
    evaluated:
    let
      read = builtins.tryEval (builtins.deepSeq (t.failures evaluated) (t.failures evaluated));
    in
    if read.success then read.value else [ "the system does not evaluate" ];

  # The set's tag, which a flake that pins the set gives, and the set's
  # version, the tag without its `v`, which Flume's `[set]` takes.
  tag = t.setsTag;
  version = lib.removePrefix "v" tag;

  # A lock that pins the set, the input `boomdrive`, at v0.56.0
  # (pinned-tag.nix's cases).
  pinningLock = ./files/pinned-tag/at-a-tag.lock;

  # Each tool of lib.versions of `system` with a version, mapped to it.
  toolsOf =
    system:
    lib.filterAttrs (_: given: given != null) (
      builtins.mapAttrs (_: given: given.version) t.outputs.lib.versions.${system}
    );

  # Each platform's systems of the set's modules, each of the module
  # `given`: `system`, with the set's switch and the set's tag, as a flake
  # that pins the set gives it; `bare`, with the set's switch and no tag;
  # and `without`, with Flume's on, the set's switch off and no tag.
  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      versions = "aarch64-darwin";
      bare =
        given:
        t.darwinOf [
          t.outputs.darwinModules.default
          { services.boomdrive.enable = true; }
          given
        ];
      without =
        given:
        t.darwinOf [
          t.outputs.darwinModules.default
          { services.flume.enable = true; }
          given
        ];
    };
    NixOS = {
      system = t.nixosSystem;
      versions = "x86_64-linux";
      bare =
        given:
        t.nixosOf [
          t.outputs.nixosModules.default
          {
            services.boomdrive = {
              enable = true;
              user = "alice";
            };
          }
          given
        ];
      without =
        given:
        t.nixosOf [
          t.outputs.nixosModules.default
          {
            services.flume = {
              enable = true;
              user = "alice";
            };
          }
          given
        ];
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  # `evaluated` fails no assertion.
  failsNone =
    what: evaluated:
    t.expect (failuresOf evaluated == [ ]) "${what} fails: ${toString (failuresOf evaluated)}";

  # Flume's `set` in `evaluated` is `expected`.
  gives =
    what: evaluated: expected:
    let
      read = setOf evaluated;
    in
    t.expect (
      read == expected
    ) "${what} gives Flume's settings.set ${builtins.toJSON read}, not ${builtins.toJSON expected}";

  # The set's versions on the platform whose lib.versions are of `system`.
  expectedOf = system: {
    inherit version;
    tools = toolsOf system;
  };

  withSwitch =
    platform:
    { system, versions, ... }:
    let
      what = "a ${platform} system with the set's switch";
      evaluated = system { };
    in
    failsNone what evaluated ++ gives what evaluated (expectedOf versions);

  withoutSwitch =
    platform:
    { without, versions, ... }:
    let
      what = "a ${platform} system with Flume on, the set's switch off and the tag ${tag}";
      evaluated = without { services.boomdrive.version = tag; };
    in
    failsNone what evaluated ++ gives what evaluated (expectedOf versions);

  # The option is null where no flake gives the set's tag.
  optionsDefault =
    platform:
    { bare, ... }:
    let
      read = optionOf (bare { });
    in
    t.expect (
      read == null
    ) "a ${platform} system that sets no services.boomdrive.version gives it ${builtins.toJSON read}";

  # A value that is no release tag fails evaluation.
  noTag =
    platform:
    { bare, ... }:
    lib.concatMap
      (
        given:
        let
          read = optionOf (bare {
            services.boomdrive.version = given;
          });
        in
        t.expect (read == "unread")
          "a ${platform} system with services.boomdrive.version ${given} evaluates, giving ${builtins.toJSON read}"
      )
      [
        "0.56.0"
        "main"
      ];

  # The tag lib.pinnedTag reads from a pinning flake's lock.
  pinnedTag =
    platform:
    { bare, ... }:
    let
      read = optionOf (bare {
        services.boomdrive.version = t.outputs.lib.pinnedTag pinningLock "boomdrive";
      });
    in
    t.expect (read == "v0.56.0")
      "a ${platform} system given lib.pinnedTag of a lock that pins the set at v0.56.0 gives services.boomdrive.version ${builtins.toJSON read}";

  # The tag of a beta, with its prerelease, which lib.pinnedTag reads from
  # a lock that pins the set's beta.
  betaTag =
    platform:
    { bare, ... }:
    let
      read = optionOf (bare {
        services.boomdrive.version = t.outputs.lib.pinnedTag ./files/pinned-tag/at-a-beta.lock "boomdrive";
      });
    in
    t.expect (read == "v0.65.3-pre.5")
      "a ${platform} system given lib.pinnedTag of a lock that pins the set at v0.65.3-pre.5 gives services.boomdrive.version ${builtins.toJSON read}";

  pinsVersion =
    platform:
    { system, ... }:
    let
      read = (setOf (system { })).version or null;
    in
    t.expect (read == version)
      "a ${platform} system with the tag ${tag} gives Flume's settings.set.version ${builtins.toJSON read}, not ${version}";

  # With no tag, Flume's settings hold no `set`, with the set's switch or
  # without, and the system fails no assertion.
  noTagNoSet =
    platform:
    { bare, without, ... }:
    lib.concatMap
      (
        { what, evaluated }:
        failsNone what evaluated
        ++ t.expect (
          setOf evaluated == null
        ) "${what} gives Flume's settings.set ${builtins.toJSON (setOf evaluated)}"
      )
      [
        {
          what = "a ${platform} system with the set's switch and no tag";
          evaluated = bare { };
        }
        {
          what = "a ${platform} system with Flume on, the set's switch off and no tag";
          evaluated = without { };
        }
      ];

  setsTools =
    platform:
    { system, versions, ... }:
    let
      read = (setOf (system { })).tools or null;
      expected = toolsOf versions;
    in
    t.expect (expected != { }) "lib.versions.${versions} gives no tool a version"
    ++
      t.expect (read == expected)
        "a ${platform} system with the set's switch gives Flume's settings.set.tools ${builtins.toJSON read}, not lib.versions.${versions}'s ${builtins.toJSON expected}";

  # Flume's forms of `[set]` (Flume's design decisions 1 and 5 of its
  # change flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection):
  # a version is 1 to 64 characters, a digit first, then letters, digits,
  # `.`, `+`, `_` and `-`; a tool's name is 1 to 64 lowercase letters,
  # digits and `-`, a letter or a digit first; and the tools name at most
  # 63 other than `flume`.
  isVersion =
    given: builtins.isString given && builtins.match "[0-9][0-9A-Za-z.+_-]{0,63}" given != null;
  isName = given: builtins.match "[a-z0-9][a-z0-9-]{0,63}" given != null;

  inForms =
    platform:
    { system, ... }:
    let
      read = setOf (system { });
      tools = if builtins.isAttrs read then read.tools or { } else { };
      others = builtins.attrNames (removeAttrs tools [ "flume" ]);
    in
    t.expect
      (isVersion "0.1.0-preview.14" && !(isVersion "v0.55.9") && isName "worktrunk" && !(isName "Sluice"))
      "Flume's forms as the case reads them take v0.55.9 or Sluice, or refuse 0.1.0-preview.14 or worktrunk"
    ++ t.expect (builtins.isAttrs read) "a ${platform} system with the set's switch gives Flume's settings.set ${builtins.toJSON read}"
    ++
      t.expect (isVersion (read.version or null))
        "a ${platform} system with the set's switch gives Flume's settings.set.version ${
          builtins.toJSON (read.version or null)
        }, which Flume's [set] refuses"
    ++ lib.concatMap (
      tool:
      t.expect (isName tool) "a ${platform} system with the set's switch names the tool ${tool}, which Flume's [set] refuses"
      ++
        t.expect (isVersion tools.${tool})
          "a ${platform} system with the set's switch gives ${tool} the version ${builtins.toJSON tools.${tool}}, which Flume's [set] refuses"
    ) (builtins.attrNames tools)
    ++
      t.expect (builtins.length others <= 63)
        "a ${platform} system with the set's switch names ${toString (builtins.length others)} tools other than flume, more than Flume's [set] takes";

  # With the set's switch and Flume off, Flume's settings hold no `set`.
  withoutFlume =
    platform:
    { system, ... }:
    let
      read = setOf (system {
        services.flume.enable = false;
      });
    in
    t.expect (read == null)
      "a ${platform} system with the set's switch and Flume off gives Flume's settings.set ${builtins.toJSON read}";

  # A host's own set version that differs from the set's fails evaluation,
  # as it misstates what the machine runs.
  ownVersion =
    platform:
    { system, ... }:
    let
      read = setOf (system {
        services.flume.settings.set.version = "9.9.9";
      });
    in
    t.expect (read == "unread")
      "a ${platform} system with its own set.version 9.9.9 gives Flume's settings.set ${builtins.toJSON read}";

  forcedVersion =
    platform:
    { system, versions, ... }:
    let
      read = setOf (system {
        services.flume.settings.set.version = lib.mkForce "9.9.9";
      });
      expected = {
        version = "9.9.9";
        tools = toolsOf versions;
      };
    in
    t.expect (read == expected)
      "a ${platform} system with set.version forced to 9.9.9 gives Flume's settings.set ${builtins.toJSON read}, not ${builtins.toJSON expected}";
in
onEach "The option's default" optionsDefault
// onEach "A value that is no release tag" noTag
// onEach "The tag of a pinning flake's lock" pinnedTag
// onEach "The tag of a beta's pinning flake's lock" betaTag
// onEach "The set's versions with the set's switch" withSwitch
// onEach "The set's versions without the set's switch" withoutSwitch
// onEach "The set's version is its pin's" pinsVersion
// onEach "No tag, no set's versions" noTagNoSet
// onEach "Each tool's version is the set's" setsTools
// onEach "The set's versions in Flume's forms" inForms
// onEach "No set's versions without Flume" withoutFlume
// onEach "A host's own set version" ownVersion
// onEach "A host's forced set version" forcedVersion
