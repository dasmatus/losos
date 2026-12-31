# nixos-test-vms config for "Show hints" in LosOS Repos' diffs: the servers
# that the browser runs (modules/mason.nix, backend/plugins/mason,
# admin-ui/app/src/language-servers/).
#
#   * a pull request changes Rust, TypeScript and Python. The owner's browser
#     asks for the hints, the box fetches the two servers it does not have,
#     and rust-analyzer, TypeScript and basedpyright each name parameters;
#   * a second browser gets the kept ones, with the registry gone;
#   * the frame they run in may reach no network, and a visitor can
#     read what is kept and install nothing.
#
# The box has no internet: registry.py answers for GitHub and npm with the
# real packages. Before pictures: losos-admin-ui of an older tree in
# LOSOS_OLD_UI, with the driver run by hand.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  npm = pkgs.linkFarm "npm-packages" {
    "typescript-6.0.3.tgz" = pkgs.fetchurl {
      url = "https://registry.npmjs.org/typescript/-/typescript-6.0.3.tgz";
      hash = "sha256-M80O4b6qjJ6dFanag2xi3epMNKQtfC00nbyA2UFl0io=";
    };
    "browser-basedpyright-1.40.3.tgz" = pkgs.fetchurl {
      url = "https://registry.npmjs.org/browser-basedpyright/-/browser-basedpyright-1.40.3.tgz";
      hash = "sha256-8zddZAvDTQJdplaR3Wim/YtfIXJSt022qvJTDKTfeNI=";
    };
  };
