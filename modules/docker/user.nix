# The system user a per-account Docker daemon runs as (modules/docker.nix):
# no home, no login, a sub-id range of its own for the containers' users, and
# a user manager from boot (linger), which holds the containers' limits.
account: a:
{
  name = "docker-${account}";
  value = {
    isSystemUser = true;
    group = "docker-${account}";
    home = "/var/empty";
    createHome = false;
    linger = true;
    description = "Rootless Docker for ${account}";
    subUidRanges = [
      {
        startUid = a.subIds;
        count = 65536;
      }
    ];
    subGidRanges = [
      {
        startGid = a.subIds;
        count = 65536;
      }
    ];
  };
}
