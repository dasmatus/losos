# What T3 Code on an edge reads and may not change (modules/edge-t3code/
# server.nix puts these in its view as /etc/t3code and /etc/losos).
#
#   policy     T3's own policy for administrators, which its settings page
#              and its settings file cannot undo. Each agent is the shim: the
#              path is fixed, so no setting can start another program in its
#              place. No provider is left that has no shim, no update and no
#              usage data. T3 does not start with a policy it does not
#              understand, so the build has T3 check it.
#   shim       what backend/t3-agent/src/shim/config.rs reads. Claude Code's
#              version is known only in the machines, so the shim asks one of
#              them. The folder is where T3 keeps the pictures and files a
#              person adds to a question.
#   settings   T3's settings for a first start. They are the person's to
#              change afterwards. OpenCode is off in T3 unless it says so.
{ pkgs, package, shim }:
let
  versions = import ../t3code/versions.nix;
  json = name: value: pkgs.writeText name (builtins.toJSON value);

  shims = pkgs.runCommand "losos-t3code-shims" { } ''
    mkdir -p $out/bin
    for agent in codex claude opencode; do
      ln -s ${shim}/bin/losos-t3-shim $out/bin/$agent
    done
  '';

  agent = program: {
    locked = true;
    binaryPath = "${shims}/bin/${program}";
  };

  # Its organization is who T3's pages name beside a locked setting.
  policy = json "losos-t3code-policy.json" {
    schemaVersion = 1;
    organization = "LosOS";
    limits = {
      telemetry = false;
      browserCookieImport = false;
      updates.mode = "off";
      providers = {
        allowedDrivers = [
          "codex"
          "claudeAgent"
          "opencode"
        ];
        instances = {
          codex = agent "codex";
          claudeAgent = agent "claude";
          opencode = agent "opencode";
        };
      };
    };
    settings = {
      enableProviderUpdateChecks = {
        value = false;
        locked = true;
      };
      autoUpdateProviders = {
        value = false;
        locked = true;
      };
      # There is no browser here for agents to use.
      enableAgentBrowserAccess = {
        value = false;
        locked = false;
      };
    };
  };
in
{
  inherit shims;

  policy = pkgs.runCommand "losos-t3code-policy" { } ''
    HOME=$TMPDIR ${package}/bin/t3 policy check ${policy}
    cp ${policy} $out
  '';

  shim = json "losos-t3code-shim.json" {
    door = "/run/losos-t3code/door.sock";
    versions = {
      codex = "codex-cli ${versions.codex}";
      inherit (versions) opencode;
    };
    folders = [ "/home/coder/.t3/userdata/attachments" ];
  };

  settings = json "losos-t3code-settings.json" { providers.opencode.enabled = true; };
}
