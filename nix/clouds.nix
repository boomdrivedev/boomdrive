# Each cloud the set's hosts sync with, by the origin a host's host.toml
# gives it: `commit`, the full id of the commit of boomdrive-cloud's main
# it runs, and `stores`, each store's versions that commit's pin marks
# spoken, each with its git tree
# (a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
# The set holds each tool to every cloud named here
# (the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with),
# read from this record alone, since the gate reaches no network and
# boomdrive-cloud's repository is private.
#
# A change that deploys a cloud at another commit sets its `commit` and its
# `stores` here in the same change, and drops each hold of
# nix/stores.nix that the new commit releases.
{
  "https://app.boomdrive.dev" = {
    commit = "8454a0b7bc765995a1e5ed706574d72dc3595869";
    stores = {
      boom."1" = "831bc9d9bcfa79875ceae8fb4e14e613546ab36b";
      flume = {
        "1" = "96fc5bc5be93422ae8f2e073bd73d2b67c19ab62";
        "2" = "b4b4320f71bb3aefa167e7845140797895eada99";
        "4" = "27c82ff6182d1ac04bd0a733b28ac47445dda0f0";
      };
      millpond = {
        "1" = "4a42ca356a120eff4231904ad36b316a3984f0ea";
        "2" = "0a4304b163ac598ba870cb1d3b15744ab94b6874";
      };
      sluice = {
        "1" = "a41c36e56c7c77ff825f05f3a446021bfeb03a55";
        "2" = "6d96207218648150851c435bf378968d3e4cec80";
        "3" = "d3260297420e067dabb2766cb4f3ac212ffe85e9";
        "4" = "25c1e3cb5f788211a8fb0923e3a9e8322d017e6d";
        "5" = "aa775a8fb67ee649e83adba3e8206407c1c88ccf";
      };
      timber."1" = "5404bf68ca96a6cddfcebe9132c03ef04f38e89b";
    };
  };
}
