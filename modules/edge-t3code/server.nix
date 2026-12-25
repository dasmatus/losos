# T3 Code itself on an edge, with one server for all the listed boxes.
#
# T3 has a terminal and reads and writes files, so whoever is signed in has
# a shell as losos-t3code, and what an agent on a box wrote can run here too
# (a git hook, a setting of an agent's). The unit holds as if that user were
# out to harm the edge:
#
#   files      its root is empty but for the programs it is given, its home,
#              /run/losos-t3code and a few files of /etc. Nothing of the
#              registrar's, no other unit's socket and no store path beside
#              its own are in it, and all but the home and /tmp is read-only.
#   network    a namespace of its own (net.nix): the internet only.
#   processes  it sees its own alone, in user, process and IPC namespaces of
#              its own, with no capability, no set-uid program and no way
#              to make another namespace.
#
# The home is /home/coder, as in the boxes' machines: agents write whole
# paths into their transcripts. It is /var/lib/losos-t3code on the edge, and
# in the unit a real folder, not a link.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  gateway = config.losos.edgeGateway;
  t3code = config.lososInternal.edgeT3code;
  folder = "/run/losos-t3code";
  home = "/home/coder";

  files = import ./files.nix {
    inherit pkgs;
    inherit (t3code) package shim;
  };
  start = import ./start.nix {
    inherit pkgs;
    said = "${folder}/said";
    t3 = "${t3code.package}/bin/t3";
    inherit (files) settings;
  };
  certificates = config.environment.etc."ssl/certs/ca-certificates.crt".source;

  # The shims first: an agent's name on any other path would be a program
  # of the edge's.
  tools = [
    files.shims
    t3code.package
    pkgs.bashInteractive
    pkgs.coreutils
    pkgs.curl
    pkgs.diffutils
    pkgs.findutils
    pkgs.gawk
    pkgs.gh
    pkgs.gitMinimal
    pkgs.gnugrep
    pkgs.gnused
    pkgs.gnutar
    pkgs.gzip
    pkgs.less
    pkgs.openssh
    pkgs.procps
  ];

  etc = {
    "t3code/policy.json" = files.policy;
    "losos/t3code.json" = files.shim;
    "ssl/certs/ca-certificates.crt" = certificates;
    "resolv.conf" = pkgs.writeText "losos-t3code-resolv.conf" (
      lib.concatMapStrings (one: "nameserver ${one}\n") t3code.nameservers
    );
    "nsswitch.conf" = pkgs.writeText "losos-t3code-nsswitch.conf" ''
      passwd: files
      group: files
      hosts: files dns
    '';
    "hosts" = pkgs.writeText "losos-t3code-hosts" ''
      127.0.0.1 localhost
      ::1 localhost
    '';
  };
in
{
  config = lib.mkIf (gateway.enable && gateway.t3code.enable) {
    systemd.services.losos-t3code = {
      description = "T3 Code for the boxes of this edge";
      wantedBy = [ "multi-user.target" ];
      wants = [
        "network-online.target"
        "losos-registrar.service"
      ];
      after = [
        "network-online.target"
        "losos-registrar.service"
        "losos-t3code-net.service"
        "losos-t3code-status.service"
      ];
      # Never without its network: the unit would not start in the edge's
      # own, but a namespace that went away must take T3 with it.
      bindsTo = [ "losos-t3code-net.service" ];
      requires = [ "losos-t3code-status.service" ];
      # A T3 that ends ten times in an hour stays down and says so.
      startLimitIntervalSec = 3600;
      startLimitBurst = 10;
      unitConfig.OnFailure = "losos-t3code-failed.service";

      # NixOS makes the empty root and binds the closure of `packages`.
      confinement = {
        enable = true;
        binSh = "${pkgs.bash}/bin/sh";
        packages = tools ++ [ pkgs.cloudflared ] ++ lib.attrValues etc;
      };
      path = tools;
      environment = {
        HOME = home;
        SHELL = "${pkgs.bashInteractive}/bin/bash";
        LANG = "C.UTF-8";
        SSL_CERT_FILE = "/etc/ssl/certs/ca-certificates.crt";
        # The tunnel of T3 Connect. T3 would download one otherwise.
        T3CODE_CLOUDFLARED_PATH = "${pkgs.cloudflared}/bin/cloudflared";
        T3CODE_TELEMETRY_ENABLED = "false";
        # An agent on a box can write a hook into a project. Nothing here
        # needs to run it: the box has the project's tools.
        GIT_CONFIG_COUNT = "2";
        GIT_CONFIG_KEY_0 = "core.hooksPath";
        GIT_CONFIG_VALUE_0 = "/dev/null";
        GIT_CONFIG_KEY_1 = "core.fsmonitor";
        GIT_CONFIG_VALUE_1 = "false";
      };
      serviceConfig = import ./sandbox.nix // {
        Type = "exec";
        ExecStart = start.run;
        ExecStopPost = start.ended;
        User = "losos-t3code";
        Group = "losos-t3code";
        WorkingDirectory = home;
        StateDirectory = "losos-t3code";
        StateDirectoryMode = "0700";
        BindPaths = [ "/var/lib/losos-t3code:${home}" ];
        BindReadOnlyPaths = [
          folder
          "/etc/passwd"
          "/etc/group"
          "${pkgs.coreutils}/bin/coreutils:/usr/bin/env"
        ]
        ++ lib.mapAttrsToList (name: source: "${source}:/etc/${name}") etc;
        NetworkNamespacePath = "/run/netns/losos-t3code";

        Restart = "on-failure";
        # Without it OnFailure would run before every new start.
        RestartMode = "direct";
        RestartSec = 15;
        # start.nix passes the signal on, and T3 gets time to save.
        KillMode = "mixed";
        TimeoutStopSec = 30;

        # T3 takes about 350 MiB when nobody uses it. An agent's own work
        # is on the boxes. What is too much takes one process along, not T3.
        MemoryHigh = "1G";
        MemoryMax = "1536M";
        TasksMax = 512;
        CPUWeight = 50;
        IOWeight = 50;
        OOMPolicy = "continue";
      };
    };

    # The last start failed for good.
    systemd.services.losos-t3code-failed = {
      description = "Say that T3 Code stays down";
      requires = [ "losos-t3code-status.service" ];
      after = [ "losos-t3code-status.service" ];
      serviceConfig.Type = "oneshot";
      script = "printf '\\nlosos-t3code: failed\\n' 1<>${folder}/said";
    };
  };
}
