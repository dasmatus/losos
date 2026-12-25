# What holds T3 Code on an edge beside its empty root (server.nix says what
# for). NixOS's confinement turns on the private /dev, /tmp and users and the
# read-only kernel settings; they stand here too, so that none is lost with a
# default. The syscalls of a normal service are open, those for root's work
# are not. JavaScript makes code while it runs, so memory may be both.
{
  CapabilityBoundingSet = "";
  AmbientCapabilities = "";
  NoNewPrivileges = true;

  PrivateDevices = true;
  PrivateIPC = true;
  PrivateMounts = true;
  PrivatePIDs = true;
  PrivateTmp = true;
  PrivateUsers = true;
  ProtectClock = true;
  ProtectControlGroups = true;
  ProtectHostname = true;
  ProtectKernelLogs = true;
  ProtectKernelModules = true;
  ProtectKernelTunables = true;
  ProtectProc = "invisible";
  # On by default for a unit with a root of its own: the journal's sockets.
  BindLogSockets = false;

  RestrictAddressFamilies = [
    "AF_UNIX"
    "AF_INET"
    "AF_INET6"
    # To list its own network interfaces.
    "AF_NETLINK"
  ];
  RestrictNamespaces = true;
  RestrictRealtime = true;
  RestrictSUIDSGID = true;
  LockPersonality = true;
  KeyringMode = "private";
  RemoveIPC = true;
  LimitCORE = 0;
  UMask = "0077";

  SystemCallArchitectures = "native";
  SystemCallErrorNumber = "EPERM";
  SystemCallFilter = [
    "@system-service"
    "~@privileged"
    "~@keyring"
  ];

  # Only what fails before T3 speaks gets here (start.nix).
  StandardInput = "null";
  StandardOutput = "null";
  StandardError = "journal";
}
