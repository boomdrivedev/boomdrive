# The cases on the install into every Claude Code home
# (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands):
# the step `activate.sh claude` each platform's activation runs, where and
# in which order, and the plugins it is given to install and to remove;
# and the step beside boom's module, which loads boom's plugin itself.
# Each case runs on nix-darwin and on NixOS, unless it names a platform.
t:
let
  inherit (t) lib outputs;

  crewOn = {
    services.crew = {
      enable = true;
      host = "host-a";
      settings = t.crewModule;
    };
  };

  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      withoutOf =
        given:
        t.darwinOf [
          outputs.darwinModules.default
          given
        ];
      home = "/Users/alice";
      set = outputs.packages.aarch64-darwin;
    };
    NixOS = {
      system = t.nixosSystem;
      withoutOf =
        given:
        t.nixosOf [
          outputs.nixosModules.default
          {
            services = {
              boomdrive.user = "alice";
              flume.user = "alice";
            };
          }
          given
        ];
      home = "/home/alice";
      set = outputs.packages.x86_64-linux;
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  activate = builtins.unsafeDiscardStringContext "${../modules/activate.sh}";
  plain = builtins.unsafeDiscardStringContext;

  # NixOS's user activation snippets, by name, as the modules define them.
  userScripts =
    evaluated: lib.foldl' (a: b: a // b) { } evaluated.options.system.userActivationScripts.definitions;
  # The text the runner's user's steps are in: on nix-darwin the system's
  # postActivation, on NixOS the runner's own user snippet.
  activationOf =
    platform: evaluated:
    plain (
      if platform == "nix-darwin" then
        evaluated.config.system.activationScripts.postActivation.text
      else
        (userScripts evaluated).boomdrive.text or ""
    );
  linesOf =
    platform: evaluated: map lib.trim (lib.splitString "\n" (activationOf platform evaluated));
  # Every text of a system's activation that a step could stand in: on
  # nix-darwin its activation script, on NixOS each activation and user
  # activation snippet.
  everyText =
    platform: evaluated:
    if platform == "nix-darwin" then
      [ (plain evaluated.config.system.activationScripts.script.text) ]
    else
      map (step: plain (if builtins.isString step then step else toString (step.text or ""))) (
        builtins.attrValues evaluated.config.system.activationScripts
        ++ builtins.attrValues (userScripts evaluated)
      );
  isStep = lib.hasInfix "-activate.sh claude ";
  stepsOf = platform: evaluated: lib.filter isStep (linesOf platform evaluated);
  indexOf = holds: lines: lib.lists.findFirstIndex holds null lines;

  # The profiles' PATH of alice on each platform, then the operating
  # system's folders on nix-darwin.
  pathOf = {
    "nix-darwin" = lib.concatStringsSep ":" [
      "/etc/profiles/per-user/alice/bin"
      "/Users/alice/.nix-profile/bin"
      "/Users/alice/.local/state/nix/profile/bin"
      "/run/current-system/sw/bin"
      "/nix/var/nix/profiles/default/bin"
      "/usr/local/bin"
      "/usr/bin"
      "/bin"
      "/usr/sbin"
      "/sbin"
    ];
    NixOS = lib.concatStringsSep ":" [
      "/etc/profiles/per-user/alice/bin"
      "/home/alice/.nix-profile/bin"
      "/home/alice/.local/state/nix/profile/bin"
      "/run/wrappers/bin"
      "/run/current-system/sw/bin"
      "/nix/var/nix/profiles/default/bin"
    ];
  };

  # The step the platform's activation runs, with the plugins `install`
  # and `remove`.
  stepOf =
    platform: evaluated: install: remove:
    let
      inherit (platforms.${platform}) home set;
      inherit (evaluated) config;
      path = pathOf.${platform};
      words = lib.concatStringsSep " " (
        [
          "claude"
          (lib.getExe' config.services.flume.package "flume")
          (lib.getExe evaluated.pkgs.jq)
          "${set.boomdrive-claude-plugins}"
        ]
        ++ install
        ++ [ "--" ]
        ++ remove
      );
      step = "/bin/sh ${activate} ${words} || true";
    in
    plain (
      if platform == "nix-darwin" then
        "sudo --user=alice -- /usr/bin/env HOME=${home} PATH=${path}:${home}/.local/bin ${step}"
      else
        "PATH=${path}:${home}/.local/bin ${evaluated.pkgs.runtimeShell} ${activate} ${words} || true"
    );

  every = [
    "timber"
    "flume"
    "sluice"
    "sluice-board"
    "crew"
    "worktrunk"
  ];
  # The marketplace's plugins that no tool of the set installs.
  uninstalled = [ ];

  # The step's plugins: the words between the marketplace and `--`, and
  # after `--`.
  pluginsOf =
    step:
    let
      words = lib.filter (word: word != "") (
        lib.splitString " " (
          lib.removeSuffix " || true" (lib.last (lib.splitString "-activate.sh claude " step))
        )
      );
      after = lib.drop 3 words;
      cut = indexOf (word: word == "--") after;
    in
    if cut == null then
      null
    else
      {
        install = lib.take cut after;
        remove = lib.drop (cut + 1) after;
      };
  pluginsAre =
    platform: what: evaluated: install: remove:
    let
      steps = stepsOf platform evaluated;
      given = if steps == [ ] then null else pluginsOf (builtins.head steps);
    in
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system ${what} fails: ${toString (t.failures evaluated)}"
    ++
      t.expect (builtins.length steps == 1)
        "the ${platform} system ${what} runs ${toString (builtins.length steps)} steps of activate.sh claude, not one"
    ++
      t.expect (given == { inherit install remove; })
        "the ${platform} step ${what} installs and removes ${builtins.toJSON given}, not ${
          builtins.toJSON { inherit install remove; }
        }";

  stepOnDarwin =
    let
      platform = "nix-darwin";
      evaluated = t.darwinSystem crewOn;
      lines = linesOf platform evaluated;
      expected = stepOf platform evaluated every uninstalled;
      steps = stepsOf platform evaluated;
      at = indexOf (line: line == expected) lines;
      before = [
        "flume-config.toml"
        "-activate.sh plugins "
      ];
    in
    t.expect (
      t.failures evaluated == [ ]
    ) "the nix-darwin system fails: ${toString (t.failures evaluated)}"
    ++
      t.expect (steps == [ expected ])
        "the nix-darwin activation's steps of activate.sh claude are ${builtins.toJSON steps}, not ${expected}"
    ++ lib.concatMap (
      word:
      let
        found = lib.filter (lib.hasInfix word) lines;
        index = indexOf (lib.hasInfix word) lines;
      in
      t.expect (
        builtins.length found == 1
      ) "the nix-darwin activation runs ${toString (builtins.length found)} lines naming ${word}, not one"
      ++ t.expect (
        at != null && index != null && index < at
      ) "the nix-darwin activation runs activate.sh claude before its line naming ${word}"
    ) before;

  stepOnNixOS =
    let
      platform = "NixOS";
      evaluated = t.nixosSystem crewOn;
      lines = linesOf platform evaluated;
      text = activationOf platform evaluated;
      expected = stepOf platform evaluated every uninstalled;
      steps = stepsOf platform evaluated;
      at = indexOf (line: line == expected) lines;
      after = index: index != null && at != null && index < at;
      pluginsAt = indexOf (lib.hasInfix "-activate.sh plugins ") lines;
      guarded = lib.splitString "if [ \"$(id -un)\" = alice ]; then" text;
      scripts = userScripts evaluated;
      others = lib.filter (name: name != "boomdrive") (builtins.attrNames scripts);
      deps = scripts.boomdrive.deps or [ ];
    in
    t.expect (t.failures evaluated == [ ]) "the NixOS system fails: ${toString (t.failures evaluated)}"
    ++
      t.expect (steps == [ expected ])
        "the NixOS user activation's steps of activate.sh claude are ${builtins.toJSON steps}, not ${expected}"
    ++ t.expect (after pluginsAt) "the NixOS user activation runs activate.sh claude before herdr's links: ${text}"
    ++ t.expect (
      builtins.length guarded == 2 && lib.hasInfix "-activate.sh claude " (builtins.elemAt guarded 1)
    ) "the NixOS user activation runs activate.sh claude outside its test of alice: ${text}"
    ++ t.expect (builtins.elem "flume" deps) "the NixOS user activation of the set's user depends on ${builtins.toJSON deps}, not Flume's"
    ++ lib.concatMap (
      name:
      t.expect (
        !isStep (plain (scripts.${name}.text or ""))
      ) "the NixOS user activation's ${name} runs activate.sh claude"
    ) others;

  # No step anywhere in the system's activation.
  noStep =
    platform: what: evaluated:
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system ${what} fails: ${toString (t.failures evaluated)}"
    ++ t.expect (
      !lib.any isStep (everyText platform evaluated)
    ) "a ${platform} system ${what} runs activate.sh claude";

  noStepWithout =
    platform:
    { withoutOf, ... }:
    noStep platform "with Flume and no runner" (withoutOf {
      services.flume.enable = true;
    });

  noStepWithoutFlume =
    platform:
    { system, ... }:
    noStep platform "with no Flume package" (system {
      services.flume.package = null;
    });

  everyPlugin =
    platform:
    { system, ... }:
    pluginsAre platform "with the runner and crew" (system crewOn) every uninstalled;

  # boom on beside the runner and crew: the step's lists are those of every
  # plugin, and it names no plugin of boom's, which boom's own module loads
  # (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands).
  boomBeside =
    platform:
    { system, set, ... }:
    let
      evaluated = system {
        imports = [ crewOn ];
        services.boom.enable = true;
      };
      what = "with the runner, crew and boom";
      steps = map builtins.unsafeDiscardStringContext (stepsOf platform evaluated);
      plugin = builtins.unsafeDiscardStringContext set.boom-claude-plugin.outPath;
    in
    pluginsAre platform what evaluated every uninstalled
    ++ t.expect (
      !lib.any (step: lib.hasInfix plugin step || lib.hasInfix "share/boom" step) steps
    ) "the ${platform} step ${what} names a plugin of boom's: ${builtins.toJSON steps}";

  noCrew =
    platform:
    { system, ... }:
    pluginsAre platform "without crew" (system { }) (lib.remove "crew" every) (
      uninstalled ++ [ "crew" ]
    );

  toolOff =
    platform:
    { system, ... }:
    pluginsAre platform "with timber off" (system {
      imports = [ crewOn ];
      services.timber.enable = false;
    }) (lib.remove "timber" every) (uninstalled ++ [ "timber" ]);

in
{
  "The step on nix-darwin" = stepOnDarwin;
  "The step on NixOS" = stepOnNixOS;
}
// onEach "No step without the runner" noStepWithout
// onEach "No step without Flume's package" noStepWithoutFlume
// onEach "Every plugin with the runner and crew" everyPlugin
// onEach "boom turned on with the runner and crew" boomBeside
// onEach "The plugins without crew" noCrew
// onEach "A tool turned off" toolOff
