# The set's hold of each tool to the clouds its hosts sync with
# (a-host-takes-a-release-only-once-its-cloud-speaks-its-versions;
# the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with).
# `clouds` is nix/clouds.nix's record of each cloud: the commit of
# boomdrive-cloud's main it runs, and each store version that commit
# speaks, with its git tree. `stores` is nix/stores.nix's record of each
# tool with a store: its schema folder, the set's release of it, each
# store version that release offers, with its tree, and the release the
# set holds back, if any. A tool's store is named as the tool is.
#
# A store version is the same version only at the same tree, since a
# version that only beta releases carry can change under its number
# (a-released-schema-version-never-changes). Each check is a list of what
# fails, one line for each failure, empty where it holds. The trees of the
# tools' own folders are nix/store-trees.sh's to compute: nix cannot.
{ lib }:
let
  inherit (builtins)
    attrNames
    compareVersions
    isAttrs
    isString
    match
    toJSON
    ;
  inherit (lib)
    concatMap
    concatStringsSep
    filter
    optional
    sort
    ;

  short = given: builtins.substring 0 7 (toString given);
  isId = given: isString given && match "[0-9a-f]{40}" given != null;
  isOrigin = given: match "https://[a-z0-9]([a-z0-9.-]*[a-z0-9])?(:[0-9]+)?" given != null;

  # Store versions in their numbers' order.
  byNumber = sort (a: b: compareVersions a b < 0);

  # What the clouds do not speak of what a release of `tool` offers: one
  # gap for each cloud, in its origin's order, and each offered version,
  # in its number's order, that the cloud does not speak or speaks at
  # another tree.
  gapsOf =
    clouds: tool: offers:
    concatMap (
      origin:
      let
        cloud = clouds.${origin};
        spoken = cloud.stores.${tool} or { };
      in
      concatMap (
        version:
        optional (spoken.${version} or null != offers.${version}) {
          inherit origin version;
          commit = short (cloud.commit or "");
          offered = offers.${version};
          spoken = spoken.${version} or null;
        }
      ) (byNumber (attrNames offers))
    ) (attrNames clouds);

  # A gap in words: the cloud, its commit's first seven characters, the
  # version and, for another tree, both trees.
  clauseOf =
    tool: gap:
    let
      at = "${gap.origin}, at boomdrive-cloud ${gap.commit},";
    in
    if gap.spoken == null then
      "${at} does not speak version ${gap.version} of ${tool}'s store"
    else
      "${at} speaks version ${gap.version} of ${tool}'s store at tree ${short gap.spoken}, not ${short gap.offered}";

  # Each cloud in its form: its origin `https://` and a host, its commit a
  # full id, each store version a whole number above 0 and each tree a
  # full id.
  cloudsHeld =
    clouds:
    concatMap (
      origin:
      let
        cloud = clouds.${origin};
        stores = cloud.stores or null;
        storeHeld =
          store:
          let
            versions = stores.${store};
          in
          if !isAttrs versions then
            [ "the cloud ${origin} gives ${store}'s store as ${toJSON versions}, not its versions" ]
          else
            concatMap (
              version:
              optional (match "[1-9][0-9]*" version == null)
                "the cloud ${origin} speaks version ${version} of ${store}'s store, which is not a whole number above 0"
              ++
                optional (!isId versions.${version})
                  "the cloud ${origin} speaks version ${version} of ${store}'s store at the tree ${toJSON versions.${version}}, which is not 40 lowercase hexadecimal characters"
            ) (attrNames versions);
      in
      optional (!isOrigin origin) "the cloud ${origin} is not named by https:// and a host alone"
      ++
        optional (!isId (cloud.commit or null))
          "the cloud ${origin} runs the commit ${toJSON (cloud.commit or null)}, which is not 40 lowercase hexadecimal characters"
      ++ (
        if isAttrs stores then
          concatMap storeHeld (attrNames stores)
        else
          [ "the cloud ${origin} gives its stores as ${toJSON stores}, not each store's versions" ]
      )
    ) (attrNames clouds);

  # Whether a tool's source holds a folder `schema` at its root.
  hasSchema =
    source: source != null && (builtins.readDir (toString source)).schema or null == "directory";

  # The records against the set: each record's tool one the set holds, at
  # the set's version, so a change that moves a tag restates its record;
  # and each tool of the set whose source holds `schema` at its root
  # recorded.
  recordsHeld =
    {
      stores,
      versions,
      sources,
    }:
    concatMap (
      tool:
      let
        recorded = stores.${tool}.version or null;
        given = versions.${tool} or null;
      in
      if given == null then
        [ "nix/stores.nix records ${tool}, which the set does not hold" ]
      else
        optional (recorded != given)
          "nix/stores.nix records ${tool} at ${
            if isString recorded then recorded else toJSON recorded
          }, and the set's ${tool} is ${given}: a change that moves ${tool}'s tag restates its record"
    ) (attrNames stores)
    ++ concatMap (
      tool:
      optional (!(stores ? ${tool}) && hasSchema (sources.${tool} or null))
        "the set's ${tool} holds a store, the folder schema at its root, and nix/stores.nix has no record of it"
    ) (attrNames versions);

  # Each tool's release against each cloud: one failure for each cloud and
  # each version it does not speak at the tree the release offers it.
  offersHeld =
    { clouds, stores }:
    concatMap (
      tool:
      let
        record = stores.${tool};
        version = toString (record.version or "");
      in
      map (
        gap:
        "${tool} ${version} offers what a cloud does not speak: ${clauseOf tool gap}, so the set holds ${tool} back: keep its tag at the release it had, and name ${version} under ${tool}'s held in nix/stores.nix"
      ) (gapsOf clouds tool (record.offers or { }))
    ) (attrNames stores);

  # Each hold: newer than the set's release, and one that a cloud still
  # does not speak, since the set can move to it once every cloud does.
  holdsHeld =
    { clouds, stores }:
    concatMap (
      tool:
      let
        record = stores.${tool};
        inherit (record) held;
        version = toString (record.version or "");
      in
      if !isString (held.version or null) then
        [ "nix/stores.nix holds ${tool} back at ${toJSON (held.version or null)}, which is not a version" ]
      else if compareVersions held.version version <= 0 then
        [
          "nix/stores.nix holds ${tool} back at ${held.version}, which is no newer than the set's ${tool} ${version}"
        ]
      else
        optional (gapsOf clouds tool (held.offers or { }) == [ ])
          "every cloud speaks each version that ${tool} ${held.version} offers, at its tree, so the set can move ${tool} to ${held.version}: move its tag, or drop its held from nix/stores.nix"
    ) (filter (tool: stores.${tool}.held or null != null) (attrNames stores));
in
{
  inherit
    cloudsHeld
    recordsHeld
    offersHeld
    holdsHeld
    ;

  # Every check of the records: `clouds` and `stores` the records,
  # `versions` each tool's version in the set, and `sources` each tool's
  # source, where the set has one. A cloud out of its form is checked no
  # further.
  check =
    {
      clouds,
      stores,
      versions,
      sources,
    }:
    let
      form = cloudsHeld clouds;
    in
    form
    ++ recordsHeld { inherit stores versions sources; }
    ++ lib.optionals (form == [ ]) (
      offersHeld { inherit clouds stores; } ++ holdsHeld { inherit clouds stores; }
    );

  # Each recorded tool's hold: null, or `version`, the release the set
  # holds back, and `why`, one clause for each cloud and each version that
  # the cloud does not speak at the held release's tree, joined by `; `.
  heldOf =
    { clouds, stores }:
    builtins.mapAttrs (
      tool: record:
      if record.held or null == null then
        null
      else
        {
          inherit (record.held) version;
          why = concatStringsSep "; " (map (clauseOf tool) (gapsOf clouds tool (record.held.offers or { })));
        }
    ) stores;
}
