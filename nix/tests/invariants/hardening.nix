# ../invariants.nix for what modules/hardening/, boot.nix and disko.nix take
# from the hardening guides: true, or a throw that says what is lost.
{ lib, config, must }:

let
  has = path: wanted: lib.all (option: lib.elem option config.fileSystems.${path}.options) wanted;
  hidden = unit: (config.systemd.services.${unit}.serviceConfig.ProtectProc or "") == "invisible";
  units = [
    "losos-login"
    "losos-login-rqlite"
    "losos-forum"
    "losos-sheets"
    "losos-traefik"
  ];
  exposed = lib.filter (unit: config.systemd.services ? ${unit} && !hidden unit) units;
  prepended = toString (lib.toList config.boot.initrd.prepend);
in
assert must (lib.hasInfix "intel-ucode" prepended && lib.hasInfix "amd-ucode" prepended)
  "the initrd carries no Intel or no AMD microcode (${prepended}): the CPU mitigations then depend on the BIOS";
assert must (config.services.chrony.enable && config.services.chrony.enableNTS && !config.services.timesyncd.enable)
  "the clock is not set by chrony over NTS: anyone on the path can set it";
assert must (lib.hasInfix "nocerttimecheck 1" config.services.chrony.extraConfig)
  "chrony checks certificate dates before it knows the time: a box with a flat clock battery never gets the time back";
assert must (config.security.wrappers.newuidmap.enable && config.security.wrappers.newgidmap.enable)
  "newuidmap or newgidmap is off: rootless Docker and Podman cannot start";
assert must (!config.security.sudo.enable && !config.security.wrappers.su.enable)
  "sudo or su is setuid root on a box nobody logs in to";
assert must (has "/" [ "nosuid" "nodev" ] && has "/persist" [ "nosuid" "nodev" ])
  "/ or /persist is mounted without nosuid,nodev";
assert must (!(has "/persist" [ "noexec" ]))
  "/persist is noexec: /nix is on it, so the box cannot run anything";
assert must (has "/boot" [ "nosuid" "nodev" "noexec" ])
  "/boot is mounted without nosuid,nodev,noexec";
assert must (lib.hasInfix "nosuid,nodev,noexec /var" (toString (config.systemd.services.losos-var-noexec.serviceConfig.ExecStart or "")))
  "/var is not remounted nosuid,nodev,noexec: a file a service was made to write could be run";
assert must (exposed == [ ])
  "these services see every process on the box (no ProtectProc): ${toString exposed}";
assert must (config.security.apparmor.enable && config.security.apparmor.policies ? losos-container && config.security.apparmor.policies ? losos-container-vm)
  "AppArmor is off or has no container profile: containers run unconfined";
true
