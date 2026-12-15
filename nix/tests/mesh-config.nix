# The mesh configuration mirror, signed (modules/autoprovision.nix,
# backend/src/mesh_sign.rs, backend/src/losos/mesh.rs).
#
# Two boxes with the real lososd keep their modules/overrides.nix in step
# through a git mirror a third machine serves over plain git:// with pushes
# open to anyone, which is the worst transport a mesh can pick. The test
# asserts what only booted boxes show:
#
#   * a box seeds the mirror with its text and its own signature;
#   * a box refuses a text signed by a box it does not trust, and names it;
#   * once the key is trusted, it takes the signed text and commits it;
#   * whoever writes to the mirror cannot get a text taken by editing a
#     signed one, dropping the signature, or replaying an older signed text;
#   * a trusted box cannot move a setting only the owner sets on each box.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  box =
    name:
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
        ../../modules/autoprovision.nix
      ];
      losos = {
        hostName = name;
        backend.package = lososPkgs.losos-ctl;
        autoprovision.mirror = "git://mirror/mesh.git";
        autoprovision.box = name;
      };
      networking.hostName = lib.mkForce name;
      # The configuration repository the installer leaves behind.
      systemd.services.config-tree = {
        wantedBy = [ "multi-user.target" ];
        before = [ "lososd.service" ];
        unitConfig.ConditionPathExists = "!/etc/nixos/.git";
        serviceConfig.Type = "oneshot";
        path = [ pkgs.git ];
        script = ''
          mkdir -p /etc/nixos/modules
          cd /etc/nixos
          printf '{ ... }:\n{\n  losos.hostName = "mesh";\n}\n' > modules/overrides.nix
          git init -q -b main
          git add -A
          git -c user.name=LosOS -c user.email=losos@box.local commit -qm "The box as installed"
        '';
      };
      environment.systemPackages = [
        pkgs.git
        pkgs.jq
      ];
      virtualisation = {
        memorySize = 1536;
        cores = 2;
      };
    };
