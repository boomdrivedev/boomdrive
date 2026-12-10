# The cases of the set's hold of each tool to the clouds its hosts sync
# with (a-host-takes-a-release-only-once-its-cloud-speaks-its-versions;
# the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with):
# nix/store-versions.nix's checks and holds on made-up records. The tree's
# own records are nix/tests/typecheck.nix's, and the trees of the tools'
# folders nix/tests/store-trees.sh's.
t:
let
  inherit (t) lib;
  versions = import ../store-versions.nix { inherit lib; };

  production = "https://app.boomdrive.dev";
  staging = "https://staging.boomdrive.dev";
  commit = "8454a0b7bc765995a1e5ed706574d72dc3595869";

  # The trees boomdrive-cloud's main at `commit` speaks.
  trees = {
    boom."1" = "831bc9d9bcfa79875ceae8fb4e14e613546ab36b";
    flume = {
      "1" = "96fc5bc5be93422ae8f2e073bd73d2b67c19ab62";
      "2" = "b4b4320f71bb3aefa167e7845140797895eada99";
      "4" = "27c82ff6182d1ac04bd0a733b28ac47445dda0f0";
    };
    sluice = {
      "1" = "a41c36e56c7c77ff825f05f3a446021bfeb03a55";
      "2" = "6d96207218648150851c435bf378968d3e4cec80";
      "3" = "d3260297420e067dabb2766cb4f3ac212ffe85e9";
      "4" = "25c1e3cb5f788211a8fb0923e3a9e8322d017e6d";
      "5" = "aa775a8fb67ee649e83adba3e8206407c1c88ccf";
    };
  };
  other = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
  recordOf = version: offers: {
    schema = "schema";
    inherit version offers;
  };

  # Every check on records, with no cloud, record, tool or source but the
  # case's.
  checked =
    given:
    versions.check (
      {
        clouds = { };
        stores = { };
        versions = { };
        sources = { };
      }
      // given
    );

  # A case: one failure, naming each of `words` and none of `others`.
  one =
    found: words: others: what:
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) words
      && !(builtins.any (word: lib.hasInfix word (builtins.head found)) others)
    ) "${what} gives ${builtins.toJSON found}";

  # A case: no failure.
  none = found: what: t.expect (found == [ ]) "${what} gives ${builtins.toJSON found}";

  # A case: `found` is `expected`.
  gives =
    found: expected: what:
    t.expect (
      found == expected
    ) "${what} gives ${builtins.toJSON found}, not ${builtins.toJSON expected}";
