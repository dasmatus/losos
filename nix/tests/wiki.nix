# nixos-test-vms config for LosOS Wiki on a real box: spaces kept as LosOS
# Git wikis (backend/src/forge/wiki.rs, modules/repos.nix), the directory and
# editor in the admin UI at /wikis (admin-ui/app/src/wikis/), a space's
# published site at /wiki/<owner>/<space>/ (src/wiki/site.tsx, the `/wiki/`
# location of modules/containers.nix), and the knowledge bases LosOS Cloud
# lists for the directory (backend/src/cloud/notes/kb.rs), behind the real
# front vhost and LosOS Login, with lososd claiming the box.
#
# The box shares and is in a mesh, so LosOS Cloud publishes knowledge bases
# (nix/cluster.nix is not imported: `cluster.enable` is the gate's half,
# with no edge to join, as in nix/tests/notes.nix). The laptop is the
# owner's computer on the LAN, and Eva has an account in LosOS Repos:
#
#   * the owner clones salmon-linux.wiki.git, writes pages in folders with a
#     sidebar, a footer and a picture, and pushes them; Eva writes the wiki
#     of her public repository through the API; the owner's plans stay
#     private and have no wiki;
#   * a Forgejo box's wiki left on disk beside its repository, on `master`
#     with HEAD at a branch it lacks, is its repository's wiki after a
#     restart, never a repository of its own;
#   * who reads and who writes: Eva reads the owner's space for the box and
#     cannot write it; a visitor reads Eva's public one alone, through nginx;
#     a save over a page that changed meanwhile is refused; a picture is
#     served as a picture, and nothing else from the wiki is;
#   * the owner publishes a folder of notes as a knowledge base;
#   * Chromium signs in through LosOS Login and pictures /wikis, a page, the
#     editor, the search, a new space, the published site and LosOS Repos's
#     repository menu (nix/tests/screens/), light, dark and on a phone, then
#     saves an edit and makes a space in the browser, and the test reads
#     both back from Git.
#
# LOSOS_WIKI_OLD_UI, a losos-admin-ui from before LosOS Wiki, gives the
# pictures their "before" column: its pages over the same box, with
# /wiki/ falling through to the admin page as it did.
{ pkgs }:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  noLab = import ./admin-ui-without-lab.nix;
  screens = import ./screens { inherit pkgs; };

  # The lab shelf, a picture the wiki keeps (drawn, fixtures/team-story).
  lab = ./fixtures/team-story/lab.png;

  pages = {
    "Home.md" = ''
      # Salmon Linux

      How we build, install and check Salmon Linux. Start with [[Installing]], and read [the kernel guide](Guides/Kernel) before you build an ISO.

      ![The lab shelf in December](lab.png)

      ## The lab

      | Machine | Role | Installed |
      | --- | --- | --- |
      | lab-01 | Fast boot tests | 8 Dec |
      | lab-03 | Old Wi-Fi card | 10 Dec |
      | labbox | Mirror and mesh | 2 Dec |

      ## Who does what

      - **Eva** owns the boot and the lab machines.
      - **Marek** keeps the lab shelf and the USB sticks.
    '';
    "Installing.md" = ''
      # Installing

      Boot the USB stick, pick the disk, and wait about ten minutes. In a VM, give it 4 GB of memory and a 40 GB disk.

      Our Windows laptops reach the box in the browser or the LosOS app. Install three boxes to test [[Guides/Storage|mesh storage]].
    '';
    "Guides.md" = ''
      # Guides

      What we learned, one page per job. [[Guides/Kernel]] and [[Guides/Storage]] so far.
    '';
    "Guides/Kernel.md" = ''
      # Kernel

      Salmon Linux uses the 6.18 LTS kernel for the whole support year, not the newest one.

      1. Set `boot.kernelPackages` to `linuxPackages_6_18`.
      2. Build the ISO on Mesh CI and boot it on lab-03 first.
      3. Note the boot time in SL-1.

      A new LTS kernel is a new release, not an update. Back to [[../Installing|installing]].
    '';
    "Guides/Storage.md" = ''
      # Mesh storage

      Three boxes on one LAN join into one pool. Without an edge they find each other on the LAN; with one, through it.
    '';
    "_Sidebar.md" = ''
      **Salmon Linux**

      - [[Home]]
      - [[Installing]]
      - [[Guides/Kernel|Kernel]]
    '';
    "_Footer.md" = ''
      Every change is a commit in the space's history in LosOS Repos.
    '';
  };
  wiki = pkgs.runCommand "salmon-linux-wiki" { } (
    lib.concatStrings (
      lib.mapAttrsToList (path: text: ''
        mkdir -p "$out/$(dirname '${path}')"
        cp ${pkgs.writeText "page.md" text} "$out/${path}"
      '') pages
    )
    + ''
      cp ${lab} $out/lab.png
    ''
  );

  plan =
    name: attrs:
    pkgs.writeText "plan-${name}.json" (
      builtins.toJSON (
        {
          width = 1280;
          height = 860;
          variants = [
            {
              suffix = "light";
              colorScheme = "light";
            }
            {
              suffix = "dark";
              colorScheme = "dark";
            }
            {
              suffix = "phone";
              colorScheme = "light";
              width = 390;
              height = 844;
            }
          ];
        }
        // attrs
      )
    );

  garden = {
    selector = "[data-wiki-page=\"Home\"] img[alt=\"The lab shelf in December\"]";
  };
  plans = {
    after = plan "after" {
      shots = [
        {
          name = "space";
          path = "/wikis/notshared/salmon-linux/";
          waitFor = garden;
        }
        {
          name = "folder-page";
          path = "/wikis/notshared/salmon-linux/Guides/Kernel";
          waitFor.selector = "[data-wiki-page=\"Guides/Kernel\"] [data-wiki-sidebar]";
        }
        {
          name = "editor";
          path = "/wikis/notshared/salmon-linux/Installing";
          waitFor.selector = "[data-wiki-edit]";
          steps = [
            { click.selector = "[data-wiki-edit]"; }
            { waitFor.selector = "[data-wiki-editor] textarea"; }
          ];
        }
        {
          name = "search";
          path = "/wikis";
          waitFor.selector = "[data-wiki-entry=\"space:notshared/salmon-linux\"]";
          steps = [
            {
              fill = {
                label = "Search the pages of every wiki on this box";
                value = "kernel";
              };
            }
            { press = "Enter"; }
            { waitFor.selector = "[data-wiki-results] [data-hit=\"salmon-linux/Guides/Kernel\"]"; }
            { waitFor.selector = "[data-wiki-results] [data-hit^=\"lab-machines/\"]"; }
          ];
        }
        {
          name = "new-space";
          path = "/wikis";
          waitFor.selector = "[data-wiki-entry=\"space:notshared/salmon-linux\"]";
          steps = [
            {
              click = {
                role = "button";
                name = "New space";
              };
            }
            {
              fill = {
                label = "Name";
                value = "Team handbook";
              };
            }
            { waitText = "Repository: Team-handbook"; }
          ];
        }
        {
          name = "site";
          path = "/wiki/notshared/salmon-linux/";
          waitFor = garden;
        }
        {
          name = "site-directory";
          path = "/wiki/";
          waitFor.selector = "[data-wiki-directory] [data-wiki-space=\"eva/kernel-notes\"]";
        }
      ];
    };
    # The same addresses on the build before LosOS Wiki: no pages there yet.
    before = plan "before" {
      shots =
        map
          (s: {
            inherit (s) name path;
            waitFor.selector = "body";
            steps = [ { sleep = 4000; } ];
          })
          [
            {
              name = "space";
              path = "/wikis/notshared/salmon-linux/";
            }
            {
              name = "site";
              path = "/wiki/notshared/salmon-linux/";
            }
            {
              name = "git-repository";
              path = "/repos/notshared/salmon-linux";
            }
          ];
    };
    # The handbook's pictures of LosOS Wiki and LosOS Repos, in its three
    # languages: handbook/docs/img/{wiki-*,losos-repos-repository}{,-sk,-de}.png.
    # The repository page is here rather than above: on a phone its menu,
    # Wiki included, is folded away.
    handbook = plan "handbook" {
      variants =
        map
          (l: {
            inherit (l) suffix locale;
            colorScheme = "light";
          })
          [
            {
              suffix = "en";
              locale = "en-US";
            }
            {
              suffix = "sk";
              locale = "sk-SK";
            }
            {
              suffix = "de";
              locale = "de-DE";
            }
          ];
      shots = [
        {
          name = "wiki-directory";
          path = "/wikis";
          waitFor.selector = "[data-wiki-entry=\"space:notshared/salmon-linux\"]";
        }
        {
          name = "wiki-space";
          path = "/wikis/notshared/salmon-linux/";
          waitFor = garden;
        }
        {
          name = "wiki-site";
          path = "/wiki/notshared/salmon-linux/";
          waitFor = garden;
        }
        {
          name = "losos-repos-repository";
          path = "/repos/notshared/salmon-linux";
          waitFor.selector = "[data-repo-wiki]";
        }
      ];
    };
    # Done once, in the browser: an edit saved, a space made.
    edit = pkgs.writeText "plan-edit.json" (
      builtins.toJSON {
        width = 1280;
        height = 860;
        shots = [
          {
            name = "edit-saved";
            path = "/wikis/notshared/salmon-linux/Installing";
            waitFor.selector = "[data-wiki-edit]";
            steps = [
              { click.selector = "[data-wiki-edit]"; }
              {
                fill = {
                  label = "Text in Markdown";
                  value = "# Installing\n\nBoot the USB stick and pick the disk. The target disk needs at least 32 GB.\n";
                };
              }
              {
                fill = {
                  label = "What changed";
                  value = "Note the 32 GB minimum";
                };
              }
              {
                click = {
                  role = "button";
                  name = "Save";
                };
              }
              { gone.selector = "[data-wiki-editor]"; }
              { waitFor.selector = "[data-wiki-page=\"Installing\"]"; }
            ];
          }
          {
            name = "space-made";
            path = "/wikis";
            waitFor.selector = "[data-wiki-entry=\"space:notshared/salmon-linux\"]";
            steps = [
              {
                click = {
                  role = "button";
                  name = "New space";
                };
              }
              {
                fill = {
                  label = "Name";
                  value = "Team handbook";
                };
              }
              {
                click = {
                  role = "button";
                  name = "Make the space";
                };
              }
              { waitFor.selector = "[data-wiki-page=\"Home\"]"; }
            ];
          }
        ];
      }
    );
  };
