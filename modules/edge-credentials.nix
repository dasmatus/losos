# Secrets sealed on the edge, from the `losos` terminal or GitHub Actions.
#
# The terminal (`losos edge secret set`, docs/edge-terminal.md) and
# `.github/workflows/edge-credentials.yml` (the Stripe key and webhook
# secrets only) both pipe a value into `losos-seal-credential` here, which
# checks its shape and seals it with `systemd-creds` (TPM2 where the edge has
# one, the host key otherwise). The plaintext travels in the sealed envelope or the
# SSH session and in this script's memory only: it is never written to disk
# on either side, and the blob is all `/var` ever holds.
#
# The deploy key is root's only because sealing with the host key and
# restarting the gate need root. `restrict,command=` pins it to this one
# script: no shell, no forwarding, no pty, and the only thing the workflow can
# choose is which entry of `losos.edgeGateway.credentials.secrets` to replace.
#
# The Stripe key's mode (test or live) is read off the key by the gate itself
# (edge/registrar/src/stripe_mode.rs); this script only reports it.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.edgeGateway;
  creds = cfg.credentials.secrets;

  # One `--list` line per credential: sealed or not, and when.
  listLine = name: c: ''
    if [ -f ${lib.escapeShellArg (toString c.sealed)} ]; then
      printf '%s\t1\t%s\n' ${lib.escapeShellArg name} "$(stat -c %Y ${lib.escapeShellArg (toString c.sealed)})"
    else
      printf '%s\t0\t\n' ${lib.escapeShellArg name}
    fi
  '';

  # One `case` arm per credential: where it goes, the shape every line must
  # have, and the units to restart.
  arm = name: c: ''
    ${lib.escapeShellArg name})
      sealed=${lib.escapeShellArg (toString c.sealed)}
      pattern=${lib.escapeShellArg c.pattern}
      units=(${lib.escapeShellArgs c.units})
      ;;
  '';

  seal = pkgs.writeShellApplication {
    name = "losos-seal-credential";
    runtimeInputs = [
      pkgs.coreutils
      config.systemd.package
    ];
    text = ''
      # The name comes from the SSH command line under the forced command, or
      # from the first argument when an operator runs this by hand or the
      # registrar's terminal route does (docs/edge-terminal.md).
      name=''${SSH_ORIGINAL_COMMAND:-''${1:-}}

      # `--list`: one `name<TAB>0|1<TAB>mtime` line per credential, for the
      # terminal's Secrets pane. Names and times only, never a blob.
      if [ "$name" = "--list" ]; then
      ${lib.concatStrings (lib.mapAttrsToList listLine creds)}
        exit 0
      fi

      case "$name" in
      ${lib.concatStrings (lib.mapAttrsToList arm creds)}
      *)
        echo "losos-seal-credential: unknown credential '$name'; known: ${lib.concatStringsSep " " (lib.attrNames creds)}" >&2
        exit 2
        ;;
      esac

      # 64 KiB is far more than any key; a larger stream is a mistake.
      secret=$(head -c 65537)
      if [ "''${#secret}" -gt 65536 ]; then
        echo "losos-seal-credential: $name is larger than 64 KiB; refused" >&2
        exit 1
      fi
      lines=0
      while IFS= read -r line; do
        [ -z "$line" ] && continue
        if ! [[ "$line" =~ ^($pattern)$ ]]; then
          echo "losos-seal-credential: $name is not shaped like one; nothing was sealed" >&2
          exit 1
        fi
        lines=$((lines + 1))
      done <<<"$secret"
      if [ "$lines" -eq 0 ]; then
        echo "losos-seal-credential: $name is empty; nothing was sealed" >&2
        exit 1
      fi

      case "$secret" in
      sk_test_* | rk_test_*) echo "$name: a test key (no real money moves)" ;;
      sk_live_* | rk_live_*) echo "$name: a live key (real payments)" ;;
      esac

      dir=$(dirname "$sealed")
      install -d -m 0700 "$dir"
      tmp=$(mktemp "$sealed.XXXXXX")
      trap 'rm -f "$tmp"' EXIT
      printf '%s' "$secret" | systemd-creds encrypt --name="$name" - "$tmp"
      chmod 0600 "$tmp"
      mv -f "$tmp" "$sealed"
      trap - EXIT
      echo "$name: sealed to $sealed"

      for unit in "''${units[@]}"; do
        if ! systemctl cat "$unit" >/dev/null 2>&1; then
          continue
        fi
        if [ "$unit" = "''${LOSOS_SEAL_DEFER:-}" ]; then
          # The caller is this unit: restarting it now would cut off the
          # answer. A timer outside its cgroup restarts it a moment later.
          systemd-run --quiet --collect --on-active=3s systemctl restart "$unit"
          echo "$name: restarting $unit in a few seconds"
        else
          systemctl restart "$unit"
          echo "$name: restarted $unit"
        fi
      done
    '';
  };