in
{
  "A short commit" =
    one
      (checked {
        clouds.${production} = {
          commit = "8454a0b7";
          stores = { };
        };
      })
      [
        production
        "8454a0b7"
      ]
      [ ]
      "a cloud at the commit 8454a0b7";

  "An origin with a path" = one (checked {
    clouds."${production}/host" = {
      inherit commit;
      stores = { };
    };
  }) [ "${production}/host" ] [ ] "a cloud named ${production}/host";

  "A move that does not restate the record" =
    one
      (checked {
        stores.flume = {
          schema = "crates/flume-events/schema";
          version = "0.51.0";
          offers = trees.flume;
        };
        versions.flume = "0.52.0";
      })
      [
        "flume"
        "0.51.0"
        "0.52.0"
      ]
      [ ]
      "flume at 0.52.0 in the set and 0.51.0 in its record";

  "A tool with a store and no record" = one (checked {
    versions.timber = "0.12.0";
    sources.timber = t.inputs.timber;
  }) [ "timber" ] [ ] "records that name no timber";

  "A record of a tool the set does not hold" = one (checked {
    stores.crew = recordOf "0.68.1" { };
  }) [ "crew" ] [ ] "records that name crew";

  "A version the cloud does not speak" =
    one
      (checked {
        clouds.${production} = {
          commit = "1111111111111111111111111111111111111111";
          stores.sluice = removeAttrs trees.sluice [ "5" ];
        };
        stores.sluice = {
          schema = "schema";
          version = "0.122.0";
          offers = trees.sluice;
        };
        versions.sluice = "0.122.0";
      })
      [
        "sluice"
        "0.122.0"
        "version 5"
        production
        "1111111,"
        "holds sluice back"
      ]
      [ ]
      "sluice at 0.122.0 offering version 5, and a cloud that speaks its versions 1 to 4";

  "A version the cloud speaks at another tree" =
    one
      (checked {
        clouds.${production} = {
          inherit commit;
          stores.boom = trees.boom;
        };
        stores.boom = recordOf "0.40.0" { "1" = other; };
        versions.boom = "0.40.0";
      })
      [
        "boom"
        "0.40.0"
        "version 1"
        production
        "aaaaaaa"
        "831bc9d"
        "holds boom back"
      ]
      [ ]
      "boom at 0.40.0 offering version 1 at another tree than the cloud's";

  "Two clouds" =
    one
      (checked {
        clouds = {
          ${production} = {
            inherit commit;
            stores.flume = trees.flume;
          };
          ${staging} = {
            commit = "2222222222222222222222222222222222222222";
            stores.flume = removeAttrs trees.flume [ "4" ];
          };
        };
        stores.flume = {
          schema = "crates/flume-events/schema";
          version = "0.51.0";
          offers."4" = trees.flume."4";
        };
        versions.flume = "0.51.0";
      })
      [
        "flume"
        "version 4"
        staging
      ]
      [ production ]
      "flume offering version 4, which one of two clouds does not speak";

  "A host that syncs with no cloud" = none (checked {
    stores.sluice = {
      schema = "schema";
      version = "0.122.0";
      offers = trees.sluice;
    };
    versions.sluice = "0.122.0";
  }) "records that name no cloud";

  "A hold that a cloud cannot take" = none (checked {
    clouds.${production} = {
      inherit commit;
      stores.boom = trees.boom;
    };
    stores.boom = recordOf "0.39.0" trees.boom // {
      held = {
        version = "0.42.0";
        offers."2" = other;
      };
    };
    versions.boom = "0.39.0";
  }) "boom at 0.39.0, held at 0.42.0 offering version 2, which the cloud does not speak";

  "A hold that every cloud now speaks" =
    one
      (checked {
        clouds.${production} = {
          inherit commit;
          stores.boom = trees.boom;
        };
        stores.boom = recordOf "0.39.0" trees.boom // {
          held = {
            version = "0.42.0";
            offers = trees.boom;
          };
        };
        versions.boom = "0.39.0";
      })
      [
        "boom"
        "0.42.0"
      ]
      [ ]
      "boom held at 0.42.0 offering version 1 at the tree every cloud speaks";

  "A hold no newer than the set's" =
    one
      (checked {
        stores.boom = recordOf "0.39.0" trees.boom // {
          held = {
            version = "0.39.0";
            offers."2" = other;
          };
        };
        versions.boom = "0.39.0";
      })
      [
        "boom"
        "0.39.0"
      ]
      [ ]
      "boom at 0.39.0, held at 0.39.0";

  "A version that no cloud speaks" =
    gives
      (versions.heldOf {
        clouds.${production} = {
          inherit commit;
          stores.boom = trees.boom;
        };
        stores.boom = recordOf "0.39.0" trees.boom // {
          held = {
            version = "0.42.0";
            offers."2" = other;
          };
        };
      }).boom
      {
        version = "0.42.0";
        why = "https://app.boomdrive.dev, at boomdrive-cloud 8454a0b, does not speak version 2 of boom's store";
      }
      "boom held at 0.42.0 offering version 2";

  "A version at another tree" =
    gives
      (versions.heldOf {
        clouds.${production} = {
          inherit commit;
          stores.boom = trees.boom;
        };
        stores.boom = recordOf "0.39.0" trees.boom // {
          held = {
            version = "0.40.0";
            offers."1" = other;
          };
        };
      }).boom.why
      "https://app.boomdrive.dev, at boomdrive-cloud 8454a0b, speaks version 1 of boom's store at tree 831bc9d, not aaaaaaa"
      "boom held at 0.40.0 offering version 1 at another tree";
}
