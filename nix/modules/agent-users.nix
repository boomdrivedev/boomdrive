# The agents' two users, by a setting of their own,
# `services.boomdrive.agentUsers.enable`, off by default with the set's
# switch or without, a host's own value winning: on a person's own
# computer with no cloud, agents run as the person, and the cloud's setup
# turns the setting on for a host that nobody sits at
# (a-persons-own-mac-with-no-cloud-runs-agents-as-the-person; design
# Decision 2 of the change a-host-the-cloud-serves-runs-agents-as-two-users).
# With it on, the module declares two system users apart from the
# person's, `operation.name`, the operation phase's, and
# `construction.name`, the inception and construction phases'
# (agents-run-as-two-users-of-their-own), each with a group of its own by
# its name and no other, so neither is an administrator nor reads a file
# of the set's user's groups, and a login shell, since Flume runs an agent
# in its user's login environment. On nix-darwin (`platform` "darwin")
# each is hidden, at `/Users/<name>`, its shell `/bin/zsh`, of the fixed id
# `uid` that its group takes as its `gid`, and a known user and group, so
# nix-darwin makes them; the post-activation sets each home's mode to
# 0700, as root, before any step of the set's, since nix-darwin's
# `createHome` gives none. On NixOS (`platform` "nixos") each is at
# `/var/lib/<name>`, made by the system with mode 0700, its shell
# `users.defaultUserShell`, its ids the system's (design Decision 3). Two
# names that are one, or an agent user named as the set's user, fail
# evaluation, naming the options that give them. One sudo rule lets the
# set's user alone run any program as either agent user, with no
# password, so the person's services start the agents and an agent gets
# nothing of the person's; no rule of the set's lets an agent user run a
# program as another user (design Decision 4;
# the-set-makes-the-agents-two-users-and-lets-only-the-sets-user-run-as-them):
# two entries of `security.sudo.extraRules` on NixOS, where the setting
# needs `security.sudo.enable`, and one line of
# `security.sudo.extraConfig` on nix-darwin, which merges with a host's
# own lines. The setting needs the set's user: on nix-darwin
# `system.requiresPrimaryUser` names it, and on NixOS nixos.nix's
# assertion of `services.boomdrive.user` does. Where SecretSpec's file is
# written (secretspec.nix), the activation writes it for each agent user
# too, under its own home, by activate.sh's `secretspec`, only where that
# user has none
# (the-set-writes-secretspecs-provider-only-where-a-user-has-none): on
# nix-darwin in the post-activation, after the home's mode is set, and on
# NixOS in the system activation script `boomdrive-agent-users`, after the
# users are made, since a system user has no user manager to run a user
# activation script (design Decision 6). The setting gives Flume, sluice
# and timber nothing: starting an agent as its phase's user is Flume's
# part (design Decision 1).
{ platform }:
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.services.boomdrive.agentUsers;
  darwin = platform == "darwin";

  # The two agent users, the operation phase's first, each by its key, its
  # name and the option that names it.
  agents =
    map
      (key: {
        inherit key;
        inherit (cfg.${key}) name;
        option = "services.boomdrive.agentUsers.${key}.name";
        description = descriptions.${key};
        uid = cfg.${key}.uid or null;
      })
      [
        "operation"
        "construction"
      ];
  descriptions = {
    construction = "Boomdrive's agents of the inception and construction phases";
    operation = "Boomdrive's agents of the operation phase";
  };
  homeOf = name: if darwin then "/Users/${name}" else "/var/lib/${name}";

  # SecretSpec's file, where it is written (secretspec.nix), and the step
  # that writes it as an agent user.
  inherit (config.services.boomdrive.secretspec) file;
  step = "${./activate.sh} secretspec ${file} || true";

  # The set's user, by the option that names them: nix-darwin's primary
  # user, or `services.boomdrive.user` on NixOS, null where none is named.
  setsUser =
    if darwin then
      config.system.primaryUser
    else if options.services.boomdrive.user.isDefined then
      config.services.boomdrive.user
    else
      null;
  setsUserOption = if darwin then "system.primaryUser" else "services.boomdrive.user";

  # A user's options, its name and, on nix-darwin, its id.
  userOptions =
    key: name: uid:
    {
      name = mkOption {
        type = types.passwdEntry types.str;
        default = name;
        description = "The name of the agents' user of ${descriptions.${key}}, a system user that `services.boomdrive.agentUsers.enable` makes.";
      };
    }
    // lib.optionalAttrs darwin {
      uid = mkOption {
        type = types.int;
        default = uid;
        description = "The id of the agents' user of ${descriptions.${key}} and of its group, which nix-darwin makes it with: under 500, so macOS keeps it off its login window, and above the ids of macOS's own system users and of Nix's build users. A host whose ids collide sets its own.";
      };
    };
