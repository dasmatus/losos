# Two complete edgeless appliances on one LAN (losos.edgeless,
# modules/edgeless.nix). These are not reduced cloud fixtures: every node
# imports the install-edgeless module list and changes only what a NixOS test
# VM cannot provide (disko/LUKS, a TPM and GPU, and NetworkManager).
#
# The walk proves the behaviour that evaluation cannot:
#   * lososd reports and enforces edgeless mode, starts no edge units and
#     performs no edge scan;
#   * each box discovers the other's A record and _losos._tcp service by real
#     mDNS, with no .local entries in /etc/hosts;
#   * /mesh/v1/link is outside LosOS Login while the person's mesh API is not;
#   * two claimed owners share, accept and download a real file, and each
#     database pins the key the other box advertises;
#   * after both clouds are stopped and boxb's identity is rotated, boxa
#     refuses to dial it and refuses its incoming dial. Neither old pin moves
#     and neither new offer is delivered.
{ pkgs, self }:

let
  inherit (pkgs) lib;

  # Keep the appliance's tmpfs/impermanence model. Only /nix is removed from
  # the persisted set because qemu-vm.nix supplies that store over virtiofs.
  lososPersistence =
    (import ../../modules/impermanence.nix {
      config = { };
      inherit lib pkgs;
    }).environment.persistence."/persist";
  persistedDirs = builtins.filter (d: d != "/nix") lososPersistence.directories;

  # The pinned NixOS firewall script still calls this historical alias,
  # while the pinned iptables package ships only iptables. Keep the real
  # firewall running instead of disabling it in the appliance VMs.
  iptablesAlias = pkgs.writeShellScriptBin "ip4tables" ''
    exec ${pkgs.iptables}/bin/iptables "$@"
  '';

  box =
    name:
    { lib, pkgs, ... }:
    {
      imports = self.nixosConfigurations.install-edgeless._module.args.modules ++ [
        (import ./virtiofs.nix pkgs)
      ];

      # defaults.nix takes the flake as an argument, as it does on the box.
      # extendModules' additions are not in _module.args.modules, so state the
      # edgeless target itself beside the base list it extends.
      _module.args.self = self;
      losos.edgeless = lib.mkForce true;
      losos.hostName = lib.mkForce name;

      # VM-only adaptations. All cloud, daemon, identity, TLS, nginx,
      # hardening and persistence modules above stay in force.
      losos.tpm.enable = false;
      losos.gpu.enable = lib.mkForce false;
      networking.networkmanager.enable = lib.mkForce false;
      disko.enableConfig = false;
      boot.initrd.luks.devices = lib.mkForce { };
      boot.initrd.secrets = lib.mkForce { };

      environment.persistence."/persist" = lib.mkForce {
        inherit (lososPersistence) hideMounts files;
        directories = persistedDirs;
      };

      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
        pkgs.sqlite
      ];
      systemd.services.firewall.path = lib.mkBefore [ iptablesAlias ];

      virtualisation = {
        memorySize = 4096;
        cores = 2;
        # qemu-img grows these qcow2 disks on demand.
        diskSize = 8192;
        # Vlan 77 also lets the optional presenter demo attach vde-tap77
        # without colliding with a typical 192.168.1.0/24 home network.
        vlans = [ 77 ];
        fileSystems."/" = lib.mkForce {
          device = "tmpfs";
          fsType = "tmpfs";
          options = [ "mode=755" ];
        };
        fileSystems."/persist" = lib.mkForce {
          device = "/dev/vda";
          fsType = "ext4";
          neededForBoot = true;
        };
      };

      # disko formats the real /persist with ext4's encrypt feature. Keep
      # fscrypt's real lock/unlock units working on the plain VM disk too.
      boot.initrd.systemd.initrdBin = [ pkgs.e2fsprogs ];
      boot.initrd.systemd.services.losos-test-persist = {
        description = "Give /persist the encrypt feature";
        wantedBy = [ "initrd.target" ];
        after = [ "dev-vda.device" ];
        requires = [ "dev-vda.device" ];
        before = [
          "sysroot-persist.mount"
          "systemd-fsck@dev-vda.service"
        ];
        unitConfig.DefaultDependencies = false;
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
        };
        script = ''
          if ! features=$(tune2fs -l /dev/vda 2>/dev/null); then
            mkfs.ext4 -q -O encrypt /dev/vda
          else
            case "$features" in
              *"Filesystem features:"*" encrypt"*) ;;
              *) tune2fs -O encrypt /dev/vda ;;
            esac
          fi
        '';
      };

      # nixos-install creates this source on hardware. A fresh test disk needs
      # it before impermanence's early /var bind mount.
      boot.initrd.systemd.services.losos-test-persist-dirs = {
        description = "Seed /persist for the appliance's early bind mounts";
        wantedBy = [ "initrd.target" ];
        requires = [ "sysroot-persist.mount" ];
        after = [ "sysroot-persist.mount" ];
        before = [ "sysroot-var.mount" ];
        unitConfig.DefaultDependencies = false;
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
        };
        script = "mkdir -p /sysroot/persist/var";
      };
    };