in
{
  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      {
        losos.edgeGateway.credentials.secrets = {
          stripe-secret-key = {
            sealed = lib.mkDefault cfg.market.stripeSecretKeySealed;
            # A secret or restricted key whose mode can be read off it. The
            # gate refuses any other, so sealing one would only stop it.
            pattern = lib.mkDefault "(sk|rk)_(test|live)_[A-Za-z0-9]+";
            units = [ "losos-stripe-gate.service" ];
          };
          stripe-webhook-secret = {
            sealed = lib.mkDefault cfg.market.webhookSecretSealed;
            pattern = lib.mkDefault "whsec_[A-Za-z0-9]+";
            units = [ "losos-stripe-gate.service" ];
          };
        }
        # The chain endpoints, one per USDC network, and the ENS one. The URL
        # is the secret: an API key sits in it. https only, no userinfo,
        # which is what the registrar will accept.
        // lib.mapAttrs' (
          name: n:
          lib.nameValuePair "usdc-rpc-${name}" {
            sealed = lib.mkDefault n.rpcUrlSealed;
            pattern = lib.mkDefault "https://[^[:space:]@]+";
            units = [ "losos-registrar.service" ];
          }
        ) cfg.market.usdc.networks
        # The escrow's releaser: a bare secp256k1 key, hex. The registrar
        # makes it and pipes it here (`losos edge escrow releaser --new`).
        // {
          usdc-releaser-key = {
            sealed = lib.mkDefault cfg.market.usdc.releaserKeySealed;
            pattern = lib.mkDefault "(0x)?[0-9a-fA-F]{64}";
            units = [ "losos-registrar.service" ];
          };
        }
        # The Binance partner's RSA key, PEM line by line, and its token.
        // lib.optionalAttrs cfg.market.usdc.binance.enable {
          binance-connect-key = {
            sealed = lib.mkDefault cfg.market.usdc.binance.keySealed;
            pattern = lib.mkDefault "-----(BEGIN|END) (RSA )?PRIVATE KEY-----|[A-Za-z0-9+/=]+";
            units = [ "losos-registrar.service" ];
          };
          binance-connect-token = {
            sealed = lib.mkDefault cfg.market.usdc.binance.tokenSealed;
            pattern = lib.mkDefault "[[:graph:]]+";
            units = [ "losos-registrar.service" ];
          };
        }
        // lib.optionalAttrs (cfg.market.usdc.ensRpcUrlSealed != null) {
          ens-rpc = {
            sealed = lib.mkDefault cfg.market.usdc.ensRpcUrlSealed;
            pattern = lib.mkDefault "https://[^[:space:]@]+";
            units = [ "losos-registrar.service" ];
          };
        };

        environment.systemPackages = [ seal ];
        losos.edgeGateway.credentials.sealPackage = seal;
      }
      (lib.mkIf (cfg.credentials.deployKey != null) {
        services.openssh.enable = true;
        users.users.root.openssh.authorizedKeys.keys = [
          ''restrict,command="${seal}/bin/losos-seal-credential" ${cfg.credentials.deployKey}''
        ];
      })
    ]
  );
}