in
pkgs.testers.nixosTest {
  name = "losos-language-servers";
  globalTimeout = 7200;

  nodes = {
    box = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/repos.nix
      ];
      losos = {
        hostName = "gardenbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = lososPkgs.losos-admin-ui;
        git.enable = true;
      };
      systemd.services = {
        lososd.environment = {
          LOSOS_MASON_ORIGIN = "http://127.0.0.1:8900";
          LOSOS_NPM_ORIGIN = "http://127.0.0.1:8900";
        };
        registry = {
          wantedBy = [ "multi-user.target" ];
          serviceConfig.ExecStart = "${pkgs.python3}/bin/python3 ${./language-servers/registry.py} 8900 ${npm}";
        };
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    };

    laptop =
      { lib, ... }:
      {
        imports = [ screens.browser ];
        environment.systemPackages = [
          pkgs.gitMinimal
          pkgs.jq
        ];
        virtualisation = {
          memorySize = lib.mkForce 4096;
          vlans = [ 1 ];
        };
      };
  };

  testScript = import ./repos/graph.nix + ''
    import json
    import os

    BASE = "https://192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"
    REPO = "notshared/garden"
    KEPT = f"{BASE}/language-servers/kept"

    start_all()
    for unit in ("nginx", "lososd", "losos-repos", "registry"):
        box.wait_for_unit(f"{unit}.service")
    box.wait_for_open_port(3000)
    laptop.wait_for_unit("multi-user.target")

    def ok(field, given=None, token=None):
        return repos_ok(box, field, given, token=token or admin)

    with subtest("a box with an owner and a pull request in three languages"):
        laptop.wait_until_succeeds(f"curl -skf {BASE}/api/setup/claim | jq -e .ready", timeout=600)
        claim = json.dumps({"name": "ada", "password": PASSWORD})
        laptop.succeed(f"curl -skf -X POST {BASE}/api/setup/claim -H 'Content-Type: application/json' -d '{claim}'")
        box.wait_for_unit("losos-login.service")
        box.wait_for_open_port(9091)
        admin = box.succeed("cat /var/lib/losos-repos/admin-token").strip()
        ok("adminAccountEnsure", {"login": "notshared", "input": {"full_name": "Ada", "email": "ada@gardenbox.local"}})
        made = ok("adminTokenCreate", {"login": "notshared", "input": {"name": "laptop", "scopes": ["write:repository", "write:issue"], "replace": True}})
        ok("repoCreate", {"input": {"name": "garden", "description": "Beds, and when to water them", "private": True}}, token=made["token"])
        laptop.succeed(
            "cp -r ${./language-servers/garden} /tmp/garden && chmod -R u+w /tmp/garden && cd /tmp/garden"
            " && git init -q -b main && git config user.name Ada && git config user.email ada@gardenbox.local"
            " && git config http.sslVerify false"
            f" && git remote add box https://x:{made['token']}@192.168.1.1/git/{REPO}.git"
            " && git add . && git commit -qm 'Plan the beds' && git push -q box main"
            " && git checkout -qb storm"
            " && sed -i 's/beans.water(12, 45)/beans.water(8, 30)/' core/src/lib.rs"
            " && sed -i 's/Nitra\", 3/Nitra\", 7/' web/today.ts"
            " && sed -i 's/Beans\", 4/Beans\", 6/' tools/harvest.py"
            " && git commit -qam 'Water before the storm' && git push -q box storm"
        )
        pull = ok("pullCreate", repos_at(REPO, input={"title": "Water before the storm", "body": "", "head": "storm", "base": "main"}), token=made["token"])

    def look(name, steps, **more):
        """Opens the changed files as Ada and takes a picture."""
        plan = {"width": 1280, "height": 900, "variants": [{"colorScheme": "light", "dpr": 2, "hideCaret": True}], "shots": [
            {"name": name, "path": f"/repos/{REPO}/pulls/{pull['number']}/files",
             "waitFor": {"selector": "[data-row=add]"}, "steps": steps, **more}]}
        laptop.succeed(f"cat > /tmp/plan.json <<'PLAN'\n{json.dumps(plan)}\nPLAN")
        try:
            laptop.succeed(f"losos-capture --base {BASE} --plan /tmp/plan.json --out /tmp/shots/{name} --user ada --password '{PASSWORD}'", timeout=1800)
        finally:
            laptop.copy_from_machine(f"/tmp/shots/{name}", "shots")

    def hinted(file, text):
        return {"waitFor": {"selector": f'[data-file-diff="{file}"] [data-hint]:text-is("{text}")'}, "timeout": 60000}

    turn_on = {"click": {"selector": "[data-hints] [data-slot=switch]"}}
    all_three = [
        {"waitFor": {"selector": "[data-hints=on]"}, "timeout": 900000},
        hinted("core/src/lib.rs", "litres:"),
        hinted("web/today.ts", "days:"),
        hinted("tools/harvest.py", "crates="),
    ]

    old_ui = os.environ.get("LOSOS_OLD_UI", "")
    if old_ui:
        with subtest("the pictures: the same page before"):
            ui = "${lososPkgs.losos-admin-ui}"
            box.succeed(f"mount --bind {old_ui} {ui} && systemctl restart nginx")
            look("before", [])
            box.succeed(f"umount {ui} && systemctl restart nginx")

    with subtest("the box fetches what is missing, and each server names parameters"):
        laptop.fail(f"curl -skf {KEPT}/index.json")
        look("after", [turn_on, *all_three], live=True, settle=3000)
        index = json.loads(laptop.succeed(f"curl -skf {KEPT}/index.json"))
        print(index)
        files = {one["name"]: one["file"] for one in index["servers"] if one["state"] == "done"}
        assert sorted(files) == ["basedpyright", "rust-analyzer", "typescript-language-server"], index
        assert files["basedpyright"] == "basedpyright-1.40.3.tgz", files

    with subtest("a second browser needs neither GitHub nor npm"):
        box.succeed("systemctl stop registry && systemctl restart lososd")
        box.wait_for_open_port(8082)
        look("again", [turn_on, *all_three], live=True, settle=3000)

    with subtest("the frame is shut, and a visitor installs nothing"):
        head = laptop.succeed(f"curl -skf -D - -o /dev/null {BASE}/language-servers/index.html").lower()
        assert "connect-src 'none'" in head and "x-frame-options: sameorigin" in head, head
        assert head.count("content-security-policy:") == 1, head
        laptop.succeed(f"curl -skf -o /dev/null {KEPT}/{files['basedpyright']}")
        laptop.fail(f"curl -skf {BASE}/language-servers/nothing-here.js")
        code = laptop.succeed(f"curl -sk -o /dev/null -w '%{{http_code}}' -X POST {BASE}/api/mason/servers/basedpyright/install")
        assert code == "401", code
  '';
}
