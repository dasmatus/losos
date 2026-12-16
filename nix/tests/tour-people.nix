# nixos-test-vms config for the first-run tour as people see it
# (admin-ui/app/src/tour/, and backend/plugins/basic/src/tour/ without
# JavaScript), signed in at LosOS Login on a box that runs LosOS Repos.
#
# nix/tests/tour.nix walks the owner's tour as the wizard leaves it, signed
# in by the spare key. This one has two real people: Matus, who claimed the
# box, and Eva, whom he added under Users with her own account. What is
# asserted:
#
#   * Matus's tour is the owner's: the six steps every box has, Repos
#     (LosOS Repos answers here), lending memory to AI models, his profile
#     and bringing people in, in the sidebar's order;
#   * Eva's opens by itself the first time she signs in, and is the
#     member's: a welcome, Repos, her profile, signing in once at LosOS Login
#     and where to find the tour again, with no step about running the box;
#   * with JavaScript off, /basic/tour lists the same steps for each of them;
#   * nothing trips the page's policy and no page scrolls sideways.
#
# Every step is photographed by a browser on the laptop. `before`, the root
# of an earlier tree, builds that tree's lososd, plugins and admin UI
# instead, and takes the same pictures without asserting the steps: the
# before half of the pull request's pictures.
#
#   nix build .#checks.x86_64-linux.losos-tour-people
#   nix build --impure --expr '(import ./nix/tests/tour-people.nix {
#     pkgs = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
#     before = /path/to/main; })'
{
  pkgs,
  before ? null,
}:

