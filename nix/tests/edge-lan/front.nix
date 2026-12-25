# The registrar's TLS front door for edge-lan.nix. A gateway signs its
# passport together with the TLS key its https:// address serves
# (edge/registrar/src/gateway/front.rs), so the edge needs one before a box
# can find it official. `edge` puts nginx in front of the registrar's API
# and advertises that address; `box` trusts the certificate's maker.
{ pkgs }:

let
  name = "edge.local";
  port = 8445;
  days = "3650";

  fixture =
    pkgs.runCommand "losos-edge-lan-front"
      {
        nativeBuildInputs = [ pkgs.openssl ];
      }
      ''
        mkdir -p $out
        openssl req -x509 -newkey rsa:2048 -nodes -days ${days} -subj "/CN=test CA" \
          -keyout $out/ca.key -out $out/ca.pem
        openssl req -newkey rsa:2048 -nodes -subj "/CN=${name}" \
          -keyout $out/tls.key -out tls.csr
        printf 'subjectAltName=DNS:${name}\n' > ext
        openssl x509 -req -in tls.csr -CA $out/ca.pem -CAkey $out/ca.key \
          -CAcreateserial -days ${days} -extfile ext -out $out/tls.pem
      '';
in
rec {
  url = "https://${name}:${toString port}";

  edge = {
    losos.edgeGateway.lan.url = url;
    services.nginx = {
      enable = true;
      virtualHosts.${name} = {
        listen = [
          {
            addr = "0.0.0.0";
            inherit port;
            ssl = true;
          }
        ];
        onlySSL = true;
        sslCertificate = "${fixture}/tls.pem";
        sslCertificateKey = "${fixture}/tls.key";
        locations."/".proxyPass = "http://127.0.0.1:8443";
      };
    };
    networking.firewall.allowedTCPPorts = [ port ];
  };

  box.security.pki.certificateFiles = [ "${fixture}/ca.pem" ];
}
