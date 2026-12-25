# How a program on the box opens LosOS Login's rqlite (login-rqlite.nix): the
# address, the file with the password and the one certificate to trust. A
# unit that uses it is listed under the credential `rqlite-password`
# (identity-credentials.nix).
#
# rqlite: losos.identity.rqlite. credentials: the unit's credential
# directory, "%d" in a unit file.
{ rqlite, credentials }:
rec {
  url = "https://127.0.0.1:${toString rqlite.httpPort}";
  passwordFile = "${credentials}/rqlite-password";
  # Made by login-rqlite.sh at every start.
  certificate = "/run/losos-login-rqlite/cert.pem";
  flags = "--rqlite ${url} --rqlite-password-file ${passwordFile} --rqlite-cert ${certificate}";
}
