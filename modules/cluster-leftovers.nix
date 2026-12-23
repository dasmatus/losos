# What the local k3s of older builds left on a box.
#
# Boxes ran a k3s of their own once, and a Helm chart installed as `shared`
# ran in it until this build. The whole cluster is deleted at the next boot,
# its database with the charts' settings and passwords included. The apps'
# own files are in the data domains, which this leaves alone. A chart run as
# `notshared` ran on Podman, and stopped when the apps moved to Docker.
{ pkgs, ... }:
{
  # `!` keeps it to boot, when nothing is mounted in those folders.
  systemd.tmpfiles.rules = map (dir: "R! ${dir}") [
    "/var/lib/rancher/k3s"
    "/var/lib/containerd"
    "/var/lib/losos/k3s-static-pods"
    "/persist/etc/rancher"
  ];

  systemd.services.losos-cluster-leftovers = {
    description = "Mark the apps that came from a chart as stopped";
    wantedBy = [ "multi-user.target" ];
    path = [ pkgs.jq ];
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      UMask = "0077";
    };
    script = ''
      for record in /var/lib/losos/apps/*/app.json; do
        [[ -e "$record" ]] || continue
        jq -e '.phase == "running" and (.kind // "chart") == "chart"' "$record" > /dev/null || continue
        jq '.phase = "failed"
          | .message = "This app came from a chart, which this box no longer runs. Its files are kept. Remove it and install it from the store."
          | .updatedAt = (now | floor)' "$record" > "$record.tmp"
        mv "$record.tmp" "$record"
      done
    '';
  };
}