in

pkgs.testers.nixosTest {
  name = "losos-edgeless-mesh";
  globalTimeout = 2 * 3600;

  nodes = {
    boxa = box "boxa";
    boxb = box "boxb";
  };

  testScript = ''
    import json
    import os
    import re
    import shlex
    import time

    # Presenter-only hooks. An ordinary flake check has no DEMO directory:
    # it opens no host ports, writes no credentials and never waits here.
    DEMO = os.environ.get("LOSOS_EDGELESS_DEMO_DIR")
    PAUSE = os.environ.get("LOSOS_EDGELESS_DEMO_PAUSE") == "1"
    PORTS = {"boxa": 18081, "boxb": 18082}
    sequence = 0

    def note(path, text):
        if DEMO:
            fd = os.open(os.path.join(DEMO, path), os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
            with os.fdopen(fd, "w") as f:
                f.write(text)

    def event(step, caption):
        global sequence
        sequence += 1
        print(f"\n=== {step}: {caption}\n")
        if not DEMO:
            return
        fd = os.open(
            os.path.join(DEMO, "timeline.jsonl"),
            os.O_WRONLY | os.O_CREAT | os.O_APPEND,
            0o600,
        )
        with os.fdopen(fd, "a") as f:
            f.write(json.dumps({"n": sequence, "step": step, "caption": caption, "t": time.time()}) + "\n")
        if PAUSE:
            while not os.path.exists(os.path.join(DEMO, f"ack-{sequence}")):
                time.sleep(1)

    BOXES = {"boxa": boxa, "boxb": boxb}
    PEOPLE = {
        boxa: ("alice", "Alice-Test-Password-9"),
        boxb: ("bre", "Bre-Test-Password-3"),
    }
    NOTE = "The edgeless mesh carried this exact file.\n"
    ANSWER_NOTE = "This offer must not cross after boxb changes its key.\n"

    def base(m):
        return f"https://{m.name}.local"

    def other(m):
        return boxb if m is boxa else boxa

    def curl(m, args):
        return m.succeed(f"curl -skS --max-time 45 {args}")

    def call(m, method, path, cookie=None, data=None, peer=None):
        target = peer.name if peer is not None else m.name
        args = f"-X {method} -w '\\n%{{http_code}}' 'https://{target}.local{path}'"
        if cookie:
            args += f" -H {shlex.quote('Cookie: ' + cookie)}"
        if data is not None:
            args += f" -H 'Content-Type: application/json' -d {shlex.quote(json.dumps(data))}"
        # The front vhost deliberately refuses a box's request to its own LAN
        # address. By default the peer drives the API; an explicit peer target
        # keeps this same machine as the requester.
        requester = m if peer is not None else other(m)
        body, code = curl(requester, args).rsplit("\n", 1)
        return int(code), body

    def overrides_snapshot(m):
        return m.succeed(
            "if test -f /etc/nixos/modules/overrides.nix; then "
            "sha256sum /etc/nixos/modules/overrides.nix; else echo absent; fi"
        )

    def sign_in(m):
        name, password = PEOPLE[m]
        body = json.dumps({"username": name, "password": password})
        head = curl(
            other(m),
            f"-D - -o /dev/null {base(m)}/auth/api/firstfactor "
            f"-H 'Content-Type: application/json' -d {shlex.quote(body)}",
        )
        found = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
        assert found, f"no session cookie on {m.name}: {head}"
        return found.group(1)

    def token(m):
        return m.succeed(
            "systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -"
        ).strip()

    def admin(m, method, path, data=None):
        args = (
            f"-sS --max-time 45 -X {method} -w '\\n%{{http_code}}' "
            f"-H 'Authorization: Bearer {token(m)}' http://127.0.0.1:8082{path}"
        )
        if data is not None:
            args += f" -H 'Content-Type: application/json' -d {shlex.quote(json.dumps(data))}"
        body, code = m.succeed(f"curl {args}").rsplit("\n", 1)
        return int(code), body

    def mesh_box(m, cookie):
        code, body = call(m, "GET", "/cloud/api/mesh/box", cookie)
        assert code == 200, (m.name, code, body)
        return json.loads(body)

    def file_id(m, path):
        return int(m.succeed(
            "sqlite3 /var/lib/losos-cloud/cloud.db "
            + shlex.quote(f"select id from files where owner='notshared' and path='{path}'")
        ).strip())

    def upload(m, path, text):
        name, password = PEOPLE[m]
        quoted = path.replace(" ", "%20")
        requester = other(m)
        requester.succeed(f"cat > /tmp/edgeless-upload <<'EOF'\n{text}EOF")
        # Keep even the test password out of argv; WebDAV is the same real
        # upload route nix/tests/mesh-collab.nix uses.
        requester.succeed(
            f"install -m 0600 /dev/null /tmp/edgeless-curl.conf && "
            f"printf '%s\\n' {shlex.quote(f'user = \"{name}:{password}\"')} "
            ">> /tmp/edgeless-curl.conf"
        )
        requester.succeed(
            f"curl -skSf --max-time 60 --config /tmp/edgeless-curl.conf "
            f"-T /tmp/edgeless-upload '{base(m)}/remote.php/webdav/{quoted}'"
        )

    def pin(m, peer):
        return m.succeed(
            "sqlite3 /var/lib/losos-cloud/.mesh/mesh.db "
            + shlex.quote(f"select key from pins where name='{peer.name}.local'")
        ).strip()

    def journal_mark(m):
        return m.succeed(
            "journalctl -u losos-cloud -n 0 --show-cursor | sed -n 's/^-- cursor: //p'"
        ).strip()

    def diagnose():
        for name, m in BOXES.items():
            print(f"── {name}: failed units ──")
            print(m.execute("systemctl --failed --no-pager 2>&1")[1])
            print(f"── {name}: cloud, daemon, nginx and mDNS journals ──")
            print(m.execute(
                "journalctl -b --no-pager -o cat "
                "-u losos-cloud -u lososd -u nginx -u systemd-resolved 2>&1 | tail -n 250"
            )[1])
            status, _ = m.execute(
                "journalctl -b --no-pager -o cat "
                "-u losos-cloud -u lososd -u nginx -u systemd-resolved "
                "> /tmp/edgeless-journal.log 2>&1"
            )
            if status == 0:
                m.copy_from_machine("/tmp/edgeless-journal.log", f"{name}-journal.log")

    try:
        # Full appliances under emulation can starve one another during their
        # first shell wait, so boot one after the other.
        for m in BOXES.values():
            m.start()
            m.succeed("true")
            m.wait_for_unit("losos-cloud.service", timeout=900)
            m.wait_for_unit("lososd.service")
            m.wait_for_unit("nginx.service")
            m.wait_for_unit("systemd-resolved.service")
            m.wait_for_open_port(443)
            # lososd listens once it has compiled every plugin: seconds
            # under KVM, but under emulation Wasmtime took over two minutes
            # for one plugin and the run of 2026-12-14 timed out at 300.
            m.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health", timeout=1500)
            if DEMO:
                m.forward_port(host_port=PORTS[m.name], guest_port=443)
                note(f"{m.name}.port", str(PORTS[m.name]) + "\n")
                note(f"{m.name}.token", token(m) + "\n")

        with subtest("both full appliances enforce edgeless mode and run no edge units or scans"):
            for m in BOXES.values():
                code, body = admin(m, "GET", "/api/edge")
                assert code == 200, (m.name, code, body)
                edge = json.loads(body)
                assert edge["edgeless"] is True, edge
                assert edge["reachable"] is False and edge["edges"] == [], edge
                assert edge["lanSearched"] is False and edge["path"] is None, edge

                before = overrides_snapshot(m)
                code, body = admin(m, "POST", "/api/change", {"mode": "mesh"})
                refusal = json.loads(body)
                assert code == 409 and refusal["edgeless"] is True, (m.name, code, refusal)
                assert refusal["setting"] == "losos.sharingMyStorage", refusal
                assert overrides_snapshot(m) == before

                for unit in (
                    "losos-tunnel-client.service",
                    "losos-registrar-announce.service",
                    "losos-mesh-join.service",
                    "rke2-agent.service",
                    "losos-inference-lend.service",
                ):
                    m.fail(f"systemctl is-active --quiet {unit}")
                m.succeed("test ! -e /run/losos/edge-path.env")
                m.succeed("test ! -e /run/losos/edge-none")
                m.succeed("test \"$(findmnt -n -o FSTYPE /)\" = tmpfs")
                m.succeed("test -f /var/lib/losos-tls/cert.pem")
                m.succeed("test \"$(systemctl show -p Environment --value lososd | tr ' ' '\\n' | grep '^LOSOS_EDGELESS=')\" = LOSOS_EDGELESS=1")

        cookies = {}
        with subtest("each owner claims their appliance through the real setup and sign-in APIs"):
            for m in BOXES.values():
                name, password = PEOPLE[m]
                other(m).wait_until_succeeds(
                    f"curl -skf {base(m)}/api/setup/claim | jq -e .ready", timeout=300
                )
                code, body = call(
                    m, "POST", "/api/setup/claim", data={"name": name, "password": password}
                )
                assert code == 200, (m.name, code, body)
                m.wait_for_unit("authelia-losos.service")
                m.wait_for_open_port(9091)
                cookies[m.name] = sign_in(m)

        if DEMO:
            credentials = "Throwaway edgeless demo credentials (the VMs are deleted after the walk).\n\n"
            for m in BOXES.values():
                name, password = PEOPLE[m]
                credentials += (
                    f"{m.name}: https://127.0.0.1:{PORTS[m.name]}/  user {name}  password {password}\n"
                    f"{m.name} spare admin key: {token(m)}\n"
                )
            note("credentials.txt", credentials)
            note(
                "INSTRUCTIONS.md",
                "# Edgeless presenter demo\n\n"
                "Two complete, throwaway edgeless appliances are running in the NixOS test\n"
                "driver. Accept each VM's self-signed TLS certificate in the browser.\n\n"
                "- Box A: https://127.0.0.1:18081/ (`alice`)\n"
                "- Box B: https://127.0.0.1:18082/ (`bre`)\n"
                "- With `--host-mdns`: https://boxa.local/ and https://boxb.local/\n\n"
                "The passwords and spare admin keys are in `credentials.txt` beside this\n"
                "file. Use the Mesh and Files pages to inspect discovery and the accepted\n"
                "`edgeless-note.txt` share as the walk reaches those steps. Later steps rotate\n"
                "Box B's mesh identity and prove that both handshake directions refuse it.\n\n"
                "The driver stops both VMs when the walk finishes or fails. Press Enter at\n"
                "each presenter prompt when `--pause` is on; there is no persistent VM to\n"
                "reopen afterwards.\n",
            )
        event("1", "Two complete edgeless appliances are claimed and signed in. Open their pages with the credentials beside the demo log.")

        with subtest("mDNS, the public link route and the protected mesh API"):
            advertised = {}
            for m in BOXES.values():
                peer = boxb if m is boxa else boxa
                m.succeed(f"! grep -F '{peer.name}.local' /etc/hosts")
                found = m.wait_until_succeeds(
                    f"resolvectl query -4 -p mdns --synthesize=no --cache=no {peer.name}.local",
                    timeout=180,
                )
                assert "protocol mDNS/IPv4" in found, found
                advert = m.wait_until_succeeds(
                    f"resolvectl service {peer.name} _losos._tcp local", timeout=180
                )
                assert f"{peer.name}.local:80" in advert, advert

                code, body = call(m, "GET", "/mesh/v1/link", peer=peer)
                assert code == 400, (m.name, code, body)
                code, body = call(m, "GET", "/cloud/api/mesh/box", peer=peer)
                assert code == 401, (m.name, code, body)
                advertised[m.name] = mesh_box(m, cookies[m.name])
                assert advertised[m.name]["name"] == f"{m.name}.local", advertised[m.name]
        event("2", "Each appliance found the other's .local address and _losos._tcp advert by real mDNS. The mesh link route is public; the owner API is not.")

        with subtest("a claimed owner shares a real file and the peer accepts and downloads it"):
            upload(boxa, "edgeless-note.txt", NOTE)
            note_id = file_id(boxa, "edgeless-note.txt")
            code, body = call(
                boxa,
                "POST",
                "/cloud/api/mesh/shares",
                cookies[boxa.name],
                {"fileId": note_id, "to": "bre@boxb.local", "perm": "read"},
            )
            assert code == 201, (code, body)
            shared = json.loads(body)
            share_id = shared["id"]
            boxa.wait_until_succeeds(
                f"curl -skf {base(boxb)}/cloud/api/mesh/incoming "
                f"-H {shlex.quote('Cookie: ' + cookies[boxb.name])} "
                f"| jq -e '.[] | select(.id == \"{share_id}\" and .state == \"pending\")'",
                timeout=180,
            )
            code, body = call(
                boxb, "POST", f"/cloud/api/mesh/incoming/{share_id}/accept", cookies[boxb.name]
            )
            assert code == 200 and json.loads(body)["state"] == "accepted", (code, body)
            code, body = call(
                boxb,
                "GET",
                f"/cloud/api/mesh/incoming/{share_id}/files/{note_id}",
                cookies[boxb.name],
            )
            assert code == 200 and body == NOTE, (code, body)
            boxb.wait_until_succeeds(
                f"curl -skf '{base(boxa)}/cloud/api/mesh/shares?fileId={note_id}' "
                f"-H {shlex.quote('Cookie: ' + cookies[boxa.name])} "
                f"| jq -e '.[] | select(.id == \"{share_id}\" and .state == \"accepted\")'",
                timeout=180,
            )
        event("3", "Alice shared edgeless-note.txt from Box A; Bre accepted it and downloaded the exact file on Box B.")

        with subtest("both databases pin exactly the key the peer advertises"):
            for m, peer in ((boxa, boxb), (boxb, boxa)):
                m.wait_until_succeeds(
                    "sqlite3 /var/lib/losos-cloud/.mesh/mesh.db "
                    + shlex.quote(f"select 1 from pins where name='{peer.name}.local'")
                    + " | grep -q 1",
                    timeout=120,
                )
                assert pin(m, peer) == advertised[peer.name]["key"], (m.name, peer.name)
            old_pins = {
                (boxa.name, boxb.name): pin(boxa, boxb),
                (boxb.name, boxa.name): pin(boxb, boxa),
            }
            old_boxb_key = advertised[boxb.name]["key"]
        event("4", "Both clouds pinned exactly the key the other appliance advertised.")

        with subtest("boxb rotates its identity only after every cloud connection stops"):
            for m in BOXES.values():
                m.systemctl("stop losos-cloud.service")
            for m in BOXES.values():
                m.wait_until_fails("systemctl is-active --quiet losos-cloud.service")
            boxb.succeed(
                "mv /var/lib/losos-cloud/.mesh/identity.pk8 "
                "/var/lib/losos-cloud/.mesh/identity.pk8.before-rotation"
            )
            for m in BOXES.values():
                m.systemctl("start losos-cloud.service")
            for m in BOXES.values():
                m.wait_for_unit("losos-cloud.service")
                m.wait_until_succeeds("test -S /run/losos-cloud/http.sock")
            rotated = mesh_box(boxb, cookies[boxb.name])["key"]
            assert rotated != old_boxb_key, rotated
            marks = {m.name: journal_mark(m) for m in BOXES.values()}

        with subtest("the old pin refuses boxa's dial without delivering the new offer"):
            code, body = call(
                boxa,
                "POST",
                "/cloud/api/mesh/shares",
                cookies[boxa.name],
                {"fileId": note_id, "to": "bre@boxb.local", "perm": "read"},
            )
            assert code == 201, (code, body)
            dial_offer = json.loads(body)["id"]
            boxa.wait_until_succeeds(
                f"journalctl -u losos-cloud --after-cursor='{marks[boxa.name]}' "
                "| grep -F 'answers with a different key than before'",
                timeout=120,
            )
            state = boxa.succeed(
                "sqlite3 /var/lib/losos-cloud/.mesh/mesh.db "
                + shlex.quote(f"select state from outgoing where id='{dial_offer}'")
            ).strip()
            assert state == "unsent", state
            code, body = call(boxb, "GET", "/cloud/api/mesh/incoming", cookies[boxb.name])
            assert code == 200 and all(s["id"] != dial_offer for s in json.loads(body)), body
            assert pin(boxa, boxb) == old_pins[(boxa.name, boxb.name)]
        event("5", "Box B rotated its mesh key. Box A refused to dial it, kept the old pin and did not deliver the new offer.")

        with subtest("the old pin also refuses boxb's answering-direction handshake"):
            upload(boxb, "answer-note.txt", ANSWER_NOTE)
            answer_id = file_id(boxb, "answer-note.txt")
            code, body = call(
                boxb,
                "POST",
                "/cloud/api/mesh/shares",
                cookies[boxb.name],
                {"fileId": answer_id, "to": "alice@boxa.local", "perm": "read"},
            )
            assert code == 201, (code, body)
            answer_offer = json.loads(body)["id"]
            boxa.wait_until_succeeds(
                f"journalctl -u losos-cloud --after-cursor='{marks[boxa.name]}' "
                "| grep -F 'mesh: refused a link' | grep -F 'different key'",
                timeout=120,
            )
            boxb.wait_until_succeeds(
                f"journalctl -u losos-cloud --after-cursor='{marks[boxb.name]}' "
                "| grep -F 'the other box refused: key-changed'",
                timeout=120,
            )
            code, body = call(boxa, "GET", "/cloud/api/mesh/incoming", cookies[boxa.name])
            assert code == 200 and all(s["id"] != answer_offer for s in json.loads(body)), body
            assert pin(boxa, boxb) == old_pins[(boxa.name, boxb.name)]
            assert pin(boxb, boxa) == old_pins[(boxb.name, boxa.name)]
        event("6", "The answering direction refused the changed key too. Both original pins remain and no new offer crossed. The walk is complete; the driver will stop both VMs.")
    except Exception:
        diagnose()
        raise
  '';
}
