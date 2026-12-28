# ../invariants.nix for LosOS Login's rqlite (modules/login-rqlite.nix):
# whether it asks for the password and a certificate it knows on a box alone
# and on one in the mesh, and keeps to loopback until it is told of others.
{
  lib,
  config,
  mesh,
}:
let
  asks = box: let
    start = box.systemd.services.losos-login-rqlite.serviceConfig.ExecStart;
    has = flag: lib.hasInfix " ${flag} " start;
  in
    lib.all has [
      "-http-addr 127.0.0.1:4001"
      "-auth /run/losos-login-rqlite/auth.json"
      "-http-cert /run/losos-login-rqlite/cert.pem"
      "-node-cert /run/losos-login-rqlite/cert.pem"
      "-node-ca-cert /run/losos-login-rqlite/trusted.pem"
      "-node-verify-client"
      "-node-verify-server-name losos-rqlite"
    ]
    && !(lib.hasInfix "-no-verify" start)
    && box.systemd.services.losos-login-rqlite.environment.ADDRESS == "127.0.0.1:4002"
    && !(lib.elem 4001 box.networking.firewall.allowedTCPPorts)
    && !(lib.elem 4002 box.networking.firewall.allowedTCPPorts);
in
lib.all asks [
  config
  mesh
]
