# The cases on the agents' two users (agent-users.nix): the setting,
# services.boomdrive.agentUsers.enable, off by default with the set's
# switch or without
# (a-persons-own-mac-with-no-cloud-runs-agents-as-the-person), and with it
# on the two system users, each in its own group alone with a home that
# only it reads, and the one sudo rule that lets the set's user alone run
# a program as either (agents-run-as-two-users-of-their-own;
# the-set-makes-the-agents-two-users-and-lets-only-the-sets-user-run-as-them).
# Each case runs on nix-darwin and on NixOS, with the set's user alice,
# unless it names a platform.
t:
let
  inherit (t) lib outputs;

  # Each platform's systems: `system` with the set's switch, `withoutOf`
  # without it, NixOS's with the set's user alice.
  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      withoutOf =
        given:
        t.darwinOf [
          outputs.darwinModules.default
          given
        ];
      setsUserOption = "system.primaryUser";
    };
    NixOS = {
      system = t.nixosSystem;
      withoutOf =
        given:
        t.nixosOf [
          outputs.nixosModules.default
          { services.boomdrive.user = "alice"; }
          given
        ];
      setsUserOption = "services.boomdrive.user";
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  names = [
    "boomdrive-operation"
    "boomdrive-construction"
  ];
  on = {
    services.boomdrive.agentUsers.enable = true;
  };

  noFailure =
    platform: what: evaluated:
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system ${what} fails: ${toString (t.failures evaluated)}";
  failuresName =
    platform: what: evaluated: options:
    let
      failures = toString (t.failures evaluated);
    in
    lib.concatMap (
      option:
      t.expect (lib.hasInfix option failures) "a ${platform} system ${what} fails naming no ${option}: ${failures}"
    ) options;

  # The users a system declares of `wanted`.
  declared = evaluated: wanted: lib.filter (name: evaluated.config.users.users ? ${name}) wanted;

  # The users `wanted` are declared, each in the group of its own name,
  # which the system declares: on NixOS a system user, and on nix-darwin
  # a user nix-darwin makes, its `gid` its group's.
  usersHeld =
    platform: what: evaluated: wanted:
    let
      inherit (evaluated.config) users;
    in
    lib.concatMap (
      name:
      if !users.users ? ${name} then
        [ "a ${platform} system ${what} declares no user ${name}" ]
      else
        let
          user = users.users.${name};
        in
        t.expect (users.groups ? ${name}) "a ${platform} system ${what} declares no group ${name}"
        ++ (
          if platform == "NixOS" then
            t.expect user.isSystemUser "${name} on a ${platform} system ${what} is no system user"
            ++ t.expect (user.group == name) "${name}'s group on a ${platform} system ${what} is ${user.group}"
          else
            t.expect (builtins.elem name users.knownUsers) "${name} on a ${platform} system ${what} is no user nix-darwin makes"
            ++ t.expect (
              users.groups ? ${name} && user.gid == users.groups.${name}.gid
            ) "${name}'s gid on a ${platform} system ${what} is ${toString user.gid}, not its group's"
        )
    ) wanted;

  # The post-activation's lines on nix-darwin, and the index of the first
  # holding `word`, or null.
  linesOf =
    evaluated:
    lib.splitString "\n" (
      builtins.unsafeDiscardStringContext evaluated.config.system.activationScripts.postActivation.text
    );
  firstOf =
    lines: word:
    let
      found = lib.findFirst (i: lib.hasInfix word (builtins.elemAt lines i)) null (
        lib.range 0 (builtins.length lines - 1)
      );
    in
    found;

  # The system's sudo rules that name a user of `wanted`: on NixOS each
  # entry of security.sudo.extraRules whose users or runAs names one, and on
  # nix-darwin each line of security.sudo.extraConfig that names one.
  sudoLinesOf =
    evaluated:
    let
      given = evaluated.config.security.sudo.extraConfig or null;
    in
    if given == null then [ ] else lib.filter (line: line != "") (lib.splitString "\n" given);
  rulesNaming =
    platform: evaluated: wanted:
    if platform == "NixOS" then
      lib.filter (
        rule: lib.any (name: builtins.elem name rule.users || lib.hasInfix name rule.runAs) wanted
      ) evaluated.config.security.sudo.extraRules
    else
      lib.filter (line: lib.any (name: lib.hasInfix name line) wanted) (sudoLinesOf evaluated);

  offHeld =
    platform: what: evaluated:
    noFailure platform what evaluated
    ++ t.expect (
      !evaluated.config.services.boomdrive.agentUsers.enable
    ) "services.boomdrive.agentUsers.enable is on on a ${platform} system ${what}"
    ++ t.expect (
      declared evaluated names == [ ]
    ) "a ${platform} system ${what} declares ${toString (declared evaluated names)}"
    ++
      t.expect (rulesNaming platform evaluated names == [ ])
        "a ${platform} system ${what} gives the sudo rules ${
          builtins.toJSON (rulesNaming platform evaluated names)
        }";