let
  after = before == null;
  tree = if after then ../.. else before;
  lososPkgs = import "${tree}/nix/packages.nix" { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  # The admin UI as it ships, without the Diagrams page, which this test
  # never opens.
  ui = import "${tree}/nix/tests/admin-ui-without-lab.nix" lososPkgs.losos-admin-ui;

  hostName = "mattbox";
  password = "Correct-Horse-Battery-9";
  evaPassword = "Eva-Long-Password-3";
  overrides = pkgs.writeText "overrides.nix" (
    builtins.replaceStrings [ ''losos.hostName = "losos";'' ] [ ''losos.hostName = "${hostName}";'' ] (
      builtins.readFile ../../modules/overrides.nix
    )
  );
in

pkgs.testers.nixosTest {
  name = if after then "losos-tour-people" else "losos-tour-people-before";

  nodes = {
    box = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/config-repo.nix
        ../../modules/repos.nix
      ];
      losos = {
        inherit hostName;
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = ui;
        repos.enable = true;
      };
      virtualisation = {
        memorySize = 2048;
        cores = 2;
        vlans = [ 1 ];
      };
    };

    laptop = _: {
      imports = [ screens.browser ];
      environment.systemPackages = [ pkgs.curl ];
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = ''
    import json

    BOX = "192.168.1.1"
    AFTER = ${if after then "True" else "False"}
    OWNER = [
        "Your apps, on your box",
        "Add more apps",
        "Keep your code in Repos",
        "See where the space goes",
        "Lend it while you sleep",
        "Lend memory to AI models",
        "Put a face to your name",
        "Bring your people",
        "It updates itself at night",
        "Find this tour again",
    ]
    MEMBER = [
        "Welcome to this box",
        "Keep your code in Repos",
        "Put a face to your name",
        "One sign-in for every app",
        "Find this tour again",
    ]
    TOUR = {"selector": "[data-testid=tour]"}

    start_all()
    box.succeed("install -D -m 644 ${overrides} /etc/nixos/modules/overrides.nix")
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(443)
    laptop.wait_for_unit("multi-user.target")

    def curl(args):
        return laptop.succeed(f"curl -sk {args}")

    def capture(name, plan, user, word):
        """Pictures of the plan, signed in as `user`, by the laptop's browser."""
        laptop.succeed(f"mkdir -p /tmp/plans && cat > /tmp/plans/{name}.json <<'EOF'\n{json.dumps(plan)}\nEOF")
        laptop.succeed(
            f"losos-capture --base https://{BOX} --plan /tmp/plans/{name}.json "
            f"--out /tmp/screens/{name} --user {user} --password '{word}'",
            timeout=3600,
        )
        seen = json.loads(laptop.succeed(f"cat /tmp/screens/{name}/report.json"))
        for page in seen:
            assert page["pageWidth"] <= page["width"], f"{name}: a page scrolls sideways: {page}"
            if AFTER:
                assert page["csp"] == [], f"{name}: the policy refused something: {page}"

    def walk(prefix, titles, storage):
        """A shot per step: the tour, moved to that step by its dot, checked by
        its title. Before, `titles` is only how many steps there were."""
        shots = []
        for i, title in enumerate(titles, start=1):
            steps = [{"click": {"role": "button", "name": f"Go to step {i}"}}, {"sleep": 1500}]
            if AFTER:
                steps.append({"waitFor": {"role": "heading", "name": title}})
            shots.append({"name": f"{prefix}-{i:02d}", "path": "/", "waitFor": TOUR, "storage": storage,
                          "steps": [{"sleep": 4000}] + steps, "settle": 1000})
        return {"width": 1280, "height": 860, "shots": shots}

    with subtest("Matus claims the box and adds Eva under Users"):
        claim = json.dumps({"name": "matus", "password": "${password}"})
        out = curl(
            f"-w '\\n%{{http_code}}' -X POST https://{BOX}/api/setup/claim "
            f"-H 'Host: {BOX}' -H 'Content-Type: application/json' -d '{claim}'"
        )
        body, code = out.rsplit("\n", 1)
        assert code == "200", (code, body)
        token = json.loads(body)["token"]
        box.wait_for_unit("authelia-losos.service")
        box.systemctl("start losos-identity-setup.service")
        box.wait_until_succeeds(f"grep -q \"domain: '{BOX}'\" /run/losos-identity/session.yml")
        box.wait_until_succeeds("systemctl is-active authelia-losos.service")
        box.wait_for_open_port(9091)
        eva = json.dumps({"name": "eva", "displayName": "Eva", "password": "${evaPassword}", "groups": ["losos-account"]})
        box.succeed(
            f"curl -fsS -X POST localhost:8082/api/people -H 'Authorization: Bearer {token}' "
            f"-H 'Content-Type: application/json' -d '{eva}'"
        )
        box.wait_for_unit("losos-repos.service")

    with subtest("Matus's tour is the owner's, and opens on its first step"):
        # Before, the owner's tour had eight steps on this box.
        capture("owner", walk("owner", OWNER if AFTER else [""] * 8, {"losos-tour": "pending"}), "matus", "${password}")

    with subtest("Eva's tour opens by itself the first time she signs in, and is the member's"):
        if AFTER:
            capture("member", walk("member", MEMBER, {}), "eva", "${evaPassword}")
        else:
            capture("member", {"width": 1280, "height": 860, "shots": [
                {"name": "member-01", "path": "/", "waitFor": {"selector": "[data-shell-body]"}, "settle": 6000},
            ]}, "eva", "${evaPassword}")

    with subtest("without JavaScript, /basic/tour lists each person's steps"):
        for who, word, titles in [("matus", "${password}", OWNER), ("eva", "${evaPassword}", MEMBER)]:
            steps = [{"waitFor": {"role": "link", "name": t}} for t in titles[:-1]] if AFTER else []
            plan = {"width": 1280, "height": 860, "script": False, "shots": [
                {"name": f"basic-{who}", "path": "/basic/tour", "steps": steps, "settle": 2000, "fullPage": True},
            ]}
            capture(f"basic-{who}", plan, who, word)

    laptop.copy_from_machine("/tmp/screens", "")
  '';
}
