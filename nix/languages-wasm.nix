# The languages people write on a box, for the browser. The pages tick
# password rules off with the code lososd decides with
# (backend/password-rules-core), and the code editors get their help from the
# code `losos lsp` links (backend/code-help-core, backend/settings-help-core,
# backend/formula-help-core). nix/packages.nix imports this and hands it its
# own `labWasm`.
{ labWasm }:

rec {
  losos-password-rules-wasm = labWasm {
    pname = "losos-password-rules-wasm";
    package = "losos-password-rules-core";
    wasm = "losos_password_rules_core";
    features = [ "web" ];
  };

  losos-code-help-wasm = labWasm {
    pname = "losos-code-help-wasm";
    package = "losos-code-help-core";
    wasm = "losos_code_help_core";
    features = [ "web" ];
  };

  losos-settings-help-wasm = labWasm {
    pname = "losos-settings-help-wasm";
    package = "losos-settings-help-core";
    wasm = "losos_settings_help_core";
    features = [ "web" ];
  };

  losos-formula-help-wasm = labWasm {
    pname = "losos-formula-help-wasm";
    package = "losos-formula-help-core";
    wasm = "losos_formula_help_core";
    features = [ "web" ];
  };

  # Copied to src/lib/*/pkg (gitignored; `bun run rules`, `code-help`,
  # `settings-help` and `formula-help` write them in a checkout) in preConfigure:
  # the VM tests' UI without Diagrams replaces preBuild, and the editors need
  # them there too.
  languagePkgs = ''
    mkdir -p src/lib/{password-rules,code-help,settings-help,formula-help}/pkg
    cp ${losos-password-rules-wasm}/* src/lib/password-rules/pkg/
    cp ${losos-code-help-wasm}/* src/lib/code-help/pkg/
    cp ${losos-settings-help-wasm}/* src/lib/settings-help/pkg/
    cp ${losos-formula-help-wasm}/* src/lib/formula-help/pkg/
    chmod -R u+w src/lib/{password-rules,code-help,settings-help,formula-help}/pkg
  '';
}
