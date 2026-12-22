# Sign-in: LosOS Login, the box's own sign-in service, in front of the
# admin pages.
#
# People sign in once, at https://<host>/auth/, with a name and a password,
# and LosOS Login's session cookie opens every admin route after that. nginx
# asks LosOS Login about each /api/ request (auth_request) and hands lososd
# the answer as `Remote-User`; lososd looks the person up and lets them
# through to the sections their groups open (backend/sections.json,
# backend/src/sections.rs). The first person, made by the first-run claim,
# is in losos-admins.
#
# The service itself, `losos-login` (backend/src/signon/), is set up in
# modules/login.nix. This file keeps the nginx side, the people file's
# folder and lososd's secret for asking about tokens.
#
# Three things keep this from locking the owner out of a box with no shell:
#
#   * The spare key still works. A request carrying `Authorization: Bearer`
#     skips LosOS Login (the `if` in the authz location below) and lososd
#     checks the token itself, so the printed key opens the box while LosOS
#     Login is down or not yet started.
#   * The public routes (the claim, health, the terminal's two) never ask
#     LosOS Login at all. They are the `public` entries of sections.json,
#     read here, so nginx and lososd cannot disagree on them.
#   * LosOS Login starts only once the people file exists, so a box that is
#     not claimed yet has nobody to sign in. lososd writes the file at the
#     claim, and a path unit starts the service when it appears.
#
# lososd is the only writer of the people file (backend/src/people.rs):
# argon2id hashes, JSON, root-owned and readable by LosOS Login's group,
# and everyone's address, <name>@ the mail domain, with or without Mail.
# LosOS Login keeps authenticator apps and passkeys; lososd reads who has
# which, and sets an administrator's rules (backend/src/login.rs).
#
# The session cookie is host-only, so it needs no list of names: it works
# on <host>.local, each LAN address and every public name an edge routes to
# the box. It is Secure, so /auth/ redirects plain http to https, and the
# admin UI does the same before it sends anyone to sign in.
#
# LosOS Login answers from anywhere, the tunnel included, because LosOS
# Cloud and LosOS Repos have no sign-in page of their own any more: their
# sign-in pages always send people here. The edge ends TLS and sends the
# request on as http from 127.0.0.1, with `X-Forwarded-Proto: https`; that
# header is believed from loopback only (`$losos_proto`). The admin pages
# stay on the LAN (modules/lan-only.nix).
#
# LosOS Login is also the OAuth provider of the LosOS companion in
# people's AI tools (`losos agents install`, backend/src/companion.rs), of
# the terminal (`losos login`) and of LosOS Desktop's backups
# (modules/login-clients.nix). All sign in with the device code flow: the
# client shows a link and a code, and the person approves it here with
# their password and their second factor when they have one. Their calls
# come as `Authorization: Bearer losos_at_…`, which nginx passes on like
# the spare key, and lososd asks LosOS Login about each token
# (introspection, as the confidential client `lososd`). The secret for
# that is made here on first start.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.identity;
  sections = lib.importJSON ../backend/sections.json;
  # The paths of the public routes, each once.
  allPublic = lib.unique (
    lib.mapAttrsToList (route: _: lib.last (lib.splitString " " route)) (
      lib.filterAttrs (_: section: section == "public") sections.routes
    )
  );
  # A computer whose logins this box manages checks in here
  # (backend/src/schizo.rs): from the office, from home through the edge,
  # and over the box's Tor address once schizo mode sends everything through
  # Tor. So these are the public routes the LAN guard does not hold; the
  # computer's own token is the whole check, and lososd throttles a wrong one.
  devicePaths = lib.filter (lib.hasPrefix "/api/login-devices/self") allPublic;
  publicPaths = lib.subtractLists devicePaths allPublic;

  enabled = cfg.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  # The terminal's two routes, when the tunnel may reach them, are
  # modules/containers.nix's, without the LAN guard.
  throughEdge = [
    "/api/access/host-key"
    "/api/access/call"
  ];
  lanPublicPaths =
    if config.losos.edgeGateway.tunnel.enable && config.losos.access.throughEdge then
      lib.subtractLists throughEdge publicPaths
    else
      publicPaths;
  apiPort = config.losos.admin.apiPort;
  inherit (cfg) port;
  # Where an older build kept its sign-in secrets as plaintext; the
  # credential store adopts them from here (modules/credentials.nix). Only
  # the digest of lososd's client secret stays: it is a hash, not a secret.
  secretsDir = "/var/secrets/losos-identity";
  # The hash LosOS Login checks lososd's own OAuth client secret by.
  lososdDigest = "${secretsDir}/oidc-lososd.digest";
  dir = "/var/lib/losos-identity";
  peopleFile = "${dir}/users.yml";
  lanOnly = import ./lan-only.nix;
  # The box's own Tor and I2P addresses, and those an edge made for it
  # (modules/hidden-lib.nix).
  hidden = import ./hidden-lib.nix { inherit lib pkgs; };
  # The box's own TLS for its public names (modules/public-tls.nix).
  publicTls = import ./public-tls-lib.nix { inherit lib; };
  # The group the people file is readable by: LosOS Login's own.
  fileGroup = "losos-login";

  # What an app's sign-in page shows when LosOS Login cannot sign the person
  # in: while it starts (`waiting`, which asks again by itself), and for a
  # person a rule of LosOS Login holds to their own account (`held`). Plain
  # pages, so they work whatever is down.
  page = name: title: body: ''
    <!doctype html>
    <html lang="en">
    <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    ${lib.optionalString (name == "waiting") ''<meta http-equiv="refresh" content="5">''}
    <title>${title}</title>
    <style>
    :root { color-scheme: light dark; --ground: #f3f5f7; --surface: #ffffff; --ink: #18212a; --muted: #5c6a77; --line: #dce1e6; --accent: #0e6e7d; }
    @media (prefers-color-scheme: dark) { :root { --ground: #0a0e12; --surface: #141b22; --ink: #e2e8ee; --muted: #94a2b0; --line: #212c36; --accent: #48b3c0; } }
    body { margin: 0; min-height: 100vh; display: grid; place-items: center; background: var(--ground); color: var(--ink); font: 15px/1.5 system-ui, sans-serif; }
    main { max-width: 30rem; margin: 1rem; padding: 1.5rem 1.75rem; background: var(--surface); border: 1px solid var(--line); border-radius: 12px; }
    h1 { font-size: 1.15rem; font-weight: 600; margin: 0 0 .5rem; }
    p { margin: .5rem 0; }
    p[lang] { color: var(--muted); font-size: 13.5px; }
    a { color: var(--accent); }
    </style>
    </head>
    <body><main>${body}</main></body>
    </html>
  '';
  signInPages = pkgs.runCommand "losos-sign-in-pages" { } ''
    mkdir -p $out
    cp ${
      pkgs.writeText "waiting.html" (
        page "waiting" "LosOS Login is starting" ''
          <h1>LosOS Login is starting</h1>
          <p>The box has just started. This page tries again by itself in a few seconds.</p>
          <p lang="sk">LosOS Login sa spúšťa. Stránka to o chvíľu skúsi znova sama.</p>
          <p lang="de">LosOS Login startet. Die Seite versucht es gleich von selbst erneut.</p>
        ''
      )
    } $out/waiting.html
    cp ${
      pkgs.writeText "held.html" (
        page "held" "Finish your account first" ''
          <h1>Finish your account first</h1>
          <p>This box asks something of your account before you can use LosOS Cloud and LosOS Repos: a second step at sign-in, or a new password. Open <a href="/settings/account">Your account</a> in the box's admin pages, on the box's own network.</p>
          <p lang="sk">Toto zariadenie od vášho účtu najprv niečo žiada: druhý krok pri prihlásení alebo nové heslo. Otvorte Váš účet na stránkach správy zariadenia, v jeho sieti.</p>
          <p lang="de">Diese Box verlangt zuerst etwas von deinem Konto: einen zweiten Schritt bei der Anmeldung oder ein neues Passwort. Öffne Dein Konto auf den Verwaltungsseiten der Box, in ihrem eigenen Netz.</p>
        ''
      )
    } $out/held.html
  '';
  # For the two apps: where their sign-in page sends a person back to, and
  # the person's account in them, the owner's own for the person who
  # claimed the box and their sign-in name for everyone else
  # (modules/app-sign-in.nix).
  appMaps = ''
    # Where a request comes from, for LosOS Cloud's share below: the LAN,
    # or anywhere else (the tunnel arrives from 127.0.0.1). The ranges are
    # lanOnly's (modules/lan-only.nix).
    geo $losos_lan {
      default 0;
      10.42.0.0/16 0;
      10.0.0.0/8 1;
      172.16.0.0/12 1;
      192.168.0.0/16 1;
    }
    # LosOS Cloud's share (`/internal/losos-cloud-share`): the client's
    # own credentials go on unless lososd named the person they are for.
    map $losos_user $losos_share_authorization {
      "" $http_authorization;
      default "";
    }
    map $uri $losos_app_back {
      ~^/repos/ /repos/;
      ~^/git/ /git/;
      default $request_uri;
    }
    # A person a rule holds to their own account is named to no app,
    # whatever path the question was about: the apps' locations are the
    # only places this is read, so the hold cannot be walked round.
    map "$losos_groups|$losos_user" $losos_app_user {
      "~(^|,)\s*losos-locked\s*(,|\|)" "";
      "~(^|,)\s*${signIn.ownerGroup}\s*(,|\|)" ${signIn.ownerAccount};
      "~\|(?<losos_named>[a-z][a-z0-9._-]*)$" $losos_named;
      default "";
    }
  '';
  # Headers for those two pages: the strict policy a page with no script
  # needs, and no caching, since both change the moment LosOS Login does.
  # add_header here drops the server's own, so all of them are repeated.
  pageHeaders = ''
    add_header Content-Security-Policy "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'" always;
    add_header Cache-Control "no-store" always;
    add_header X-Content-Type-Options "nosniff" always;
    add_header X-Frame-Options "DENY" always;
    add_header Referrer-Policy "no-referrer" always;
  '';

  signIn = import ./app-sign-in.nix { inherit lib; };
  appSignIn = config.lososInternal.appSignIn;
  # LosOS Forum (modules/forum.nix) asks the same question on every request.
  anyAppSignIn = appSignIn.repos || appSignIn.cloud || config.lososInternal.forum.live;

  # Ask LosOS Login about the request nginx is handling, as the /api/
  # question below does.
  # Every one of these asks is a subrequest of the request it is about, and
  # nginx holds that request's Content-Length to the asking location's
  # client_max_body_size (the server's 10m unless set) before anything else
  # runs there. The body never comes here, so no limit: with the server's,
  # anything over 10 MB (an ISO copied into LosOS Cloud, a video uploaded,
  # a push) failed the ask with 413, and the request itself with 500.
  askAboutRequest = ''
    client_max_body_size 0;
    proxy_pass_request_body off;
    proxy_set_header Content-Length "";
    proxy_set_header X-Original-Method $request_method;
    proxy_set_header X-Original-URL https://$host$request_uri;
    proxy_set_header X-Forwarded-For $remote_addr;
  '';

  # Who nginx says is calling, on every location that proxies to lososd.
  # Empty when LosOS Login was skipped (the spare key) or not asked (a public
  # route), and nginx sends no header for an empty value, so whatever the
  # client put in either header never reaches lososd.
  passPerson = ''
    proxy_set_header Remote-User $losos_user;
    proxy_set_header Remote-Groups $losos_groups;
    proxy_set_header X-Losos-As "";
  '';
  basicHttps = ''
    if ($losos_proto = http) {
      return 301 https://$host$request_uri;
    }
  '';
  askSignIn = ''
    auth_request /internal/losos-authz;
    auth_request_set $losos_user $upstream_http_remote_user;
    auth_request_set $losos_groups $upstream_http_remote_groups;
    ${passPerson}
  '';
  toLososd = ''
    ${lanOnly}
    ${toLososdAnywhere}
  '';
  toLososdAnywhere = ''
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header X-Losos-Via-Edge "";
    proxy_set_header X-Losos-Edge "";
    proxy_set_header Remote-User "";
    proxy_set_header Remote-Groups "";
    proxy_set_header X-Losos-As "";
    # The claim's first occ run outlives nginx's 60 s under emulation, and
    # a terminal call waits for its inner call (modules/containers.nix).
    proxy_read_timeout 600s;
    proxy_send_timeout 600s;
  '';
in
{
  # The credential store every secret here lives in.
  imports = [
    ./credentials.nix
    ./identity-credentials.nix
    ./login.nix
    ./login-import.nix
  ];

  config = lib.mkIf enabled {
    systemd.services.losos-identity-setup = {
      description = "Prepare sign-in: the people file's folder and lososd's client secret";
      wantedBy = [ "multi-user.target" ];
      # lososd too: it reads the client secret this unit may make again.
      before = [
        "losos-login.service"
        "lososd.service"
      ];
      after = [ "losos-credentials.service" ];
      wants = [ "losos-credentials.service" ];
      serviceConfig = {
        Type = "oneshot";
        UMask = "0077";
      };
      path = [ pkgs.coreutils ];
      script = ''
        install -d -m 0700 ${secretsDir}
        # lososd's client secret is a credential, the digest LosOS Login
        # checks it by a file beside the old secrets: the secret's SHA-256
        # in hex, which is enough for 32 random bytes. They are made
        # together, so the secret is never on a command line. Whenever the
        # sealed secret is missing or newer than the digest (the store made
        # or adopted it at boot), both are made again here and the secret is
        # sealed in place; lososd, ordered after this unit, reads the new one.
        # A digest an older build made (PBKDF2) is still read as it is.
        blob=/etc/credstore.encrypted/oidc-lososd
        if [ ! -s ${lososdDigest} ] || [ ! -s "$blob" ] || [ "$blob" -nt ${lososdDigest} ]; then
          secret=$(head -c 32 /dev/urandom | od -An -v -tx1 | tr -d ' \n')
          printf '%s' "$secret" \
            | systemd-creds --no-ask-password --with-key="$(cat /run/losos-credentials/key)" \
              --tpm2-pcrs= --name=oidc-lososd encrypt - "$blob.new"
          printf '%s' "$secret" | sha256sum | cut -d' ' -f1 | tr -d '\n' > ${lososdDigest}.tmp
          unset secret
          [ -s "$blob.new" ] && [ -s ${lososdDigest}.tmp ]
          chmod 0600 "$blob.new"
          mv -f "$blob.new" "$blob"
          mv -f ${lososdDigest}.tmp ${lososdDigest}
          if systemctl -q is-active lososd.service; then
            systemctl --no-block try-restart lososd.service losos-login.service
          fi
        fi
        # lososd writes the people file here; LosOS Login reads it.
        install -d -m 0750 -o root -g ${fileGroup} ${dir}
      '';
    };

    systemd.services.lososd.environment = {
      LOSOS_PEOPLE_FILE = peopleFile;
      LOSOS_PEOPLE_DOMAIN = config.lososInternal.mail.domain;
      LOSOS_PEOPLE_GROUP = fileGroup;
      # lososd believes `Remote-User` only when this is set, so a box
      # without this module ignores the header whoever sends it.
      LOSOS_IDENTITY = "losos-login";
      # LosOS Login's sessions and second factors, which lososd reads for
      # the account pages (backend/src/login.rs).
      LOSOS_LOGIN_STORE = "/var/lib/losos-login/sessions.sqlite3";
      # How lososd asks LosOS Login about a companion token.
      LOSOS_LOGIN_ADDR = "127.0.0.1:${toString port}";
      # Where the pages without JavaScript (backend/plugins/basic/) sign
      # people in: LosOS Login's own API, as its sign-in page would.
      LOSOS_LOGIN_URL = "http://127.0.0.1:${toString port}";
      LOSOS_OIDC_SECRET_FILE = "%d/oidc-lososd";
    } // lib.optionalAttrs cfg.rqlite.enable {
      LOSOS_LOGIN_RQLITE_URL = "http://127.0.0.1:${toString cfg.rqlite.httpPort}";
    };

    # The scheme the person's browser used. The edge ends TLS and sends the
    # request through the tunnel as http from 127.0.0.1 with
    # `X-Forwarded-Proto: https`, which is believed from there only. The
    # box's Tor and I2P addresses (modules/hidden-services.nix) arrive on
    # loopback listeners of their own, one behind nginx's own TLS and one
    # without, so for them the port decides and no header does.
    services.nginx.appendHttpConfig = ''
      map "$server_port|$remote_addr|$http_x_forwarded_proto" $losos_proto {
        "~^${toString hidden.tlsPort}\|" https;
        "~^${toString publicTls.frontPort}\|" https;
        "~^${toString hidden.plainPort}\|" http;
        "~^[0-9]+\|127\.0\.0\.1\|https$" https;
        default $scheme;
      }
      ${lib.optionalString anyAppSignIn appMaps}
    '';

    services.nginx.virtualHosts."losos-front".locations =
      lib.optionalAttrs anyAppSignIn {
        # Who is calling, for every request to LosOS Repos (modules/containers.nix,
        # `signInMaybe`). Never a refusal: a person LosOS Login does not know,
        # a client with credentials of its own and a LosOS Login that is down
        # all go on as nobody.
        "= /internal/losos-app-authz" = {
          proxyPass = "http://127.0.0.1:${toString port}/auth/api/authz/auth-request";
          extraConfig = ''
            internal;
            if ($http_authorization) {
              return 200;
            }
            proxy_intercept_errors on;
            # 400 is LosOS Login's answer for a name it keeps no session
            # cookie on (a request under a name it was not set up for):
            # nobody is signed in there either.
            error_page 400 401 403 500 502 503 504 = @losos-app-nobody;
            ${askAboutRequest}
          '';
        };
        "@losos-app-nobody".extraConfig = "return 200;";
        # Whose request to LosOS Cloud's share this is (backend/src/cloud_share.rs):
        # lososd checks a LosOS Login name and password in the Basic header
        # and names the person, or names nobody and the request goes on as it
        # came. Never a refusal, so app passwords and LosOS Cloud's own
        # accounts keep working, off the LAN and while lososd is down too.
        "= /internal/losos-cloud-share" = {
          proxyPass = "http://127.0.0.1:${toString apiPort}/internal/cloud-share";
          extraConfig = ''
            internal;
            if ($losos_lan = 0) {
              return 200;
            }
            # Not the body's place, as in askAboutRequest above.
            client_max_body_size 0;
            proxy_pass_request_body off;
            proxy_set_header Content-Length "";
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header Remote-User "";
            proxy_set_header Remote-Groups "";
            proxy_set_header X-Losos-As "";
            proxy_intercept_errors on;
            error_page 500 502 503 504 = @losos-app-nobody;
          '';
        };
        # The apps' sign-in pages (modules/containers.nix, `signInPage`), from
        # the LAN and through the tunnel alike: 2xx signs the person in, 401
        # sends them to LosOS Login, 403 (a rule holds them to their own
        # account) shows `held`. LosOS Login down is nginx's own 500, which
        # shows `waiting`. Neither app shows a sign-in page of its own.
        "= /internal/losos-app-sign-in" = {
          proxyPass = "http://127.0.0.1:${toString port}/auth/api/authz/auth-request";
          extraConfig = ''
            internal;
            ${askAboutRequest}
          '';
        };
        # Back to the app's sign-in page once they are signed in, which then
        # goes on as above. https, because LosOS Login's cookie is Secure.
        "@losos-app-sign-in".extraConfig =
          "return 302 https://$host/auth/?rd=https://$host$losos_app_back;";
        "@losos-app-held" = {
          root = signInPages;
          extraConfig = ''
            ${pageHeaders}
            rewrite ^ /held.html break;
          '';
        };
        "@losos-app-waiting" = {
          root = signInPages;
          extraConfig = ''
            ${pageHeaders}
            add_header Retry-After "5" always;
            rewrite ^ /waiting.html break;
          '';
        };
      }
      // {
        # The portal: sign-in page, its API and assets, from anywhere (see
        # the header). https only, because LosOS Login's cookie is Secure;
        # behind the edge the browser's https
        # arrives as `$losos_proto`.
        "/auth/" = {
          proxyPass = "http://127.0.0.1:${toString port}";
          recommendedProxySettings = false;
          extraConfig = ''
            if ($losos_proto = http) {
              return 301 https://$host$request_uri;
            }
            proxy_set_header Host $host;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header X-Forwarded-For $remote_addr;
            proxy_set_header X-Forwarded-Proto $losos_proto;
            proxy_set_header X-Forwarded-Host $host;
          '';
        };
        # Whether the portal answers yet, over http too: the admin pages ask
        # before they send anyone to sign in, and wait with a spinner while
        # LosOS Login starts (nginx answers 502 until it does).
        "= /auth/api/health" = {
          proxyPass = "http://127.0.0.1:${toString port}/auth/api/health";
        };
        # The question nginx asks before every /api/ request. A Bearer
        # header is the spare key, or a LosOS Login access token (the
        # companion, the terminal or a computer's backups) that lososd
        # asks LosOS Login about itself, so it skips this question and the
        # box stays reachable with the spare key when LosOS Login is down.
        #
        # Only a bearer that is *shaped* like one of those credentials
        # skips it: the spare key is 64 hex characters
        # (nix/tests/admin-ui.nix), a joined computer's token is
        # `losos_dir_<id>_<secret>` with both parts hex
        # (backend/src/directory.rs), a LosOS Login token starts with
        # `losos_at_` (`authelia_at_` for the last tokens of an older build,
        # backend/src/companion.rs). Anything else (a typo, garbage, a
        # header an attacker attaches to probe lososd) gets the ordinary
        # question, which refuses it, instead
        # of an automatic pass to lososd: lososd stays the judge of the
        # tokens that can actually be one, and no request reaches it
        # carrying a credential shape neither side knows.
        "= /internal/losos-authz" = {
          proxyPass = "http://127.0.0.1:${toString port}/auth/api/authz/auth-request";
          extraConfig = ''
            internal;
            if ($http_authorization ~* "^bearer ((losos|authelia)_at_[A-Za-z0-9._-]+|losos_dir_[0-9a-f]{8}_[0-9a-f]{40}|[0-9a-f]{64})$") {
              return 200;
            }
            # LosOS Login down (starting, restarting) is "not signed in", not a
            # 500: the admin pages then wait for LosOS Login with a spinner.
            proxy_intercept_errors on;
            error_page 500 502 503 504 = @losos-authz-down;
            ${askAboutRequest}
          '';
        };
        "@losos-authz-down".extraConfig = "return 401;";
        # The same question for the pages without JavaScript, whose spare
        # key is a cookie (modules/containers.nix turns it into the Bearer
        # header). The skip is on the spare key's own shape: the store
        # makes it 64 hex characters (nix/tests/admin-ui.nix, an adopted
        # older tokenFile is the same), so an arbitrary cookie value gets
        # the ordinary question instead of a pass to lososd. A 401
        # there is their own sign-in page.
        "= /internal/losos-basic-authz" = {
          proxyPass = "http://127.0.0.1:${toString port}/auth/api/authz/auth-request";
          extraConfig = ''
            internal;
            if ($cookie_losos_spare ~* "^[0-9a-f]{64}$") {
              return 200;
            }
            proxy_intercept_errors on;
            error_page 500 502 503 504 = @losos-authz-down;
            ${askAboutRequest}
          '';
        };
        "/basic/".extraConfig = ''
          ${basicHttps}
          auth_request /internal/losos-basic-authz;
          auth_request_set $losos_user $upstream_http_remote_user;
          auth_request_set $losos_groups $upstream_http_remote_groups;
          ${passPerson}
        '';
        "/api/".extraConfig = askSignIn;
        "= /api/vms/images".extraConfig = askSignIn;
        "= /api/market/llm/chat".extraConfig = askSignIn;
      }
      # LosOS Login's cookie is Secure, so the pages without JavaScript are
      # https too, the sign-in steps first.
      //
        lib.genAttrs
          (map (p: "= /basic/${p}") [
            "sign-in"
            "sign-in/code"
            "sign-in/key"
            "sign-out"
            "prefs"
            "counts.css"
          ])
          (_: {
            extraConfig = basicHttps;
          })
      # The public routes, past LosOS Login. Exact matches beat the /api/ prefix.
      // lib.genAttrs (map (p: "= ${p}") lanPublicPaths) (_: {
        proxyPass = "http://127.0.0.1:${toString apiPort}";
        extraConfig = toLososd;
      })
      # The check-ins of the computers this box manages, from anywhere
      # (devicePaths above). Their bodies are a few words of JSON.
      // lib.genAttrs (map (p: "= ${p}") devicePaths) (_: {
        proxyPass = "http://127.0.0.1:${toString apiPort}";
        extraConfig = ''
          ${toLososdAnywhere}
          client_max_body_size 4k;
        '';
      });
  };
}
