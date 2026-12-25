# nixos-test-vms config for signing in to LosOS Repos with LosOS Login
# (modules/app-sign-in.nix), on the app's side. LosOS Cloud reads the same
# headers itself; nix/tests/cloud.nix covers it.
#
# nix/tests/identity.nix proves who nginx names to each app and when. This
# proves LosOS Repos (modules/repos.nix) does what the names ask, sent the three
# headers on its socket as nginx sends them.
#
# It also runs the call lososd makes to keep each person's name and address
# from LosOS Login in LosOS Repos (backend/src/app_names.rs): GitOp::EnsureUser's
# request.
{ pkgs }:

let
  inherit (pkgs) lib;
  signIn = import ../../modules/app-sign-in.nix { inherit lib; };
  h = signIn.header;
  owner = signIn.ownerAccount;
  lososPkgs = import ../packages.nix { inherit pkgs; };
in

pkgs.testers.nixosTest {
  name = "losos-app-sign-in";

  nodes.apps = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/repos.nix
    ];
    losos.backend.package = lososPkgs.losos-ctl;
    losos.repos.enable = true;
    # The socket's other user. Nothing else here would make the account.
    services.nginx.enable = true;

    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
    ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
    };
  };

  testScript = import ./repos/graph.nix + ''
    # As nginx reaches LosOS Repos: on its socket, as a member of its group.
    SOCKET = {
        "run": "runuser -u nginx --",
        "url": "--unix-socket /run/losos-repos/http.sock http://git/api/graphql",
    }
    ADMIN_TOKEN = "/var/lib/losos-repos/admin-token"

    def who(account, name, email):
        return (
            f"-H '${h.user}: {account}' -H '${h.name}: {name}' -H '${h.email}: {email}'"
        )

    start_all()
    apps.wait_for_unit("multi-user.target")
    apps.wait_for_unit("losos-repos.service")
    apps.wait_for_open_port(3000)

    def git_me(headers=""):
        """(status, value) of the field `me` on the socket."""
        return repos_ask(apps, "me", extra=headers, **SOCKET)

    with subtest("LosOS Repos: the owner arrives as their own account"):
        code, me = git_me(who("${owner}", "Matus", "matus@mattbox.local"))
        assert code == 200, (code, me)
        assert (me["login"], me["full_name"], me["email"]) == ("${owner}", "Matus", "matus@mattbox.local"), me

    with subtest("LosOS Repos: a new person gets an account, not the box"):
        code, me = git_me(who("eva", "Eva", "eva@mattbox.local"))
        assert code == 200 and me["login"] == "eva" and me["is_admin"] is False, (code, me)
        token = apps.succeed(f"cat {ADMIN_TOKEN}").strip()
        users = repos_ok(apps, "adminAccounts", token=token)
        assert {"eva", "${owner}"} <= {u["login"] for u in users}, users

    with subtest("LosOS Repos: no header, no sign-in, and the port never reads one"):
        assert git_me()[0] == 401
        code, _ = repos_ask(apps, "me", extra=who("eva", "Eva", "eva@mattbox.local"))
        assert code == 401, code
        # A name that cannot be an account is refused, not made.
        assert git_me(who("../etc", "x", "x@y"))[0] == 403

    with subtest("LosOS Repos: lososd's request gives an account LosOS Login's name"):
        token = apps.succeed(f"cat {ADMIN_TOKEN}").strip()
        def ensure(login, body):
            return repos_ask(apps, "adminAccountEnsure", {"login": login, "input": body}, token=token)
        # GitOp::EnsureUser's body.
        code, said = ensure("eva", {"full_name": "Eva Novak", "email": "eva@example.org"})
        assert code == 200, (code, said)
        # An empty address leaves the one there.
        code, said = ensure("${owner}", {"full_name": "Matus K", "email": "", "admin": True})
        assert code == 200, (code, said)
        for login, name, email in [("eva", "Eva Novak", "eva@example.org"),
                                   ("${owner}", "Matus K", "matus@mattbox.local")]:
            user = repos_ok(apps, "account", {"login": login}, token=token)
            assert (user["full_name"], user["email"]) == (name, email), user
        assert user["is_admin"] is True, user
        # The account still signs in with LosOS Login's header.
        code, me = git_me(who("eva", "Eva Novak", "eva@example.org"))
        assert code == 200 and me["login"] == "eva", (code, me)
        # lososd's token acts as a person only when it says so.
        me = repos_ok(apps, "me", token=token, extra="-H 'X-Losos-As: eva'")
        assert me["login"] == "eva", me
  '';
}
