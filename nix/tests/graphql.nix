# nixos-test-vms config for lososd's GraphQL API at /api/graphql
# (backend/graphql/, backend/src/graph.rs, modules/api-uploads.nix).
#
# The box runs LosOS Login, lososd with its plugins, nginx, LosOS Cloud,
# LosOS Repos, LosOS Mail and LosOS Chat, so that most routes have something
# to say. A laptop on the LAN (nix/tests/graphql/main.py) claims it, makes a
# few things through mutations, and then, through the front nginx,
#
#   * reads the schema by introspection and asks for every Query field that
#     needs no argument, all the way down, as the owner and as a person with
#     no section but their own account. Where the field's REST route answers,
#     GraphQL answers the same and the schema names every key; where it
#     refuses, GraphQL carries the same status and sentence. Every
#     difference is printed together at the end;
#   * asks for the Query fields that need an argument the same way, with
#     arguments found on the box (graphql/asked.py). A field that file does
#     not name is a fault;
#   * is refused signed out, whatever headers it makes up, and a person gets
#     what they may read and a 403 for the rest in one request;
#   * changes something and reads it back, and cannot by GET or as text;
#   * sends 12 MiB, there and to /api/mail/send, which nginx turns away on
#     /api/ itself.
#   * runs the mutations of graphql/changes_*.py. REST reads each one back,
#     and one that may be sent twice runs as its route too. The names of
#     those it leaves out are printed.
{
  pkgs,
  # Off, the box runs no Stalwart, which takes long to build.
  mail ? true,
}:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  # The built admin UI holds the pages lososd's pages plugin reads. Diagrams
  # is left out: its WebAssembly takes longer to build than this test.
  ui = import ./admin-ui-without-lab.nix lososPkgs.losos-admin-ui;

  domain = name: id: {
    users.groups.${name}.gid = id;
    users.users.${name} = {
      uid = id;
      isNormalUser = true;
      group = name;
      homeMode = "700";
    };
    systemd.tmpfiles.rules = [ "d /home/${name}/data 0700 ${name} ${name} -" ];
  };
in
pkgs.testers.nixosTest {
  name = "losos-graphql";
  globalTimeout = 3 * 3600;

  nodes = {
    box = _: {
      imports = [
        ./patient.nix
        ../../modules/options.nix
        ../../modules/ai.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/chat.nix
        ../../modules/cloud.nix
        ../../modules/config-repo.nix
        ../../modules/problems.nix
        ../../modules/repos.nix
        ../../modules/search.nix
        # The two data domains as modules/configuration.nix makes them.
        (domain "notshared" 1000)
        (domain "shared" 1001)
      ]
      ++ pkgs.lib.optional mail ../../modules/mail.nix;
      networking.hostName = "mattbox";
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = ui;
        cloud.enable = true;
        git.enable = true;
        # Sharing and in a mesh as far as Mail's gate goes; nothing joins.
        sharingMyStorage = true;
        cluster.enable = true;
        shared.fscrypt.enable = false;
      };
      # LosOS Tag's half of lososd, as modules/tag.nix turns it on, the
      # assistant and the builder, with no model to answer any of them.
      systemd.services.lososd.environment = {
        LOSOS_AI_DISABLE = pkgs.lib.mkForce "0";
        LOSOS_AI_OFFICE = pkgs.lib.mkForce "1";
        LOSOS_AI_BUILDER = pkgs.lib.mkForce "1";
        LOSOS_ASSISTANT_URL = "http://127.0.0.1:11434";
        LOSOS_BUILDER_URL = "http://127.0.0.1:11434";
        LOSOS_TAG = "1";
        LOSOS_TAG_MODEL = "qwen3.5:0.8b";
        LOSOS_TAG_URL = "http://127.0.0.1:11434";
      };
      services.lvm.enable = true;
      environment.systemPackages = [ pkgs.gitMinimal ];
      virtualisation = {
        memorySize = 3584;
        cores = 2;
        diskSize = 4096;
        # The volume group of /persist, and a blank disk to list beside it.
        emptyDiskImages = [
          1024
          1100
        ];
        vlans = [ 1 ];
      };
    };

    laptop = _: {
      imports = [ ./patient.nix ];
      environment.systemPackages = [ (pkgs.python3 // { doc = null; }) ]; # nixpkgs cannot build its documentation
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = import ./repos/graph.nix + builtins.readFile ./patient-boot.py + ''
    boot(box)
    for unit in ("lososd", "nginx", "losos-cloud", "losos-repos", "losos-chat"):
        box.wait_for_unit(f"{unit}.service")
    box.wait_for_open_port(8082)
    box.wait_for_open_port(443)

    with subtest("the box has its volume group and its configuration repository"):
        box.succeed(
            "pvcreate /dev/vdb && vgcreate persist-vg /dev/vdb && lvcreate -L 512M -n persist persist-vg",
            "mkfs.ext4 -q /dev/persist-vg/persist && mkdir -p /persist && mount /dev/persist-vg/persist /persist",
            "mkdir -p /etc/nixos/modules && printf '{ ... }:\\n{\\n}\\n' > /etc/nixos/modules/overrides.nix",
            # Moved in whole: lososd commits here too, and may take the lock.
            "cp -r /etc/nixos /etc/nixos-start && cd /etc/nixos-start && git init -q -b main && git add -A && "
            "git -c user.name=box -c user.email=box@mattbox.local commit -qm Start && mv .git /etc/nixos/",
        )
        # The problems plugin finds it at its next scan, within a minute.
        box.succeed("systemd-run --unit=tides sh -c 'exit 3'")

    with subtest("LosOS Repos holds a repository of the owner's"):
        box.wait_for_open_port(3000)
        admin = box.succeed("cat /var/lib/losos-repos/admin-token").strip()
        owner = {"full_name": "Matus", "email": "matus@mattbox.local"}
        repos_ok(box, "adminAccountEnsure", {"login": "notshared", "input": owner}, token=admin)
        repos_ok(box, "repoCreate", {"input": {"name": "garden", "auto_init": True}}, token=admin, extra="-H 'X-Losos-As: notshared'")

    boot(laptop)
    laptop.wait_for_unit("multi-user.target")
    laptop.wait_until_succeeds("ping -c 1 192.168.1.1", timeout=300)
    with subtest("every field answers as its route does"):
        code, said = laptop.execute(
            "set -o pipefail; python3 -u ${./graphql}/main.py https://192.168.1.1 ${../../backend/graphql} "
            "mattbox.home.arpa 2>&1 | tee /dev/console",
            timeout=9000,
        )
        print(said)
        if code != 0:
            print(box.execute("journalctl -u lososd -p warning --no-pager | tail -80")[1])
        assert code == 0, "the faults above"
  '';
}
