# Not a VM: every location of the box's nginx that sends a header of its own
# also sends the security headers its server does (modules/nginx-headers.nix).
# nginx drops the server's whole set for such a location, and gixy only finds
# that when nginx.conf is built. Checked on the stock box, on one with the mesh,
# the edge and the hidden services on, and on one without LosOS Login.
{ lib, pkgs, self }:

let
  headers = import ../../modules/nginx-headers.nix;

  box = losos: (self.nixosConfigurations.install.extendModules {
    modules = [ { losos = lib.mapAttrsRecursive (_: lib.mkForce) losos; } ];
  }).config.services.nginx.virtualHosts;

  # The names of the headers `text` adds, comments left out.
  added = text: lib.concatMap (line:
    let name = builtins.match "[[:space:]]*add_header[[:space:]]+([^[:space:]]+).*" line; in
    lib.optional (name != null) (lib.toLower (lib.head name))
  ) (lib.splitString "\n" text);

  # The locations of `hosts` that drop a header, each with what it drops.
  dropped = hosts: lib.concatLists (
    lib.mapAttrsToList (host: server: lib.concatLists (
      lib.mapAttrsToList (path: location:
        let
          own = added location.extraConfig;
          lost = lib.subtractLists own (lib.intersectLists (added server.extraConfig) headers);
        in
        lib.optional (own != [ ] && lost != [ ])
          "${host} ${path}: ${lib.concatStringsSep ", " lost}"
      ) server.locations
    )) hosts
  );

  boxes = {
    stock = self.nixosConfigurations.install.config.services.nginx.virtualHosts;
    everything = box {
      sharingMyStorage = true;
      cluster.enable = true;
      cloud.mesh.enable = true;
      access.throughEdge = true;
      hidden.tor.enable = true;
      hidden.i2p.enable = true;
      superDuperSecureMessaging.enable = true;
      office.folder = "/srv/office";
      edgeGateway = {
        tunnel.enable = true;
        hostname = "box.example.org";
        tunnelEndpoint = "edge.example.org:2333";
        registrarUrl = "https://edge.example.org";
      };
    };
    withoutSignIn = box { identity.enable = false; };
  };

  # A page that sends only Cache-Control, to show that one is found.
  broken.front = {
    inherit (boxes.stock.losos-front) extraConfig;
    locations."/broken/".extraConfig = "add_header Cache-Control no-store always;";
  };
  must = ok: message: lib.assertMsg ok "nginx headers: ${message}";
in

assert must (lib.subtractLists (added boxes.stock.losos-front.extraConfig) headers == [ ])
  "the box's own pages no longer send every header of modules/nginx-headers.nix";
assert must (dropped broken == [ "front /broken/: ${lib.concatStringsSep ", " headers}" ])
  "a location that drops the security headers is not found";
assert lib.all (name:
  let lost = dropped boxes.${name}; in
  must (lost == [ ]) "on the ${name} box these locations drop security headers, so write them in each location's extraConfig: ${lib.concatStringsSep "; " lost}"
) (lib.attrNames boxes);

pkgs.runCommand "losos-nginx-headers" { } ''
  echo "every location sends the security headers" > $out
''