in
{
  options.services.boomdrive.agentUsers = {
    enable = mkOption {
      type = types.bool;
      default = false;
      description = "Whether to make the agents' two system users, `operation.name` and `construction.name`, each in its own group alone with a home that only it reads, with the set's switch or without. Off by default, so a person's own computer with no cloud runs its agents as the person; the cloud's setup turns it on for a host that nobody sits at. It gives Flume, sluice and timber no setting: which user an agent runs as is Flume's. A host that turns it off removes the users with the system's own commands.";
    };
    operation = userOptions "operation" "boomdrive-operation" 470;
    construction = userOptions "construction" "boomdrive-construction" 471;
  };

  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      {
        assertions = [
          {
            assertion = cfg.operation.name != cfg.construction.name;
            message = "services.boomdrive.agentUsers.operation.name and services.boomdrive.agentUsers.construction.name are both ${cfg.operation.name}: give the agents' two users two names.";
          }
        ]
        ++ map (agent: {
          assertion = setsUser == null || agent.name != setsUser;
          message = "${agent.option} is ${agent.name}, the set's user, whom ${setsUserOption} names: give the agents' user a name of its own.";
        }) agents;
      }

      # The set's user alone runs any program as either agent user, with no
      # password, once the set's user is named.
      (
        if darwin then
          {
            system.requiresPrimaryUser = [ "services.boomdrive.agentUsers.enable" ];
            security.sudo.extraConfig = lib.mkIf (setsUser != null) ''
              ${setsUser} ALL=(${lib.concatMapStringsSep "," (agent: agent.name) agents}) NOPASSWD: ALL
            '';
          }
        else
          {
            assertions = [
              {
                assertion = config.security.sudo.enable;
                message = "services.boomdrive.agentUsers.enable gives the set's user a sudo rule to run a program as each agent user, and security.sudo.enable is off: turn security.sudo.enable on, or turn services.boomdrive.agentUsers.enable off.";
              }
            ];
            security.sudo.extraRules = lib.mkIf (setsUser != null) (
              map (agent: {
                users = [ setsUser ];
                runAs = agent.name;
                commands = [
                  {
                    command = "ALL";
                    options = [ "NOPASSWD" ];
                  }
                ];
              }) agents
            );
          }
      )

      (
        if darwin then
          {
            users = {
              knownUsers = map (agent: agent.name) agents;
              knownGroups = map (agent: agent.name) agents;
              users = lib.listToAttrs (
                map (agent: {
                  inherit (agent) name;
                  value = {
                    inherit (agent) uid description;
                    gid = agent.uid;
                    home = homeOf agent.name;
                    createHome = true;
                    shell = "/bin/zsh";
                    isHidden = true;
                  };
                }) agents
              );
              groups = lib.listToAttrs (
                map (agent: {
                  inherit (agent) name;
                  value = {
                    gid = agent.uid;
                    inherit (agent) description;
                  };
                }) agents
              );
            };

            # Each home's mode, as root, before any step of the set's, so no
            # step runs as an agent user in a home another user reads. A mode
            # that cannot be set says why and stops nothing. Then, where
            # SecretSpec's file is written, each agent user's step, after the
            # set's user's and before the install into Claude Code's homes.
            system.activationScripts.postActivation.text = lib.mkMerge [
              (lib.mkOrder 400 (
                lib.concatMapStrings (
                  agent: "/bin/chmod 0700 ${lib.escapeShellArg (homeOf agent.name)} || true\n"
                ) agents
              ))
              (lib.mkIf (file != null) (
                lib.mkOrder 1200 (
                  lib.concatMapStrings (
                    agent:
                    "sudo --user=${lib.escapeShellArg agent.name} -- /usr/bin/env HOME=${lib.escapeShellArg (homeOf agent.name)} /bin/sh ${step}\n"
                  ) agents
                )
              ))
            ];
          }
        else
          {
            users = {
              users = lib.listToAttrs (
                map (agent: {
                  inherit (agent) name;
                  value = {
                    isSystemUser = true;
                    group = agent.name;
                    inherit (agent) description;
                    home = homeOf agent.name;
                    createHome = true;
                    homeMode = "700";
                    shell = config.users.defaultUserShell;
                  };
                }) agents
              );
              groups = lib.genAttrs (map (agent: agent.name) agents) (_: { });
            };

            # Each agent user's step, where SecretSpec's file is written, as
            # root once the system's users are made, by util-linux's runuser.
            system.activationScripts.boomdrive-agent-users = lib.mkIf (file != null) {
              deps = [ "users" ];
              text = lib.concatMapStrings (
                agent:
                "${lib.getExe' pkgs.util-linux "runuser"} -u ${lib.escapeShellArg agent.name} -- env HOME=${lib.escapeShellArg (homeOf agent.name)} ${pkgs.runtimeShell} ${step}\n"
              ) agents;
            };
          }
      )
    ]
  );
}