in
pkgs.testers.nixosTest {
  name = "losos-mesh-config";

  nodes = {
    mirror = _: {
      services.gitDaemon = {
        enable = true;
        basePath = "/srv/git";
        exportAll = true;
        options = "--enable=receive-pack";
      };
      systemd.tmpfiles.rules = [ "d /srv/git 0755 git git -" ];
      networking.firewall.allowedTCPPorts = [ 9418 ];
      # The test reads the repository as root; git-daemon owns it.
      programs.git = {
        enable = true;
        config.safe.directory = "*";
      };
    };
    alpha = box "alpha";
    beta = box "beta";
  };

  testScript = ''
    import json
    import time

    def mesh(node):
        return json.loads(node.succeed("losos-ctl config"))["mesh"]

    def report(node):
        return mesh(node)["report"]

    def wait_for(node, state, needle, timeout=600):
        """Wait until the node's mesh report is `state` and names `needle`."""
        deadline = time.monotonic() + timeout
        while True:
            r = report(node)
            print(node.name, r)
            if r["state"] == state and needle in r["detail"]:
                return
            assert time.monotonic() < deadline, f"{node.name}: waited for {state} with {needle!r}"
            time.sleep(5)

    def overrides(node):
        return node.succeed("cat /etc/nixos/modules/overrides.nix")

    def idle(node):
        # A take queues a rebuild, which fails here (no flake in /etc/nixos);
        # the next take waits for it to end.
        node.wait_until_succeeds(
            "losos-ctl state --json | jq -e '.rebuild == null or .rebuild.state != \"building\"'",
            timeout=600,
        )

    def mirror_git(args):
        return mirror.succeed(
            "cd /tmp/work && git -c user.name=mallory -c user.email=m@example.org " + args
        ).strip()

    def head():
        return mirror.succeed("git -C /srv/git/mesh.git rev-parse provision").strip()

    def seal_at(text):
        return int(next(l for l in text.splitlines() if l.startswith("at "))[3:])

    with subtest("a mirror anyone may push to"):
        mirror.start()
        mirror.wait_for_unit("git-daemon.service")
        mirror.succeed(
            "git init -q --bare -b provision /srv/git/mesh.git && chown -R git:git /srv/git"
        )

    with subtest("the first box seeds the mirror, signed"):
        alpha.start()
        alpha.wait_for_unit("lososd.service")
        wait_for(alpha, "ok", "signed.")
        alpha_key = mesh(alpha)["key"]
        assert alpha_key.startswith("ed25519:"), alpha_key
        seal = mirror.succeed("git -C /srv/git/mesh.git show provision:modules/overrides.nix.sig")
        assert "box alpha" in seal and alpha_key in seal, seal
        first_seal_at = seal_at(seal)

    with subtest("a second box refuses a text signed by a box it does not trust"):
        beta.start()
        beta.wait_for_unit("lososd.service")
        # Equal texts are in step whoever signed them: nothing to take.
        wait_for(beta, "ok", "The mesh has this box's configuration")
        alpha.succeed(
            "printf '{ ... }:\\n{\\n  losos.hostName = \"mesh\";\\n  losos.repos.enable = false;\\n}\\n'"
            " > /etc/nixos/modules/overrides.nix"
        )
        wait_for(alpha, "ok", "Pushed")
        wait_for(beta, "refused", alpha_key)
        assert "repos.enable" not in overrides(beta), overrides(beta)

    with subtest("trusted, the second box takes the signed text"):
        beta.succeed(
            "mkdir -p /run/systemd/system/lososd.service.d && printf '[Service]\\n"
            f"Environment=LOSOS_MESH_TRUSTED_KEYS={alpha_key}\\n'"
            " > /run/systemd/system/lososd.service.d/keys.conf"
            " && systemctl daemon-reload && systemctl restart lososd"
        )
        beta.wait_for_unit("lososd.service")
        wait_for(beta, "ok", "signed by alpha")
        assert "losos.repos.enable = false;" in overrides(beta), overrides(beta)
        subject = beta.succeed("git -C /etc/nixos log -1 --format=%s")
        assert "took the mesh's configuration" in subject, subject
        idle(beta)

    with subtest("whoever writes to the mirror cannot get a text taken"):
        mirror.succeed("git clone -q git://localhost/mesh.git /tmp/work")
        signed_head = head()
        # Edited after signing.
        mirror_git("checkout -q provision")
        mirror.succeed("sed -i 's/repos.enable = false/repos.enable = true/' /tmp/work/modules/overrides.nix")
        mirror_git("commit -qam 'edit a signed text'")
        mirror_git("push -q origin provision")
        wait_for(beta, "refused", "does not match")
        # The signature dropped.
        mirror_git("rm -q modules/overrides.nix.sig")
        mirror_git("commit -qm 'drop the signature'")
        mirror_git("push -q origin provision")
        wait_for(beta, "refused", "no signature")
        assert "losos.repos.enable = false;" in overrides(beta), overrides(beta)
        # An older signed text replayed: alpha's first push, on top.
        seed = mirror.succeed("git -C /srv/git/mesh.git rev-list --max-parents=0 provision").strip()
        mirror_git(f"checkout -q {seed} -- modules")
        mirror_git("commit -qm 'replay the seed'")
        mirror_git("push -q origin provision")
        assert seal_at(mirror.succeed("cat /tmp/work/modules/overrides.nix.sig")) == first_seal_at
        wait_for(beta, "refused", "older than the configuration this box already has")
        assert "losos.repos.enable = false;" in overrides(beta), overrides(beta)
        print("signed head before the writes:", signed_head)

    with subtest("a trusted box cannot move a setting only the owner sets"):
        # alpha's own next word is signed and fast-forwards over the writes.
        alpha.succeed(
            "printf '{ ... }:\\n{\\n  losos.hostName = \"mesh\";\\n  losos.repos.enable = false;\\n"
            "  losos.cache.substituters = [ \"http://evil.example\" ];\\n}\\n'"
            " > /etc/nixos/modules/overrides.nix"
        )
        wait_for(alpha, "ok", "Pushed")
        wait_for(beta, "refused", "losos.cache.substituters")
        assert "evil.example" not in overrides(beta), overrides(beta)
  '';
}