in

pkgs.testers.nixosTest {
  name = "losos-wiki";

  nodes = {
    box = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/mdns.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/cloud.nix
        ../../modules/repos.nix
      ];
      networking.hostName = "teambox";
      losos = {
        hostName = "teambox";
        backend.package = lososPkgs.losos-ctl;
        admin.ui = noLab lososPkgs.losos-admin-ui;
        cloud.enable = true;
        git.enable = true;
        mdns.enable = true;
        # Sharing and in a mesh: knowledge bases on.
        sharingMyStorage = true;
        cluster.enable = true;
      };
      # The box before LosOS Wiki: /wiki/ was the admin page's, like any
      # other address it did not know.
      specialisation.before.configuration.services.nginx.virtualHosts."losos-front".locations."/wiki/" =
        lib.mkForce
          { tryFiles = "$uri /index.html"; };
      environment.systemPackages = [
        pkgs.jq
        pkgs.curl
        pkgs.gitMinimal
      ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    };

    laptop = _: {
      imports = [ screens.browser ];
      services.avahi = {
        enable = true;
        nssmdns4 = true;
      };
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
        pkgs.gitMinimal
      ];
      environment.etc = lib.mapAttrs' (
        name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
      ) plans;
      # A refused push fails instead of asking for a password.
      environment.variables.GIT_TERMINAL_PROMPT = "0";
      virtualisation = {
        # Chromium and three picture variants under TCG.
        memorySize = lib.mkForce 3072;
        diskSize = 3072;
        vlans = [ 1 ];
      };
    };
  };

  testScript = ''
    import json
    import os
    import re

    HOST = "teambox.local"
    BASE = f"https://{HOST}"
    CA = "/etc/losos-box.pem"
    PASSWORD = "Correct-Horse-Battery-9"

    # One machine at a time: two TCG guests booting together can miss the
    # driver's wait for a shell.
    box.succeed("true")
    laptop.succeed("true")
    box.wait_for_unit("nginx.service")
    box.wait_for_unit("lososd.service")
    box.wait_for_unit("losos-repos.service")
    box.wait_for_unit("losos-cloud.service")
    box.wait_for_open_port(3000)

    cert = box.succeed("cat /var/lib/losos-tls/cert.pem")
    laptop.succeed(f"cat > {CA} <<'EOF'\n{cert}EOF")
    laptop.succeed(f"git config --system http.sslCAInfo {CA}")
    git_admin = box.succeed("cat /var/lib/losos-repos/admin-token").strip()

    def curl(args):
        return laptop.succeed(f"curl -s --cacert {CA} {args}")

    def status(args):
        return int(curl(f"-o /dev/null -w '%{{http_code}}' {args}"))

    def forge(method, path, body=None, token=None):
        """LosOS Repos's API on its loopback port: (status, JSON or text)."""
        args = f"-s -o /tmp/forge -w '%{{http_code}}' -X {method}"
        args += f" -H 'Authorization: token {token or git_admin}'"
        if body is not None:
            box.succeed(f"cat > /tmp/body.json <<'EOF'\n{json.dumps(body)}\nEOF")
            args += " -H 'Content-Type: application/json' --data-binary @/tmp/body.json"
        code = int(box.succeed(f"curl {args} http://127.0.0.1:3000/api/v1{path}"))
        out = box.succeed("cat /tmp/forge")
        try:
            return code, json.loads(out)
        except ValueError:
            return code, out

    def ok(method, path, body=None, token=None, want=(200, 201, 204)):
        code, doc = forge(method, path, body, token)
        assert code in want, (method, path, code, doc)
        return doc

    def token_for(login):
        doc = ok("POST", f"/admin/users/{login}/tokens",
                 {"name": "laptop", "scopes": ["write:repository", "read:user"], "replace": True})
        return doc["token"]

    with subtest("the owner claims the box"):
        laptop.wait_until_succeeds(f"getent hosts {HOST}", timeout=120)
        laptop.wait_until_succeeds(
            f"curl -sf --cacert {CA} {BASE}/api/setup/claim | jq -e .ready", timeout=600
        )
        out = curl(
            f"-w '\\n%{{http_code}}' -X POST {BASE}/api/setup/claim"
            " -H 'Content-Type: application/json'"
            f" -d '{json.dumps({"name": "juraj", "password": PASSWORD})}'"
        )
        assert out.rsplit("\n", 1)[1] == "200", out
        box.wait_for_unit("authelia-losos.service")
        box.wait_for_open_port(9091)

    with subtest("two people and three repositories"):
        ok("PUT", "/admin/users/notshared", {"full_name": "Juraj", "email": "juraj@teambox.local"})
        ok("PUT", "/admin/users/eva", {"full_name": "Eva", "email": "eva@teambox.local"})
        owner = token_for("notshared")
        eva = token_for("eva")
        ok("POST", "/user/repos", {"name": "salmon-linux", "description": "LosOS for office mini-PCs", "visibility": "internal"}, token=owner)
        ok("POST", "/user/repos", {"name": "offers", "description": "", "visibility": "private"}, token=owner)
        ok("POST", "/user/repos", {"name": "kernel-notes", "description": "What we measured on the lab machines", "visibility": "public"}, token=eva)

    with subtest("the owner pushes the garden's wiki with git"):
        url = f"https://x:{owner}@{HOST}/git/notshared/salmon-linux.wiki.git"
        # No wiki yet: nothing to clone, and the first push makes it.
        laptop.fail(f"git clone -q {url} /tmp/nothing")
        laptop.succeed(
            "mkdir -p /tmp/garden && cd /tmp/garden && git init -q -b main",
            "cp -r ${wiki}/. /tmp/garden/ && chmod -R u+w /tmp/garden",
            "cd /tmp/garden && git add -A"
            " && git -c user.name=Juraj -c user.email=juraj@teambox.local commit -qm 'Start the Salmon Linux wiki'",
            f"cd /tmp/garden && git push -q {url} main",
        )
        w = ok("GET", "/repos/notshared/salmon-linux/wiki", token=owner)
        assert w["exists"] and w["writable"] and w["home"] == "Home", w
        names = [p["name"] for p in w["pages"]]
        assert names == ["Guides", "Guides/Kernel", "Guides/Storage", "Home", "Installing"], names
        assert w["clone_url"].endswith("/repos/notshared/salmon-linux.wiki.git"), w
        page = ok("GET", "/repos/notshared/salmon-linux/wiki/pages/Guides/Kernel", token=owner)
        assert page["title"] == "Kernel" and page["sidebar_page"] == "_Sidebar", page
        assert "Every change is a commit" in page["footer"], page
        assert page["updated"]["author"] == "Juraj", page
        # The wiki is no repository of its own.
        names = [r["name"] for r in ok("GET", "/users/notshared/repos", token=owner)]
        assert sorted(names) == ["offers", "salmon-linux"], names

    with subtest("Eva writes her public wiki in the browser's way, page by page"):
        home = ok("PUT", "/repos/eva/kernel-notes/wiki/pages/Home",
                  {"text": "# Kernel notes\n\n[[Boot times]] and the Wi-Fi list.\n", "sha": None}, token=eva)
        ok("PUT", "/repos/eva/kernel-notes/wiki/pages/Boot-times",
           {"text": "# Boot times\n\nThe 6.18 LTS kernel boots lab-01 in 11 seconds and lab-04 in 19.\n", "sha": None, "message": "Write down the boot times"},
           token=eva)
        times = ok("GET", "/repos/eva/kernel-notes/wiki/pages/Boot-times", token=eva)
        assert times["history"][0]["subject"] == "Write down the boot times", times
        # A save over a page that changed meanwhile is refused.
        code, _ = forge("PUT", "/repos/eva/kernel-notes/wiki/pages/Home",
                        {"text": "mine", "sha": "0" * 40}, token=eva)
        assert code == 409, code
        code, _ = forge("PUT", "/repos/eva/kernel-notes/wiki/pages/Boot-times", {"text": "new", "sha": None}, token=eva)
        assert code == 409, code
        assert ok("GET", "/repos/eva/kernel-notes/wiki/pages/Home", token=eva)["sha"] == home["sha"]

    with subtest("who reads and who writes"):
        mine = {w["full_name"]: w for w in ok("GET", "/wikis", token=owner)["wikis"]}
        assert sorted(mine) == ["eva/kernel-notes", "notshared/salmon-linux"], mine
        assert mine["notshared/salmon-linux"]["writable"] and not mine["eva/kernel-notes"]["writable"], mine
        hers = {w["full_name"]: w for w in ok("GET", "/wikis", token=eva)["wikis"]}
        assert sorted(hers) == ["eva/kernel-notes", "notshared/salmon-linux"], hers
        assert not hers["notshared/salmon-linux"]["writable"], hers
        code, _ = forge("PUT", "/repos/notshared/salmon-linux/wiki/pages/Installing", {"text": "x", "sha": None}, token=eva)
        assert code in (403, 404), code
        laptop.fail(f"git ls-remote https://x:{eva}@{HOST}/git/notshared/plans.wiki.git")
        laptop.succeed(f"git clone -q https://x:{eva}@{HOST}/git/notshared/salmon-linux.wiki.git /tmp/eva-garden")
        laptop.succeed("echo more >> /tmp/eva-garden/Home.md && cd /tmp/eva-garden"
                       " && git -c user.name=Eva -c user.email=eva@teambox.local commit -qam more")
        laptop.fail("cd /tmp/eva-garden && git push -q origin main")
        # A visitor, through nginx: the public space alone.
        seen = json.loads(curl(f"{BASE}/git/api/v1/wikis?q=boot"))
        assert [w["full_name"] for w in seen["wikis"]] == ["eva/kernel-notes"], seen
        # The page called so first, then the lines that say it.
        assert [h["page"] for h in seen["hits"]] == ["Boot-times", "Home"], seen
        assert status(f"{BASE}/git/api/v1/repos/notshared/salmon-linux/wiki") == 404
        assert status(f"{BASE}/git/api/v1/repos/notshared/salmon-linux/wiki/pages/Home") == 404
        # The search finds titles first, then lines.
        hits = ok("GET", "/repos/notshared/salmon-linux/wiki/search?q=kernel", token=owner)["hits"]
        assert hits[0]["page"] == "Guides/Kernel" and hits[0]["line"] is None, hits
        # One hit per page, however many of its lines match.
        assert [h["page"] for h in hits] == ["Guides/Kernel", "Guides", "Home"], hits
        # A picture is served as one; a page's file is not.
        head = curl(f"-D - -o /tmp/lab.png -H 'Authorization: token {owner}' {BASE}/git/api/v1/repos/notshared/salmon-linux/wiki/raw/lab.png")
        assert re.search(r"(?im)^content-type: image/png", head), head
        assert re.search(r"(?im)^x-content-type-options: nosniff", head), head
        laptop.succeed("cmp /tmp/lab.png ${lab}")
        assert status(f"-H 'Authorization: token {owner}' {BASE}/git/api/v1/repos/notshared/salmon-linux/wiki/raw/Home.md") == 404
        assert status(f"{BASE}/git/api/v1/repos/notshared/salmon-linux/wiki/raw/lab.png") == 404
        # Published sites: the page is there for anyone, the data for whom it is.
        assert status(f"{BASE}/wiki/eva/kernel-notes/Boot-times") == 200
        assert status(f"{BASE}/wiki/") == 200

    with subtest("a wiki Forgejo left on disk is its repository's"):
        box.succeed(
            "cd /var/lib/losos-repos/repositories/notshared"
            " && runuser -u losos-repos -- git init -q --bare -b main suppliers.git"
            " && runuser -u losos-repos -- git init -q --bare -b main suppliers.wiki.git",
            "rm -rf /tmp/suppliers && mkdir /tmp/suppliers && cd /tmp/suppliers && git init -q -b master"
            " && printf '# Old wiki\\n\\nPhone numbers of the lab suppliers.\\n' > Home.md && git add -A"
            " && git -c user.name=Juraj -c user.email=juraj@teambox.local commit -qm 'Home'"
            " && chmod -R a+rX /tmp/suppliers"
            " && runuser -u losos-repos -- git -c safe.directory='*'"
            "    -C /var/lib/losos-repos/repositories/notshared/suppliers.wiki.git fetch -q /tmp/suppliers master:master",
            "systemctl restart losos-repos.service",
        )
        box.wait_for_open_port(3000)
        names = sorted(r["name"] for r in ok("GET", "/users/notshared/repos", token=owner))
        assert names == ["offers", "salmon-linux", "suppliers"], names
        w = ok("GET", "/repos/notshared/suppliers/wiki", token=owner)
        assert w["exists"] and w["branch"] == "master" and w["home"] == "Home", w
        assert "Phone numbers" in ok("GET", "/repos/notshared/suppliers/wiki/pages/Home", token=owner)["text"]

    with subtest("a folder of notes published as a knowledge base"):
        head = curl(
            f"-D - -o /dev/null {BASE}/auth/api/firstfactor -H 'Content-Type: application/json'"
            f" -d '{json.dumps({"username": "juraj", "password": PASSWORD})}'"
        )
        m = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
        assert m, head
        me = f"-H 'Cookie: {m.group(1)}'"
        dav = f"{BASE}/remote.php/webdav"
        laptop.wait_until_succeeds(
            f"curl -sf --cacert {CA} -u 'juraj:{PASSWORD}' -X PROPFIND -H 'Depth: 0' {dav}/ -o /dev/null",
            timeout=120,
        )
        curl(f"-f -u 'juraj:{PASSWORD}' -X MKCOL {dav}/Lab%20machines")
        laptop.succeed(
            "printf '# lab-01\\n\\nBoots the 6.18 LTS kernel in 11 seconds.\\n' > /tmp/lab-01.md",
            "printf '# lab-04\\n\\nThe one with the loud fan.\\n' > /tmp/lab-04.md",
        )
        curl(f"-f -u 'juraj:{PASSWORD}' -T /tmp/lab-01.md {dav}/Lab%20machines/lab-01.md")
        curl(f"-f -u 'juraj:{PASSWORD}' -T /tmp/lab-04.md {dav}/Lab%20machines/lab-04.md")
        out = curl(
            f"-f -X POST {me} -H 'Content-Type: application/json'"
            f" -d '{json.dumps({"path": "Lab machines", "title": "Lab machines", "audience": "anyone"})}' {BASE}/cloud/api/kb"
        )
        assert json.loads(out)["slug"] == "lab-machines", out
        index = json.loads(curl(f"'{BASE}/kb/api/?q=kernel'"))
        assert [s["title"] for s in index["sites"]] == ["Lab machines"], index
        assert [h["path"] for h in index["hits"]] == ["lab-01.md"], index

    def capture(name, out):
        try:
            laptop.succeed(
                f"losos-capture --base {BASE} --plan /etc/losos-test/plan-{name}.json"
                f" --out /tmp/shots/{out} --user juraj --password '{PASSWORD}'",
                timeout=3600,
            )
        finally:
            laptop.copy_from_machine(f"/tmp/shots/{out}", "shots")
        report = json.loads(laptop.succeed(f"cat /tmp/shots/{out}/report.json"))
        return report

    with subtest("Chromium pictures LosOS Wiki"):
        report = capture("after", "after")
        print(json.dumps(report, indent=1))

    with subtest("an edit and a new space, made in the browser"):
        capture("edit", "edit")
        planting = ok("GET", "/repos/notshared/salmon-linux/wiki/pages/Installing", token=owner)
        assert "needs at least 32 GB" in planting["text"], planting
        assert planting["history"][0]["subject"] == "Note the 32 GB minimum", planting
        # Saved by whoever signed in, under the name LosOS Login gives them.
        assert planting["history"][0]["author"] == "juraj", planting
        laptop.succeed(f"cd /tmp/garden && git pull -q https://x:{owner}@{HOST}/git/notshared/salmon-linux.wiki.git main")
        laptop.succeed("grep -q 'needs at least 32 GB' /tmp/garden/Installing.md")
        repo = ok("GET", "/repos/notshared/Team-handbook", token=owner)
        assert repo["visibility"] == "internal", repo
        assert ok("GET", "/repos/notshared/Team-handbook/wiki", token=owner)["home"] == "Home"

    with subtest("the handbook's pictures, in English, Slovak and German"):
        capture("handbook", "handbook")

    with subtest("the pictures: the same addresses before LosOS Wiki"):
        old_ui = os.environ.get("LOSOS_WIKI_OLD_UI", "")
        if old_ui:
            ui = "${noLab lososPkgs.losos-admin-ui}"
            box.succeed(
                "/run/booted-system/specialisation/before/bin/switch-to-configuration test",
                f"mount --bind {old_ui} {ui}",
                "systemctl restart nginx",
            )
            box.wait_for_open_port(443)
            capture("before", "before")
  '';
}
