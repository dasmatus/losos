# nixos-test-vms config for LosOS Forum and the blogs (modules/forum.nix,
# backend/src/forum/).
#
# A box with the real lososd, nginx, LosOS Login, losos-forum and the built
# admin UI; a laptop on the LAN with a browser; and `social`, a tiny
# fediverse server (forum/social.py) with one account, @zoe@social.test,
# whose certificate the box trusts through the test's own CA. What is
# asserted:
#
#   * the service is its own user on a socket only nginx's group opens, and
#     the sidebar lists Forum and Blogs;
#   * a visitor reads the Forum and the blogs, and is sent to LosOS Login to
#     write; a signed-in person starts a topic, replies and talks in a
#     channel, and a channel hands out only newer messages;
#   * a form another site sends is refused, and headers a client sends
#     naming a person are not believed;
#   * behind a local gateway (secondaryPath) or with no edge the pages stay
#     readable, say why, and every write answers 409 with the reason;
#   * a blog post is MDX, found by WebFinger as acct:matus@mattbox.test and
#     drawn as an ActivityPub actor;
#   * zoe follows with a signed Follow, a request signed by another key is
#     refused, the box answers with a signed Accept and sends the next post
#     to zoe's inbox signed with matus's key, zoe's reply lands under the
#     post as a comment (its script gone) and her Delete takes it away;
#   * the comment contract other apps use (/api/forum/graphql),
#     which refuses another site's mutation, and no older route answers;
#   * the pictures, with and without JavaScript, on a desktop and a phone.
{ pkgs }:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  ui = import ./admin-ui-without-lab.nix lososPkgs.losos-admin-ui;

  user = "matus";
  password = "Correct-Horse-Battery-9";
  gateDir = "/run/losos-test-gate";
  publicNames = "/var/lib/losos-test/domains.json";

  # The test's CA and social.test's certificate under it.
  certs = pkgs.runCommand "forum-test-certs" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir -p $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=LosOS forum test CA" \
      -keyout $out/ca.key -out $out/ca.pem
    openssl req -newkey rsa:2048 -nodes -subj "/CN=social.test" \
      -keyout $out/social.key -out social.csr
    printf 'subjectAltName=DNS:social.test\n' > ext
    openssl x509 -req -in social.csr -CA $out/ca.pem -CAkey $out/ca.key -CAcreateserial \
      -days 3650 -extfile ext -out $out/social.pem
  '';

  python = pkgs.python3.withPackages (ps: [ ps.cryptography ]);
  social = pkgs.writeShellScriptBin "forum-social" ''
    exec ${python}/bin/python3 ${./forum/social.py} "$@"
  '';

  plan =
    name: attrs:
    pkgs.writeText "plan-${name}.json" (
      builtins.toJSON (
        {
          width = 1280;
          height = 800;
        }
        // attrs
      )
    );
  phone = {
    width = 390;
    height = 844;
    colorScheme = "dark";
  };
  forumPage = name: path: selector: {
    inherit name path;
    waitFor = {
      inherit selector;
    };
  };
  pages = [
    (forumPage "forum" "/forum/" "[data-forum=index]")
    (forumPage "latest" "/forum/latest" "[data-forum=latest]")
    (forumPage "category" "/forum/c/general" "[data-forum=category]")
    (forumPage "topic" "/forum/t/1" "[data-forum=topic]")
    (forumPage "channel" "/forum/c/lounge" "[data-message]")
    (forumPage "blogs" "/blog/" "[data-forum=blogs]")
    (forumPage "blog" "/blog/matus" "[data-forum=blog]")
    (forumPage "post" "/blog/matus/hello-fediverse" "[data-forum=article]")
  ];
  plans = {
    signed-in = plan "signed-in" { shots = pages; };
    signed-in-phone = plan "signed-in-phone" (phone // { shots = pages; });
    no-script = plan "no-script" {
      script = false;
      shots = pages;
    };
    visitor = plan "visitor" {
      shots = [
        (forumPage "visitor-forum" "/forum/" "[data-forum-sign-in]")
        (forumPage "visitor-post" "/blog/matus/hello-fediverse" "[data-forum=article]")
      ];
    };
    closed = plan "closed" {
      shots = [
        (forumPage "closed-forum" "/forum/" "[data-forum-closed]")
        (forumPage "closed-topic" "/forum/t/1" "[data-forum-closed]")
      ];
    };
    write = plan "write" {
      shots = [ (forumPage "write" "/blog/matus/new" "[data-forum=editor]") ];
    };
  };
in

pkgs.testers.nixosTest {
  name = "losos-forum";

  nodes = {
    box =
      { ... }:
      {
        imports = map (m: ../../modules/${m}.nix) [
          "options"
          "containers"
          "tls"
          "daemon"
          "identity"
          "config-repo"
          "forum"
        ];
        losos = {
          hostName = "mattbox";
          backend.package = lososPkgs.losos-ctl;
          backend.plugins = lososPkgs.losos-plugins;
          admin.ui = ui;
          git.enable = false;
        };
        lososInternal.forum = {
          inherit gateDir publicNames;
          privateNetwork = true;
        };
        security.pki.certificateFiles = [ "${certs}/ca.pem" ];
        networking.hosts."192.168.1.3" = [ "social.test" ];
        environment.systemPackages = [
          pkgs.sqlite
          lososPkgs.losos-copy-db
        ];
        virtualisation = {
          memorySize = 1536;
          cores = 2;
          vlans = [ 1 ];
        };
      };

    laptop =
      { ... }:
      {
        imports = [ screens.browser ];
        environment.systemPackages = [
          pkgs.curl
          pkgs.jq
        ];
        environment.etc = lib.mapAttrs' (
          name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
        ) plans;
        virtualisation.vlans = [ 1 ];
      };

    social = _: {
      environment.systemPackages = [ social ];
      networking.hosts."192.168.1.1" = [ "mattbox.test" ];
      networking.firewall.allowedTCPPorts = [ 443 ];
      systemd.services.forum-social = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          ExecStart = "${social}/bin/forum-social serve /var/lib/social ${certs}/social.pem ${certs}/social.key";
          StateDirectory = "social";
        };
      };
      virtualisation.vlans = [ 1 ];
    };
  };

  # The script is in ./forum: setup.py (the box, the people, the
  # service), board.py (reading, writing, the gate), api.py (what
  # GraphQL refuses) and fediverse.py (blogs, ActivityPub, comments, pictures).
  testScript = ''
    USER = "${user}"
    PASSWORD = "${password}"
    GATE = "${gateDir}"
    PUBLIC_NAMES = "${publicNames}"
  ''
  + lib.concatMapStrings (f: builtins.readFile f + "\n") [
    ./forum/setup.py
    ./forum/board.py
    ./forum/api.py
    ./forum/fediverse.py
  ];
}
