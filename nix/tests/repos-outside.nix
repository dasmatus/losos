# nixos-test-vms config for what LosOS Repos reads from other sites
# (modules/repos-outside.nix, backend/src/forge/outside.rs), on a box with the
# units as the install configuration wires them, and a machine that answers as
# github.com, api.github.com, gitlab.com, a plain Git server and a site with
# pictures over HTTPS:
#
#   * a repository of GitHub is imported under its own numbers, and deleted,
#     it leaves nothing behind and can be imported again;
#   * a project out of a GitLab group and the code of a plain Git server too;
#   * a linked picture reaches the reader through the box, and one that
#     somebody's text points at the box's own network does not;
#   * losos-repos itself still reaches neither site.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  stubUi = pkgs.runCommand "stub-admin-ui" { } ''
    mkdir -p $out
    echo "admin ui" > $out/index.html
  '';

  # One authority, which the box trusts, and one certificate for all names.
  certs = pkgs.runCommand "outside-certs" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir -p $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 36500 -subj "/CN=Test authority" \
      -keyout ca.key -out $out/ca.crt
    openssl req -newkey rsa:2048 -nodes -subj "/CN=github.com" -keyout $out/site.key -out site.csr
    printf 'subjectAltName=DNS:github.com,DNS:api.github.com,DNS:gitlab.com,DNS:git.example,DNS:pictures.example,DNS:inside.example\n' > names
    openssl x509 -req -in site.csr -CA $out/ca.crt -CAkey ca.key -CAcreateserial -days 36500 \
      -extfile names -out $out/site.crt
  '';

  # What site.py answers with. Git reads the repository as plain files.
  folder =
    pkgs.runCommand "outside-folder"
      {
        nativeBuildInputs = [
          pkgs.gitMinimal
          pkgs.python3
        ];
      }
      ''
        export HOME=$TMPDIR GIT_AUTHOR_NAME=Octo GIT_AUTHOR_EMAIL=o@x.y
        export GIT_COMMITTER_NAME=Octo GIT_COMMITTER_EMAIL=o@x.y
        git init -q -b main work && cd work
        echo "# Garden" > README.md && git add . && git commit -qm "Dig"
        git checkout -qb less && echo "Less water" > water.md && git add . && git commit -qm "Water less"
        there=$out/github.com/octo/garden.git
        git init -q --bare "$there" && git push -q "$there" main less:refs/pull/9/head
        git -C "$there" symbolic-ref HEAD refs/heads/main && git -C "$there" update-server-info
        python3 ${./repos-outside/github.py} "$out" .
        ${pkgs.runtimeShell} ${./repos-outside/others.sh} "$out" .
        mkdir -p $out/pictures.example $out/inside.example
        printf '\211PNG\r\n\032\n%0100d' 0 > $out/pictures.example/bed.png
        cp $out/pictures.example/bed.png $out/inside.example/bed.png
      '';

  # Outside every private range, so that the unit's IPAddressDeny lets it by.
  public = "93.184.215.14";
