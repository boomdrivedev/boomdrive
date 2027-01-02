# The cases on the version that the set names of a tool whose input may
# hold another file than the set's lock names (nix/tool-version.nix;
# a-figure-a-tool-cannot-measure-is-absent-with-its-reason): first the
# rule over a made-up lock, then the flake called with an input that a flake
# pinning the set pointed elsewhere. Each case evaluates, and builds nothing.
t:
let
  inherit (t) inputs lib outputs;
  lock = ./files/tool-version/made-up.lock;

  # The inputs that the made-up lock names, each with the lock's own hash.
  lockedInputs = lib.mapAttrs (_: node: { inherit (node.locked) narHash; }) (
    removeAttrs (lib.importJSON lock).nodes [ "root" ]
  );
  another = {
    narHash = "sha256-another";
  };

  # What the set knows of `tool` on aarch64-darwin, where the inputs
  # `given` stand in place of the lock's.
  known =
    given: tool:
    import ../tool-version.nix {
      inherit lib lock;
      inputs = lockedInputs // given;
    } "aarch64-darwin" tool;

  # `tool` has no version on aarch64-darwin with the inputs `given`, and the
  # warning names the tool and each input of `named`.
  unnamed =
    given: tool: named:
    let
      found = known given tool;
      what = "${tool} with other files of ${toString named}";
    in
    t.expect (found.version == null) "${what} has the version ${toString found.version}"
    ++ t.expect (found.moved == named) "${what} names the moved inputs ${toString found.moved}"
    ++ t.expect (
      found.says != null && builtins.all (word: lib.hasInfix word found.says) (named ++ [ tool ])
    ) "${what} says ${builtins.toJSON found.says}";

  # The flake's outputs where the input `name` holds another file.
  movedOf =
    name:
    let
      called = t.flake.outputs (
        inputs
        // {
          ${name} = inputs.${name} // another;
          self = t.self // called;
        }
      );
    in
    called;

  system = "aarch64-darwin";
  versionsOf = given: lib.mapAttrs (_: tool: tool.version) given.lib.versions.${system};

  # Of `given`, `tool` alone has no version on aarch64-darwin, and each
  # other tool keeps the tree's.
  aloneUnnamed =
    given: tool:
    let
      found = versionsOf given;
      wanted = versionsOf outputs // {
        ${tool} = null;
      };
    in
    t.expect (found == wanted)
      "with ${tool} moved, lib.versions.${system} is ${builtins.toJSON found}, not ${builtins.toJSON wanted}";

  # `package` names no version, in its name or as an attribute.
  namesNone =
    name: package:
    t.expect ((package.version or null) == null && builtins.match ".*-[0-9].*" package.name == null)
      "${name}, of a moved input, is named ${package.name}, at the version ${
        toString (package.version or null)
      }";
in
{
  "Inputs of the lock's own files give the lock's versions" =
    let
      found = lib.genAttrs [ "flume" "sluice" "timber" ] (tool: (known { } tool).version);
      wanted = {
        flume = "0.9.1";
        sluice = "0.9.2";
        timber = "0.9.3-bolt.a-bolt.2";
      };
    in
    t.expect (found == wanted) "the made-up set names ${builtins.toJSON found}";

  # Rex's input is pinned at no tag, and Ghostty is no input: neither has a
  # version here, and neither has moved, so the set takes the package's.
  "A tool that the lock pins at no tag is no moved one" =
    lib.concatMap
      (
        tool:
        let
          found = known { } tool;
        in
        t.expect (
          found.version == null && found.moved == [ ] && found.says == null
        ) "${tool} gives ${builtins.toJSON found}"
      )
      [
        "rex"
        "ghostty"
      ];

  "A tool's input at another file names no version" =
    unnamed { flume = another; } "flume" [ "flume" ] ++ unnamed { rex = another; } "rex" [ "rex" ];

  # Each of the two inputs of sluice and of timber, alone and together.
  "Either input of sluice or timber at another file names no version" =
    lib.concatMap
      (
        tool:
        let
          file = "${tool}-aarch64-darwin";
        in
        unnamed { ${tool} = another; } tool [ tool ]
        ++ unnamed { ${file} = another; } tool [ file ]
        ++
          unnamed
            {
              ${tool} = another;
              ${file} = another;
            }
            tool
            [
              tool
              file
            ]
      )
      [
        "sluice"
        "timber"
      ];

  "Another system's file at another tag leaves this system's version" =
    let
      found = known { sluice-x86_64-linux = another; } "sluice";
    in
    t.expect (found.version == "0.9.2" && found.says == null) "sluice gives ${builtins.toJSON found}";

  "An input that gives no hash names no version" = unnamed { flume = { }; } "flume" [ "flume" ];

  "The set with sluice's file moved names no version of sluice" =
    let
      moved = movedOf "sluice-${system}";
      packages = moved.packages.${system};
      market = packages.boomdrive-claude-plugins;
      listed = lib.filter (plugin: plugin ? version) market.plugins;
      tried = builtins.tryEval moved.lib.versionsJson;
    in
    aloneUnnamed moved "sluice"
    ++ namesNone "sluice" packages.sluice
    ++ namesNone "sluice-herdr-plugin" packages.sluice-herdr-plugin
    ++ t.expect (
      !(lib.hasInfix "sluice.version" packages.sluice.buildCommand)
    ) "sluice's build still writes a sluice.version"
    ++ t.expect (
      map (plugin: plugin.name) listed == [
        "timber"
        "flume"
        "worktrunk"
      ]
    ) "the marketplace gives a version to ${toString (map (plugin: plugin.name) listed)}"
    ++ t.expect (!tried.success) "lib.versionsJson gives a text with sluice at no version";

  # Flume's and boom's packages are then their own flakes', with no
  # <tool>.version beside the program.
  "The set with Flume or boom moved takes its package as it is" =
    lib.concatMap
      (
        tool:
        let
          moved = movedOf tool;
          package = moved.packages.${system}.${tool};
          own = inputs.${tool}.packages.${system}.${tool};
        in
        aloneUnnamed moved tool
        ++ namesNone tool package
        ++ t.expect (package.drvPath == own.drvPath) "${tool}, moved, is not its flake's own package"
      )
      [
        "flume"
        "boom"
      ];

  "The set with headwater or Rollway moved names no version of its plugin" =
    lib.concatMap
      (
        tool:
        let
          moved = movedOf tool;
        in
        aloneUnnamed moved tool
        ++ namesNone "${tool}-boomdrive-plugin" moved.packages.${system}."${tool}-boomdrive-plugin"
      )
      [
        "headwater"
        "rollway"
      ];

  "The set with worktrunk moved gives its build no tag" =
    let
      moved = movedOf "worktrunk";
      own = inputs.worktrunk.packages.${system}.worktrunk;
    in
    aloneUnnamed moved "worktrunk"
    ++ t.expect (
      moved.packages.${system}.worktrunk.drvPath == own.drvPath
    ) "worktrunk, moved, is not its flake's own package";

  "Flume's configuration leaves out a moved tool" =
    let
      evaluated = t.darwinOf [
        (movedOf "timber").darwinModules.default
        {
          services.boomdrive = {
            enable = true;
            version = t.setsTag;
          };
        }
      ];
      found = evaluated.config.services.flume.settings.set.tools;
      wanted = removeAttrs (t.setVersionsOf system).tools [ "timber" ];
    in
    t.expect (found == wanted)
      "with timber moved, Flume's settings.set.tools is ${builtins.toJSON found}, not ${builtins.toJSON wanted}";
}
