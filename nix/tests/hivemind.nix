# nixos-test-vms config for hivemind (modules/hivemind.nix,
# backend/hivemind-server): three boxes on one LAN, driven through their
# control sockets the way lososd drives them.
#
#   1. `cand` and `third` pair with `home` by typing the code it shows; a
#      code works once, and a wrong one is refused;
#   2. a person's files are written on `home`, their home box;
#   3. under load, `home` hands their head to both candidates, which hold
#      nothing else until asked;
#   4. reading one file on `cand` fetches only what that file needs, and
#      what lands on its disk is sealed: the file's text is nowhere in it;
#   5. the person signs in on `cand`: `third` deletes its copy at once, and
#      `cand` at the end of the session;
#   6. the seed survives a restart, so the pairing still holds after one.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  box =
    name: sharing:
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
        sharingMyStorage = sharing;
        # What runs hivemind on a box that keeps no one else's files.
        sharingLocally = !sharing;
        hivemind.package = lososPkgs.losos-hivemind;
      };
      # The test network has no mDNS; name every box as mDNS would.
      networking.hostName = name;
      networking.extraHosts =
        pkgs.lib.concatMapStrings
          (n: ''
            ${nodes.${n}.networking.primaryIPAddress} ${n}.local
          '')
          [
            "home"
            "cand"
            "third"
          ];
      environment.systemPackages = [ pkgs.socat ];
      virtualisation = {
        memorySize = 768;
        cores = 1;
      };
    };
in
pkgs.testers.nixosTest {
  name = "losos-hivemind";

  nodes = {
    home = box "home" false;
    cand = box "cand" true;
    third = box "third" true;
  };

  testScript = ''
    import random

    sock = "/run/losos-hivemind/control.sock"


    def ask(node, line):
        out = node.succeed(
            f"printf '%s\\n' '{line}' | socat -t 60 - UNIX-CONNECT:{sock}"
        ).strip()
        return out


    def ok(node, line):
        out = ask(node, line)
        assert out == "ok" or out.startswith("ok\t"), f"{line.split(chr(9))[0]}: {out}"
        return out[3:]


    # Booted one by one: three VMs at once crawl under TCG.
    for node in [home, cand, third]:
        node.start()
        node.wait_for_unit("losos-hivemind.service")
        node.wait_for_open_port(2334)

    with subtest("boxes pair by typing the code another shows"):
        for other in [cand, third]:
            code = ok(home, "pair-show")
            assert ok(other, f"pair-type\tws://home.local:2334\t{code}") == "home.local"
        wrong = ask(third, "pair-type\tws://home.local:2334\tabcdabcdabcdabcdabcd")
        assert wrong.startswith("error"), wrong

    person = "ab12cd34"
    key = "5a" * 32
    rng = random.Random(7)
    marker = "hivemind-plaintext-marker"
    plan = (marker + "".join(rng.choice("abcdef0123") for _ in range(30000))).encode().hex()
    photo = bytes(rng.getrandbits(8) for _ in range(60000)).hex()

    with subtest("the home box keeps the person's files"):
        ok(home, f"write\t{person}\t{key}\tnotes/plan.md\t{plan}")
        ok(home, f"write\t{person}\t{key}\tphotos/cat.raw\t{photo}")

    with subtest("under load, home hands the head to the candidates"):
        ok(home, f"push\t{person}\tcand.local,third.local")
        for node in [cand, third]:
            node.fail(f"find /var/lib/losos-hivemind/objects/{person} -type f | grep -q .")

    with subtest("a candidate fetches only what the file needs, sealed"):
        assert ok(cand, f"read\t{person}\t{key}\tnotes/plan.md") == plan
        held = int(cand.succeed(f"du -sb /var/lib/losos-hivemind/objects/{person} | cut -f1"))
        assert 30000 < held < 60000, f"held {held} bytes"
        cand.fail(f"grep -r -q {marker} /var/lib/losos-hivemind")
        # The grep above can find the marker: it does in a file that has it.
        cand.succeed(f"echo {marker} > /tmp/control && grep -q {marker} /tmp/control")

    with subtest("signing in on one candidate drops the others"):
        assert ok(home, f"signed-in\t{person}\tcand.local") == "third.local"
        third.wait_until_fails(f"test -e /var/lib/losos-hivemind/objects/{person}")
        cand.succeed(f"test -e /var/lib/losos-hivemind/objects/{person}")
        ok(cand, f"end\t{person}")
        cand.fail(f"test -e /var/lib/losos-hivemind/objects/{person}")

    with subtest("the box's key survives a restart"):
        cand.systemctl("restart losos-hivemind.service")
        cand.wait_for_open_port(2334)
        ok(home, f"push\t{person}\tcand.local")
        assert ok(cand, f"read\t{person}\t{key}\tphotos/cat.raw") == photo
  '';
}