in
onEach "Off with the set's switch" (
  platform:
  { system, ... }:
  offHeld platform "with the set's switch" (system { })
)
// onEach "Off without the set's switch" (
  platform:
  { withoutOf, ... }:
  offHeld platform "without the set's switch" (withoutOf { })
)
// onEach "The two users" (
  platform:
  { system, ... }:
  let
    evaluated = system on;
  in
  noFailure platform "with the setting on" evaluated
  ++ usersHeld platform "with the setting on" evaluated names
)
// onEach "The setting on without the set's switch" (
  platform:
  { withoutOf, ... }:
  let
    evaluated = withoutOf on;
  in
  noFailure platform "with the setting on without the set's switch" evaluated
  ++ usersHeld platform "with the setting on without the set's switch" evaluated names
)
// onEach "Names of the host's own" (
  platform:
  { system, ... }:
  let
    evaluated = system {
      imports = [ on ];
      services.boomdrive.agentUsers = {
        operation.name = "ops-agent";
        construction.name = "build-agent";
      };
    };
  in
  noFailure platform "with agent users of its own names" evaluated
  ++ usersHeld platform "with agent users of its own names" evaluated [
    "ops-agent"
    "build-agent"
  ]
  ++
    t.expect (declared evaluated names == [ ])
      "a ${platform} system with agent users of its own names declares ${toString (declared evaluated names)}"
)
// onEach "One name for both agent users" (
  platform:
  { system, ... }:
  failuresName platform "with one name for both agent users"
    (system {
      imports = [ on ];
      services.boomdrive.agentUsers = {
        operation.name = "agent";
        construction.name = "agent";
      };
    })
    [
      "services.boomdrive.agentUsers.operation.name"
      "services.boomdrive.agentUsers.construction.name"
    ]
)
// onEach "An agent user named as the set's user" (
  platform:
  { system, setsUserOption, ... }:
  failuresName platform "with an agent user named alice"
    (system {
      imports = [ on ];
      services.boomdrive.agentUsers.operation.name = "alice";
    })
    [
      "services.boomdrive.agentUsers.operation.name"
      setsUserOption
    ]
)
// onEach "The agents' users' example evaluates" (
  platform:
  { system, ... }:
  let
    example = import ./examples/agent-users.nix;
    evaluated = system example;
    text = evaluated.config.services.boomdrive.secretspec.text;
    file = if text == null then null else builtins.fromTOML (builtins.unsafeDiscardStringContext text);
    # The sudo rules that name an agent user, and whom each lets run a
    # program as one.
    rules = rulesNaming platform evaluated names;
    runners = map (
      rule: if platform == "NixOS" then rule.users else [ (builtins.head (lib.splitString " " rule)) ]
    ) rules;
  in
  noFailure platform "of README's example" evaluated
  ++ t.expect evaluated.config.services.boomdrive.agentUsers.enable "README's example on a ${platform} system leaves the setting off"
  ++ usersHeld platform "of README's example" evaluated names
  ++
    t.expect (rules != [ ] && lib.all (users: users == [ "alice" ]) runners)
      "README's example on a ${platform} system gives the sudo rules ${builtins.toJSON rules}, not the set's user's alone"
  ++
    t.expect (file == { defaults.provider = example.services.boomdrive.secretspec.provider; })
      "SecretSpec's file of README's example on a ${platform} system is ${builtins.toJSON file}, not its provider alone"
)
// onEach "Each tool's settings with the setting on" (
  platform:
  { system, ... }:
  let
    off = system { };
    onSystem = system on;
    # A tool's settings, as text with no store context, or null where the
    # system gives none.
    settingsOf =
      evaluated: tool:
      let
        given = evaluated.config.services.${tool}.settings or null;
      in
      if given == null then null else builtins.unsafeDiscardStringContext (builtins.toJSON given);
    differing = lib.filter (tool: settingsOf off tool != settingsOf onSystem tool) [
      "flume"
      "sluice"
      "timber"
    ];
  in
  noFailure platform "with the setting on" onSystem
  ++
    t.expect (differing == [ ])
      "a ${platform} system with the setting on gives ${toString differing} other settings than with it off"
)
// onEach "Each user in its own group alone" (
  platform:
  { system, ... }:
  let
    evaluated = system on;
    inherit (evaluated.config) users;
    listing = lib.filter (group: lib.any (name: builtins.elem name (group.members or [ ])) names) (
      builtins.attrValues users.groups
    );
  in
  noFailure platform "with the setting on" evaluated
  ++ lib.concatMap (
    name:
    if platform == "NixOS" then
      t.expect (users.users.${name}.extraGroups == [ ])
        "${name} on a NixOS system is in ${toString users.users.${name}.extraGroups}"
    else
      t.expect (
        users.users.${name}.gid == users.groups.${name}.gid
      ) "${name}'s gid on a nix-darwin system is not its own group's"
  ) names
  ++
    t.expect (listing == [ ])
      "a ${platform} system lists an agent user in the groups ${
        toString (map (group: group.name) listing)
      }"
)
// {
  "The rule on NixOS" =
    let
      evaluated = t.nixosSystem on;
      rules = evaluated.config.security.sudo.extraRules;
      held = lib.filter (
        rule:
        rule.users == [ "alice" ]
        &&
          rule.commands == [
            {
              command = "ALL";
              options = [ "NOPASSWD" ];
            }
          ]
      ) rules;
      runAs = map (rule: rule.runAs) held;
      agents = lib.filter (rule: lib.any (name: builtins.elem name rule.users) names) rules;
    in
    noFailure "NixOS" "with the setting on" evaluated
    ++
      t.expect (lib.sort lib.lessThan runAs == lib.sort lib.lessThan names)
        "NixOS's sudo rules let alice run every program with no password as ${toString runAs}, not as boomdrive-operation and boomdrive-construction alone"
    ++ t.expect (
      agents == [ ]
    ) "NixOS's sudo rules let an agent user run a program: ${builtins.toJSON agents}";

  "The rule on nix-darwin" =
    let
      evaluated = t.darwinSystem on;
      lines = sudoLinesOf evaluated;
      line = "alice ALL=(boomdrive-operation,boomdrive-construction) NOPASSWD: ALL";
      agents = lib.filter (given: lib.any (name: lib.hasPrefix name given) names) lines;
    in
    noFailure "nix-darwin" "with the setting on" evaluated
    ++ t.expect (builtins.elem line lines) "nix-darwin's security.sudo.extraConfig is ${builtins.toJSON lines}, holding no ${line}"
    ++
      t.expect (agents == [ ])
        "nix-darwin's security.sudo.extraConfig lets an agent user run a program: ${builtins.toJSON agents}";

  "A host's own sudo lines kept" =
    let
      own = "Defaults timestamp_timeout=0";
      evaluated = t.darwinSystem {
        imports = [ on ];
        security.sudo.extraConfig = own;
      };
      lines = sudoLinesOf evaluated;
    in
    noFailure "nix-darwin" "with sudo lines of its own" evaluated
    ++
      t.expect
        (
          builtins.elem own lines
          && builtins.elem "alice ALL=(boomdrive-operation,boomdrive-construction) NOPASSWD: ALL" lines
        )
        "nix-darwin's security.sudo.extraConfig with a line of the host's own is ${builtins.toJSON lines}, not the host's line and the set's";

  "No set's user on NixOS" =
    failuresName "NixOS" "with the setting on and no set's user"
      (t.nixosOf [
        outputs.nixosModules.default
        on
      ])
      [
        "services.boomdrive.user"
        "services.boomdrive.agentUsers.enable"
      ];

  "No set's user on nix-darwin" =
    let
      required =
        (t.darwinOf [
          outputs.darwinModules.default
          on
        ]).config.system.requiresPrimaryUser;
    in
    t.expect (builtins.elem "services.boomdrive.agentUsers.enable" required) "system.requiresPrimaryUser on a nix-darwin system with the setting on is ${toString required}, naming no services.boomdrive.agentUsers.enable";

  "No sudo on NixOS" =
    failuresName "NixOS" "with the setting on and sudo off"
      (t.nixosSystem {
        imports = [ on ];
        security.sudo.enable = false;
      })
      [
        "security.sudo.enable"
        "services.boomdrive.agentUsers.enable"
      ];

  "The homes on nix-darwin" =
    let
      evaluated = t.darwinSystem on;
      inherit (evaluated.config.users) users;
      lines = linesOf evaluated;
      # The first line of a step of the set's, and of one as the user.
      firstStep = lib.findFirst (i: lib.hasInfix "-activate.sh " (builtins.elemAt lines i)) null (
        lib.range 0 (builtins.length lines - 1)
      );
    in
    noFailure "nix-darwin" "with the setting on" evaluated
    ++ lib.concatMap (
      name:
      let
        home = "/Users/${name}";
        mode = firstOf lines "/bin/chmod 0700 ${home} || true";
        asUser = firstOf lines "sudo --user=${name} ";
      in
      t.expect (
        users.${name}.home == home
      ) "${name}'s home on nix-darwin is ${toString users.${name}.home}, not ${home}"
      ++ t.expect users.${name}.createHome "${name}'s home on nix-darwin is not made"
      ++ t.expect (
        users.${name}.shell == "/bin/zsh"
      ) "${name}'s shell on nix-darwin is ${toString users.${name}.shell}, not /bin/zsh"
      ++ t.expect (mode != null) "nix-darwin's post-activation does not set ${home}'s mode to 0700"
      ++ t.expect (
        mode != null && (firstStep == null || mode < firstStep) && (asUser == null || mode < asUser)
      ) "nix-darwin's post-activation sets ${home}'s mode after a step of the set's"
    ) names;

  "The homes on NixOS" =
    let
      evaluated = t.nixosSystem on;
      inherit (evaluated.config.users) users defaultUserShell;
    in
    noFailure "NixOS" "with the setting on" evaluated
    ++ lib.concatMap (
      name:
      let
        home = "/var/lib/${name}";
      in
      t.expect (
        users.${name}.home == home
      ) "${name}'s home on NixOS is ${users.${name}.home}, not ${home}"
      ++ t.expect users.${name}.createHome "${name}'s home on NixOS is not made"
      ++ t.expect (
        users.${name}.homeMode == "700"
      ) "${name}'s home on NixOS has the mode ${users.${name}.homeMode}, not 700"
      ++ t.expect (
        users.${name}.shell == defaultUserShell
      ) "${name}'s shell on NixOS is not users.defaultUserShell"
    ) names;

  "The default ids" =
    let
      evaluated = t.darwinSystem on;
      inherit (evaluated.config) users;
      ids = {
        boomdrive-operation = 470;
        boomdrive-construction = 471;
      };
    in
    noFailure "nix-darwin" "with the setting on" evaluated
    ++ lib.concatLists (
      lib.mapAttrsToList (
        name: id:
        t.expect (users.users.${name}.uid == id)
          "${name}'s uid is ${toString users.users.${name}.uid}, not ${toString id}"
        ++
          t.expect (users.groups.${name}.gid == id)
            "${name}'s group's gid is ${toString users.groups.${name}.gid}, not ${toString id}"
      ) ids
    )
    ++ t.expect (lib.all (
      name: builtins.elem name users.knownUsers
    ) names) "users.knownUsers is ${toString users.knownUsers}, holding not both agent users"
    ++ t.expect (lib.all (
      name: builtins.elem name users.knownGroups
    ) names) "users.knownGroups is ${toString users.knownGroups}, holding not both agent users' groups";

  "An id of the host's own" =
    let
      evaluated = t.darwinSystem {
        imports = [ on ];
        services.boomdrive.agentUsers.operation.uid = 480;
      };
      inherit (evaluated.config) users;
    in
    noFailure "nix-darwin" "with an id of its own" evaluated
    ++
      t.expect (users.users.boomdrive-operation.uid == 480 && users.groups.boomdrive-operation.gid == 480)
        "boomdrive-operation and its group take ${toString users.users.boomdrive-operation.uid} and ${toString users.groups.boomdrive-operation.gid}, not 480"
    ++
      t.expect
        (users.users.boomdrive-construction.uid == 471 && users.groups.boomdrive-construction.gid == 471)
        "boomdrive-construction and its group take ${toString users.users.boomdrive-construction.uid} and ${toString users.groups.boomdrive-construction.gid}, not 471";
}
