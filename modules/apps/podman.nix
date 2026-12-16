# Rootless Podman for the three accounts apps run as, and the units that
# start the installed apps. Each account has its own range of sub-ids
# (never overlapping another's), its own store under /var and a user
# manager from boot: rootless Podman wants /run/user/<uid>, a user bus
# and systemd scopes, and lingering gives them without a login.
{
  pkgs,
  lib,
  config,
  ...
}:

let
  common = import ./common.nix { inherit pkgs lib config; };
  inherit (common)
    appUsers
    heldDir
    podmanOn
    podmanRoot
    quadletDir
    stateDir
    subIdBase
    ;
  quadletText = import ./quadlet-text.nix { inherit pkgs; };
  units = import ./quadlet-units.nix {
    inherit
      pkgs
      lib
      common
      quadletText
      ;
  };
  userManagers = map (u: "user@${common.appUserUid u}.service") appUsers;
in
{
  config = lib.mkIf podmanOn {
    virtualisation.podman.enable = true;

    users.users = lib.listToAttrs (
      map (
        u:
        lib.nameValuePair u {
          # modules/configuration.nix defines these accounts on a real box;
          # here they only gain sub-ids and linger. The low priority lets
          # an existing definition win, and still makes a valid user in a
          # test VM that declares none.
          isNormalUser = lib.mkOverride 500 true;
          group = lib.mkOverride 500 u;
          linger = true;
          subUidRanges = [
            {
              startUid = subIdBase.${u};
              count = 65536;
            }
          ];
          subGidRanges = [
            {
              startGid = subIdBase.${u};
              count = 65536;
            }
          ];
        }
      ) appUsers
    );
    users.groups = lib.listToAttrs (map (u: lib.nameValuePair u (lib.mkDefault { })) appUsers);

    systemd.tmpfiles.rules = [
      "d ${podmanRoot} 0755 root root -"
      "d ${heldDir} 0700 root root -"
      "d ${quadletDir} 0755 root root -"
    ]
    ++ lib.concatMap (u: [
      "d ${podmanRoot}/${u} 0700 ${u} ${u} -"
      "d ${podmanRoot}/${u}/storage 0700 ${u} ${u} -"
      "d ${podmanRoot}/${u}/projects 0700 ${u} ${u} -"
      "d ${podmanRoot}/${u}/loaded 0700 ${u} ${u} -"
    ]) appUsers;

    # One per installed app, started by the install job and at boot: it
    # makes the app's .container files from its held Compose project and
    # starts one unit per service. Post, not ExecStop, for the stop: it
    # runs after a failed start too, which can leave half a project.
    systemd.services."losos-podman-app@" = {
      description = "LosOS app %i";
      wants = [ "network-online.target" ] ++ userManagers;
      after = [ "network-online.target" ] ++ userManagers;
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = "${lib.getExe units.up} %i";
        ExecStopPost = "${lib.getExe units.down} %i";
        # The first start pulls the images.
        TimeoutStartSec = "30min";
        TimeoutStopSec = "5min";
      };
    };

    # Every installed app that was running, again after a boot.
    systemd.services.losos-podman-apps = {
      description = "Start the installed LosOS apps";
      wantedBy = [ "multi-user.target" ];
      wants = [ "network-online.target" ];
      after = [ "network-online.target" ] ++ userManagers;
      path = [
        pkgs.jq
        config.systemd.package
      ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
      };
      script = ''
        for record in ${stateDir}/*/app.json; do
          [[ -e "$record" ]] || continue
          # An app of the box's own cluster from before (a chart run as
          # shared) has no project here and keeps running there.
          jq -e '.phase == "running" and (.kind == "compose" or .runAs == "notshared")' "$record" > /dev/null || continue
          release=$(jq -r .release "$record")
          if [[ -e "${heldDir}/$release/compose.json" ]]; then
            systemctl start --no-block "losos-podman-app@$release.service"
          else
            echo "losos-podman-apps: $release has no shaped project; remove it and install it again" >&2
          fi
        done
      '';
    };
  };
}
