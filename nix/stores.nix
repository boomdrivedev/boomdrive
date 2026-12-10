# Each tool of the set that keeps a store, and what the set's release of it
# offers: `schema`, the store's folder in the tool's tree; `version`, the
# set's release of the tool; and `offers`, each store version that release
# writes, with its git tree. The versions are the tool's own list of those
# it writes, which can be fewer than the folders its schema holds
# (each-tool-offers-only-schema-versions-the-cloud-speaks). The set holds
# each tool to every cloud of nix/clouds.nix
# (the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with).
#
# A change that moves a tool's tag restates its record here in the same
# change. A tool whose newer release a cloud cannot take yet keeps its tag,
# and names that release under `held`: its `version` and its `offers`, each
# with its tree. The set's lib.versions and each release's notes name it,
# and why. nix:typecheck holds this record to the set's versions, to each
# cloud, and each tree to the tool's own folder at its tag.
{
  boom = {
    schema = "schema";
    version = "0.39.0";
    offers."1" = "831bc9d9bcfa79875ceae8fb4e14e613546ab36b";
  };
  flume = {
    schema = "crates/flume-events/schema";
    version = "0.51.0";
    offers = {
      "1" = "96fc5bc5be93422ae8f2e073bd73d2b67c19ab62";
      "2" = "b4b4320f71bb3aefa167e7845140797895eada99";
      "4" = "27c82ff6182d1ac04bd0a733b28ac47445dda0f0";
    };
  };
  millpond = {
    schema = "schema";
    version = "0.2.0";
    offers."1" = "4a42ca356a120eff4231904ad36b316a3984f0ea";
  };
  sluice = {
    schema = "schema";
    version = "0.122.0";
    offers = {
      "1" = "a41c36e56c7c77ff825f05f3a446021bfeb03a55";
      "2" = "6d96207218648150851c435bf378968d3e4cec80";
      "3" = "d3260297420e067dabb2766cb4f3ac212ffe85e9";
      "4" = "25c1e3cb5f788211a8fb0923e3a9e8322d017e6d";
      "5" = "aa775a8fb67ee649e83adba3e8206407c1c88ccf";
    };
  };
  timber = {
    schema = "schema";
    version = "0.12.0";
    offers."1" = "5404bf68ca96a6cddfcebe9132c03ef04f38e89b";
  };
}
