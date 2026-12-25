# The `docker run` of one T3 Code machine (modules/t3code.nix), as the
# arguments after `docker`. The container is as confined as a rented
# machine's (edge/registrar/src/machines/service.rs), and the same image and
# uid put it behind the same firewall (modules/docker/fence.nix).
{
  config,
  userData,
  tools,
}:
{ name, number }:
let
  cfg = config.losos.t3code;
  internal = config.lososInternal.t3code;
  label = "losos.t3code=${toString number}";

  # What the runner reads (backend/machine-core/src/spec.rs). No port: nothing
  # reaches into the machine, it dials out to T3 Connect.
  machine = builtins.toJSON {
    inherit name;
    source.http = internal.image;
    cpus = cfg.cpu;
    memory_mib = cfg.memoryMiB;
    disk_gib = cfg.diskGiB;
    # Codex and OpenCode, on a disk of their own.
    tools = true;
    inherit (internal) emulate;
  };

  mounts = [
    "type=volume,src=${name},dst=/disk,volume-label=${label}"
    "type=tmpfs,dst=/run/machine,tmpfs-size=16777216,tmpfs-mode=1777"
    "type=bind,src=${userData},dst=/run/secrets/user-data,readonly"
    "type=bind,src=${tools},dst=/run/tools.img,readonly"
  ]
  ++ (if internal.emulate then [ ] else [ "type=bind,src=/dev/kvm,dst=/dev/kvm" ]);
in
[
  "run"
  # Only the box itself holds this image.
  "--pull=never"
  "--name=${name}"
  "--label=${label}"
  "--env=LOSOS_MACHINE=${machine}"
  "--network=host"
  "--read-only"
  "--security-opt=no-new-privileges"
  "--cap-drop=ALL"
  "--cap-add=CHOWN"
  "--cap-add=DAC_OVERRIDE"
  "--cap-add=KILL"
  "--cap-add=SETGID"
  "--cap-add=SETUID"
  "--pids-limit=256"
  # As `--cpus`, which refuses more processors than the box has.
  "--cpu-period=100000"
  "--cpu-quota=${toString (cfg.cpu * 100000)}"
  # Half a GiB for QEMU itself.
  "--memory=${toString (cfg.memoryMiB + 512)}m"
  "--log-driver=json-file"
  "--log-opt=max-size=1m"
  "--log-opt=max-file=2"
  # The unit's own stop command ends it. A signal passed on as well would
  # count as the second stop, which cuts the machine's power.
  "--sig-proxy=false"
]
++ map (mount: "--mount=${mount}") mounts
++ internal.extraRunArgs
++ [ "losos.local/machine:1" ]
