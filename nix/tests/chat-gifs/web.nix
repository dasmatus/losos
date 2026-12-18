# The outside world of the GIF screenshot test (nix/tests/chat-gifs.nix):
# the browser's way to the box (a SOCKS proxy, as in the other screenshot
# tests), and stand-ins for GIPHY's API and picture hosts and for Tenor's
# embed page under their real names, so the chat page's own policy and
# cross-origin isolation are what decide whether they load. The box has no
# internet and no GIPHY key; stand-ins.py draws what they serve.
{ pkgs }:
let
  names = [
    "api.giphy.com"
    "media.giphy.com"
    "media1.giphy.com"
    "tenor.com"
  ];
  stands = pkgs.runCommand "chat-gifs-stand-ins" { nativeBuildInputs = [ (pkgs.python3.withPackages (ps: [ ps.pillow ])) ]; } ''
    mkdir -p $out
    python3 ${./stand-ins.py} $out ${pkgs.dejavu_fonts}/share/fonts/truetype/DejaVuSans-Bold.ttf
  '';
  # One self-signed certificate for every name; the browser takes any.
  tls = pkgs.runCommand "chat-gifs-tls" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir -p $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj /CN=stand-in \
      -addext "subjectAltName=${pkgs.lib.concatMapStringsSep "," (name: "DNS:${name}") names}" \
      -keyout $out/key.pem -out $out/cert.pem
  '';
  # What GIPHY's and Tenor's hosts send that the chat page depends on:
  # CORS for the API, and leave to be embedded in a cross-origin isolated
  # page for the pictures.
  shared = ''
    add_header Access-Control-Allow-Origin "*" always;
    add_header Cross-Origin-Resource-Policy "cross-origin" always;
  '';
  site = extra: {
    onlySSL = true;
    sslCertificate = "${tls}/cert.pem";
    sslCertificateKey = "${tls}/key.pem";
  } // extra;
in
{
  networking.extraHosts = ''
    192.168.1.1 mattbox.local
    127.0.0.1 ${pkgs.lib.concatStringsSep " " names}
  '';
  services.nginx = {
    enable = true;
    virtualHosts = {
      "api.giphy.com" = site {
        locations."= /v1/gifs/trending".extraConfig = ''
          ${shared}
          default_type application/json;
          alias ${stands}/trending.json;
        '';
        locations."= /v1/gifs/search".extraConfig = ''
          ${shared}
          default_type application/json;
          alias ${stands}/search.json;
        '';
      };
      "media.giphy.com" = site {
        serverAliases = [ "media1.giphy.com" ];
        root = stands;
        locations."/".extraConfig = shared;
      };
      "tenor.com" = site {
        root = stands;
        locations."~ ^/embed/[0-9]+$".extraConfig = ''
          default_type text/html;
          try_files /embed.html =404;
        '';
      };
    };
  };
  systemd.services.socks = {
    wantedBy = [ "multi-user.target" ];
    serviceConfig = {
      ExecStart = "${pkgs.microsocks}/bin/microsocks -i 0.0.0.0 -p 1080";
      DynamicUser = true;
    };
  };
  networking.firewall.allowedTCPPorts = [ 1080 ];
  virtualisation = {
    vlans = [ 1 ];
    forwardPorts = [
      {
        from = "host";
        host.port = 1080;
        guest.port = 1080;
      }
    ];
  };
}
