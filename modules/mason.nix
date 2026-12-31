# The language servers behind "Show hints" in LosOS Repos' diffs. The reader's
# browser runs them; the box keeps their packages (backend/plugins/mason, a
# port of Mason's registry) and hands them out here:
#
#   /language-servers/                 the page's own part: a frame and a worker
#                                      for each server (admin-ui/app/src/language-servers/)
#   /language-servers/kept/            the packages, and index.json with what is there
#
# Open to whoever may open the pages of LosOS Repos, an edge's visitors
# included: everything here is published software and says nothing of the
# owner. Only lososd, which is LAN-only, installs one.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  on =
    config.losos.repos.enable && config.losos.admin.enable && config.losos.backend.package != null;
  folder = "/var/lib/losos-mason";
  rust-analyzer = import ../nix/rust-analyzer-web { inherit pkgs; };

  # The frame is sandboxed without allow-same-origin, so a server it runs has
  # no sign-in, no storage and no origin. This takes the network away too: a
  # package someone tampered with could read the code it was given and send it
  # nowhere. The workers start from a `blob:` and get this policy with it.
  policy = lib.concatStringsSep "; " [
    "default-src 'none'"
    "script-src 'self' blob: 'wasm-unsafe-eval'"
    "worker-src blob:"
    "connect-src 'none'"
    "frame-ancestors 'self'"
    "base-uri 'none'"
    "form-action 'none'"
  ];
  # An add_header of a location replaces every one of its vhost's.
  headers = ''
    add_header Content-Security-Policy "${policy}" always;
    add_header X-Frame-Options SAMEORIGIN always;
    add_header X-Content-Type-Options nosniff always;
    add_header Referrer-Policy no-referrer always;
  '';
in
{
  config = lib.mkIf on {
    systemd.tmpfiles.rules = [ "d ${folder} 0755 root root - -" ];
    systemd.services.lososd.environment.LOSOS_RUST_ANALYZER_WEB = "${rust-analyzer}";

    services.nginx.virtualHosts."losos-front".locations = {
      "/language-servers/" = {
        tryFiles = "$uri =404";
        extraConfig = headers;
      };
      "/language-servers/kept/" = {
        alias = "${folder}/servers/";
        # A package has its version in its name.
        extraConfig = headers + "expires 1y;";
      };
      "= /language-servers/kept/index.json" = {
        alias = "${folder}/servers/index.json";
        extraConfig = headers + "expires -1;";
      };
    };
  };
}