in
pkgs.testers.nixosTest {
  name = "losos-repos-outside";

  nodes = {
    box = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/daemon.nix
        ../../modules/repos.nix
        ../../modules/config-repo.nix
      ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        admin.ui = stubUi;
        git.enable = true;
        repos.speedrun = lososPkgs.speedrun;
      };
      security.pki.certificateFiles = [ "${certs}/ca.crt" ];
      networking = {
        hosts = {
          ${public} = [
            "github.com"
            "api.github.com"
            "gitlab.com"
            "git.example"
            "pictures.example"
          ];
          "192.168.1.2" = [ "inside.example" ];
        };
        interfaces.eth1.ipv4.addresses = [
          {
            address = "93.184.215.1";
            prefixLength = 24;
          }
        ];
      };
      environment.systemPackages = [
        pkgs.gitMinimal
        pkgs.jq
      ];
      virtualisation = {
        fileSystems."/var/lib/losos-repos" = import ./repos/noexec-state.nix;
        memorySize = 1536;
        cores = 2;
        vlans = [ 1 ];
      };
    };

    site = _: {
      networking.firewall.allowedTCPPorts = [ 443 ];
      networking.interfaces.eth1.ipv4.addresses = [
        {
          address = public;
          prefixLength = 24;
        }
      ];
      systemd.services.site = {
        wantedBy = [ "multi-user.target" ];
        after = [ "network-online.target" ];
        wants = [ "network-online.target" ];
        script = ''
          cp -r --no-preserve=mode ${folder} /tmp/folder
          exec ${pkgs.python3}/bin/python3 ${./repos-outside/site.py} /tmp/folder ${certs}/site.crt ${certs}/site.key
        '';
      };
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = import ./repos/graph.nix + ''
    start_all()
    site.wait_for_open_port(443)
    box.wait_for_unit("losos-repos.service")
    box.wait_for_open_port(3000)
    # The box reaches the site under both its addresses.
    for name in ["pictures.example", "inside.example"]:
        box.wait_until_succeeds(f"curl -fsS -o /dev/null https://{name}/bed.png")

    admin = box.succeed("cat /var/lib/losos-repos/admin-token").strip()

    def forge(field, given=None, token=None):
        code, value = repos_ask(box, field, given, token=token or admin)
        assert code == 200, (field, code, value)
        return value

    forge("adminAccountEnsure", {"login": "notshared", "input": {"full_name": "Eva", "email": "eva@losos.example"}})
    wanted = {"name": "laptop", "scopes": ["write:repository", "write:issue", "read:user"], "replace": True}
    owner = forge("adminTokenCreate", {"login": "notshared", "input": wanted})["token"]

    with subtest("a repository of GitHub is imported"):
        given = {"address": "https://github.com/octo/garden", "token": "github_pat_only_for_the_garden", "name": "", "visibility": "private"}
        made = forge("repoImport", {"input": given}, owner)
        assert made["name"] == "garden", made

        def over(_):
            state = forge("repo", repos_at("notshared/garden"), owner)["importing"]
            assert state is None or state["phase"] != "failed", state
            return state is None

        retry(over)
        pull = forge("pull", {**repos_at("notshared/garden"), "number": 9}, owner)
        assert pull["title"] == "Water less" and pull["created_at"].startswith("2025-03-02"), pull
        assert pull["user"]["login"] == "octocat@github", pull["user"]
        box.succeed("git -c safe.directory='*' -C /var/lib/losos-repos/repositories/notshared/garden.git cat-file -e refs/heads/pull/9:water.md")
        # GitHub saw the token, and neither the records nor the log kept it.
        assert "/repos/octo/garden/issues" in site.succeed("grep token$ /tmp/folder/asked")
        box.fail("grep -rq github_pat_only_for_the_garden /var/lib/losos-repos")
        box.fail("journalctl -b | grep -v COMMAND | grep -q github_pat_only_for_the_garden")

    ${builtins.readFile ./repos-outside/others.py}
    with subtest("deleted, it can be imported again under its name"):
        assert forge("repoDelete", repos_at("notshared/garden"), owner) is True
        box.fail("ls -d /var/lib/losos-repos/repositories/notshared/garden*")
        assert forge("trackerHome", {}, owner)["projects"] == []
        assert forge("repoImport", {"input": given}, owner)["name"] == "garden"
        retry(over)
        again = forge("pull", {**repos_at("notshared/garden"), "number": 9}, owner)
        assert again["title"] == "Water less", again
        assert len(forge("trackerHome", {}, owner)["projects"]) == 1

    def picture(url):
        path = f"127.0.0.1:3000/api/v1/repos/notshared/garden/issues/9/picture?url={url}"
        return box.succeed(f"curl -s -o /tmp/picture -w '%{{http_code}} %{{content_type}}' -H 'Authorization: token {owner}' '{path}'")

    with subtest("the box passes on a linked picture, and none of its own network"):
        links = "![a](https://pictures.example/bed.png) ![b](https://inside.example/bed.png)"
        forge("repoCommentCreate", {**repos_at("notshared/garden"), "number": 9, "input": {"body": links}}, owner)
        assert picture("https%3A%2F%2Fpictures.example%2Fbed.png") == "200 image/png"
        box.succeed("head -c4 /tmp/picture | grep -aq PNG")
        assert not picture("https%3A%2F%2Finside.example%2Fbed.png").startswith("200")

    with subtest("losos-repos itself reaches no other site"):
        pid = box.succeed("systemctl show -p MainPID --value losos-repos").strip()
        group = box.succeed(f"cut -d: -f3 /proc/{pid}/cgroup").strip()
        box.fail(f"sh -c 'echo $$ > /sys/fs/cgroup{group}/cgroup.procs && exec curl -fsS -m 5 https://github.com/octo/garden.git/HEAD'")
  '';
}
