# The mesh's configuration folder over hivemind, signed (modules/autoprovision.nix,
# backend/src/mesh_folder.rs, backend/src/losos/mesh.rs). Two boxes with the real
# lososd keep modules/overrides.nix in step over a hivemind folder; a third box,
# paired with one of them, writes whatever it likes there. Untrusted, replayed,
# edited and unsigned copies are refused, and so is a move of an owner-only setting.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  names = [
    "alpha"
    "beta"
    "mallory"
  ];

  # Every box runs hivemind; the two honest ones run lososd too.
  hivemindBox =
    name:
    { nodes, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/credentials.nix
        ../../modules/hivemind.nix
      ];
      losos = {
        hostName = name;
        tpm.enable = false;
        sharingLocally = true; # what runs hivemind
        hivemind.package = lososPkgs.losos-hivemind;
      };
      networking.hostName = name;
      # The test network has no mDNS; name every box as mDNS would.
      networking.extraHosts = pkgs.lib.concatMapStrings (n: ''
        ${nodes.${n}.networking.primaryIPAddress} ${n}.local
      '') names;
      environment.systemPackages = [
        pkgs.socat
        pkgs.jq
        pkgs.git
      ];
      virtualisation = {
        memorySize = 1536;
        cores = 2;
      };
    };

  box =
    name:
    { lib, ... }:
    {
      imports = [
        (hivemindBox name)
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
        ../../modules/autoprovision.nix
      ];
      losos = {
        backend.package = lososPkgs.losos-ctl;
        autoprovision.enable = true;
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
    };
in
pkgs.testers.nixosTest {
  name = "losos-mesh-config";

  nodes = {
    alpha = box "alpha";
    beta = box "beta";
    mallory = hivemindBox "mallory";
  };

  testScript = ''
    import hashlib
    import json
    import time

    sock = "/run/losos-hivemind/control.sock"
    folder = hashlib.sha256(b"losos mesh configuration folder v1").hexdigest()[:32]
    key = hashlib.sha256(b"losos mesh configuration key v1").hexdigest()
    text_path = "modules/overrides.nix"
    seal_path = "modules/overrides.nix.sig"

    def ask(node, *words):
        line = "\t".join(words)
        out = node.succeed(
            f"printf '%s\\n' '{line}' | socat -t 60 - UNIX-CONNECT:{sock}"
        ).strip()
        assert out == "ok" or out.startswith("ok\t"), f"{words[0]}: {out}"
        return out[3:]

    def put(node, path, text):
        ask(node, "write", folder, key, path, text.encode().hex())
    def get(node, path):
        return bytes.fromhex(ask(node, "read", folder, key, path)).decode()
    def pair(shows, types):
        code = ask(shows, "pair-show")
        assert ask(types, "pair-type", f"ws://{shows.name}.local:2334", code) == f"{shows.name}.local"

    def mesh(node):
        return json.loads(node.succeed("losos-ctl config"))["mesh"]
    def wait_for(node, state, needle, timeout=600):
        deadline = time.monotonic() + timeout
        while True:
            r = mesh(node)["report"]
            print(node.name, r)
            if r["state"] == state and needle in r["detail"]:
                return
            assert time.monotonic() < deadline, f"{node.name}: waited for {state} with {needle!r}"
            time.sleep(5)

    def overrides(node):
        return node.succeed("cat /etc/nixos/modules/overrides.nix")
    def write_overrides(node, extra):
        node.succeed(
            "printf '{ ... }:\\n{\\n  losos.hostName = \"mesh\";\\n" + extra + "}\\n'"
            " > /etc/nixos/modules/overrides.nix"
        )

    start_all()
    for node in [alpha, beta, mallory]:
        node.wait_for_unit("losos-hivemind.service")

    with subtest("the first box writes its own copy, signed"):
        alpha.wait_for_unit("lososd.service")
        wait_for(alpha, "ok", "this box's")
        alpha_key = mesh(alpha)["key"]
        assert alpha_key.startswith("ed25519:"), alpha_key
        seal = get(alpha, f"alpha/{seal_path}")
        assert "box alpha" in seal and alpha_key in seal, seal
        first = (get(alpha, f"alpha/{text_path}"), seal)

    with subtest("boxes pair; a third box pairs with one of them"):
        pair(alpha, beta)
        pair(beta, mallory)

    with subtest("a second box refuses a text signed by a box it does not trust"):
        beta.wait_for_unit("lososd.service")
        wait_for(beta, "ok", "this box's")
        write_overrides(alpha, "  losos.repos.enable = false;\\n")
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
        assert "took the mesh" in beta.succeed("git -C /etc/nixos log -1 --format=%s")

    with subtest("a paired box cannot get a text taken"):
        # Beta writes its own copy; alpha stops, so nothing heals its place.
        wait_for(beta, "ok", "this box's")
        alpha.succeed("systemctl stop lososd")
        # Alpha's first signed copy replayed, then edited after signing.
        ask(mallory, "share", folder, key)
        put(mallory, f"alpha/{seal_path}", first[1])
        put(mallory, f"alpha/{text_path}", first[0] + "# evil\n")
        wait_for(beta, "refused", "does not match")
        put(mallory, f"mallory/{text_path}", "{ ... }:\n{\n  losos.hostName = \"evil\";\n}\n")
        wait_for(beta, "refused", "the copy of mallory: it carries no signature")
        assert "losos.repos.enable = false;" in overrides(beta), overrides(beta)
        assert "evil" not in overrides(beta), overrides(beta)
        alpha.succeed("systemctl start lososd")

    with subtest("a trusted box cannot move a setting only the owner sets"):
        write_overrides(
            alpha,
            "  losos.repos.enable = false;\\n"
            "  losos.cache.substituters = [ \"http://evil.example\" ];\\n",
        )
        wait_for(alpha, "ok", "Pushed")
        wait_for(beta, "refused", "losos.cache.substituters")
        assert "evil.example" not in overrides(beta), overrides(beta)
  '';
}
