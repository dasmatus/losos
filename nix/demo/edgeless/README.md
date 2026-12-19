# Edgeless mesh presenter demo

Run two complete edgeless LosOS appliances on one private LAN with one line
from the `v0.8.0` tag (put another `vX.Y.Z` release tag in its place to run a
different release; bootstrap only resolves tagged releases, never `main`):

```console
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/v0.8.0/nix/demo/edgeless/bootstrap.ts | bun run -
```

This is not a smaller appliance fixture and not just a command printer. It
builds and runs [`nix/tests/edgeless-mesh.nix`](../../tests/edgeless-mesh.nix),
the same `losos-edgeless-mesh` check used by the flake. The driver claims both
owners, discovers the boxes through real mDNS, transfers and accepts a file,
checks both key pins, rotates one identity, and proves that both handshake
directions refuse the changed key without moving the old pins.

The VMs need Linux on x86_64, Bun and Nix. KVM is strongly recommended: the
two full appliances have 4 GiB of memory each. Nix supplies QEMU and every
image. The demo stores its stage-two script, logs and credentials under
`~/.local/share/losos-edgeless-demo`; nothing else is installed outside the
Nix store.

## Presenting it

Add `--pause` to stop at each event until Enter. The prompt shows both browser
addresses and the credentials file:

```console
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/v0.8.0/nix/demo/edgeless/bootstrap.ts | bun run - --pause
```

In demo mode only, the driver forwards Box A's HTTPS port to
`https://127.0.0.1:18081/` and Box B's to `https://127.0.0.1:18082/`. The
certificates are the appliances' own self-signed certificates. `rec/credentials.txt`
contains the throwaway usernames, passwords and spare admin keys;
`rec/INSTRUCTIONS.md` explains what to open as the walk proceeds. The ordinary
flake check writes none of these files and opens no host ports.

`--host-mdns` additionally creates `vde-tap77` at `192.168.77.254/24`, which
the test driver attaches to vlan 77. Avahi or systemd-resolved on the host can
then discover `https://boxa.local/` and `https://boxb.local/`. This is the only
operation that needs root, through `sudo`, `doas` or `run0` (or the command in
`LOSOS_DEMO_SU`). It also needs host mDNS NSS integration. An existing tap is
never removed unless this demo created it. `stage2.ts host-mdns-off`, `down`
and `clean` remove a demo-owned tap.

Other stage-one options are `--dir DIR` and `--ref REF`. A GitHub ref must
name a tag (`github:dasmatus/losos/vX.Y.Z`); bare, branch and commit-SHA refs
are rejected, while local `.`, `/` and `path:` refs stay allowed. For
example, a local checkout can be used without changing the one-liner's
transport:

```console
curl -fsSL http://127.0.0.1:8000/bootstrap.ts | bun run - --write-only --ref path:/absolute/checkout --dir /tmp/edgeless-demo
```

`--write-only` performs the survey and flake metadata lookup but builds and
boots nothing. `LOSOS_DEMO_DIR`, `LOSOS_FLAKE`,
`LOSOS_DEMO_HOST_MDNS=1` and `LOSOS_NIX_ARGS` provide the corresponding
environment settings.

## Reusing stage two

Stage one resolves the newest tagged release (or accepts
`--ref github:dasmatus/losos/vX.Y.Z`) and writes that tag at the top of
`stage2.ts`; a local `path:` ref stays a local path. Run the generated file
directly afterwards:

```console
bun ~/.local/share/losos-edgeless-demo/stage2.ts build
bun ~/.local/share/losos-edgeless-demo/stage2.ts demo
bun ~/.local/share/losos-edgeless-demo/stage2.ts down
bun ~/.local/share/losos-edgeless-demo/stage2.ts clean
```

`build` builds only the real test driver. `demo`, like a bare invocation,
builds it and runs the complete walk. The NixOS test driver owns the VM
lifecycle and stops both machines after success or failure; this is not a
persistent VM service. `down` reports an active walk rather than pretending
to stop one in the background, and otherwise confirms that no VMs remain.

`clean` refuses to run during an active walk, removes only the generated
driver link, output, records, log, stage-two script and demo marker, and
removes the demo directory only if it is empty. Unknown files in `--dir` are
preserved.

For the non-presenter assertion-only check, run:

```console
nix build .#checks.x86_64-linux.losos-edgeless-mesh
```
