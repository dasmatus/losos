# The language of the box's own password rules (backend/password-rules-core)
# for the browser: the pages tick rules off with the code lososd decides with.
# nix/packages.nix imports this and hands it its own `labWasm`.
{ labWasm }:

rec {
  losos-password-rules-wasm = labWasm {
    pname = "losos-password-rules-wasm";
    package = "losos-password-rules-core";
    wasm = "losos_password_rules_core";
    features = [ "web" ];
  };

  # Copied to src/lib/password-rules/pkg (gitignored; `bun run rules` writes
  # it in a checkout) in preConfigure: the VM tests' UI without Diagrams
  # replaces preBuild, and Settings needs the rules there too.
  rulesPkg = ''
    mkdir -p src/lib/password-rules/pkg
    cp ${losos-password-rules-wasm}/* src/lib/password-rules/pkg/
    chmod -R u+w src/lib/password-rules/pkg
  '';
}
