# A unit test for modules/apps.nix's compose-to-quadlet generator, the
# one root runs for every installed `notshared` app and for the store's
# quadlets. No VM: the real generator and Podman's own quadlet, in dry-run
# mode, over fixtures. It proves:
#
#   1. a value with a line break, an image or platform that is not one, or
#      an ordering on something that is not a service is refused, and the
#      generator writes nothing;
#   2. quadlet converts the result: every key is one it knows;
#   3. a string command follows an array entrypoint's other words;
#   4. a command's words, the environment and the labels reach quadlet's
#      ExecStart= as single words, escaped (`\n`, `$$`, `%%`), so a quote
#      in a label cannot add a second, Traefik-routing label.
# nix/tests/app-unit-text.nix runs the same text in a container.
{ pkgs }:

let
  machine = pkgs.nixos {
    imports = [
      ../../modules/options.nix
      ../../modules/apps.nix
    ];
    users.users.notshared = {
      uid = 1000;
      isNormalUser = true;
      group = "notshared";
    };
    users.groups.notshared.gid = 1000;
  };
  generator = machine.config.lososInternal.apps.quadletGenerator;

  good = pkgs.writeText "good.json" (
    builtins.toJSON {
      image = "localhost/losos-hello:1";
      entrypoint = [
        "sh"
        "-c"
      ];
      command = [
        "echo \"$WORD\" %h\nexec sleep 1"
        "two words"
      ];
      environment.PEM = "line one\nline two";
      labels.note = ''v" "traefik.http.routers.evil.entrypoints=port-30001'';
      depends_on = [ "db" ];
      # What the shaping sets on every service: quadlet must take both.
      cap_drop = [ "ALL" ];
      security_opt = [ "no-new-privileges" ];
    }
  );

  # A string command after an array entrypoint's other words.
  mixed = pkgs.writeText "mixed.json" (
    builtins.toJSON {
      image = "alpine";
      entrypoint = [
        "sh"
        "-c"
      ];
      command = "echo ready";
    }
  );

  bad = {
    image.image = "alpine\n[Service]\nExecStartPre=+/bin/sh -c id";
    flags = {
      image = "alpine";
      platform = "linux/amd64 --privileged";
    };
    spaced.image = "alpine --privileged";
    workdir = {
      image = "alpine";
      working_dir = "/x\n[Service]";
    };
    command = {
      image = "alpine";
      command = "sleep 1\nExecStartPre=+/bin/sh";
    };
    order = {
      image = "alpine";
      depends_on = [ "x.service\nExecStartPre=+/bin/sh" ];
    };
  };
  badFiles = pkgs.lib.mapAttrsToList (n: v: pkgs.writeText "${n}.json" (builtins.toJSON v)) bad;
in

pkgs.runCommand "losos-app-quadlet-text"
  {
    nativeBuildInputs = [
      pkgs.jq
      pkgs.gnugrep
    ];
  }
  ''
    set -euo pipefail
    gen() {
      jq -r --arg appPrefix losos-app --arg release t --arg name web -f ${generator} "$1"
    }

    for f in ${toString badFiles}; do
      if said=$(gen "$f" 2>&1); then
        echo "not refused: $f"; echo "$said"; exit 1
      fi
      echo "refused $(basename "$f"): $said"
    done

    gen ${mixed} | grep -qxF 'Exec="-c" echo ready' || { gen ${mixed}; echo "the string command was dropped"; exit 1; }

    mkdir -p units
    gen ${good} > units/t-web.container
    cat units/t-web.container
    QUADLET_UNIT_DIRS=$PWD/units ${pkgs.podman}/libexec/podman/quadlet -dryrun > service 2>&1
    exec_start=$(grep '^ExecStart=' service)
    echo "$exec_start"
    want() {
      grep -qF -- "$1" <<< "$exec_start" || { echo "missing from ExecStart: $1"; exit 1; }
    }
    want '--entrypoint=sh'
    want '--security-opt=no-new-privileges --cap-drop all'
    want 'localhost/losos-hello:1 -c "echo\x20\"$$WORD\"\x20%%h\nexec\x20sleep\x201" "two\x20words"'
    want '--env "PEM=line\x20one\nline\x20two"'
    want '--label "note=v\"\x20\"traefik.http.routers.evil.entrypoints=port-30001"'
    if grep -q -- '--label traefik' <<< "$exec_start"; then
      echo "a quote split the label in two"; exit 1
    fi
    if grep -q '^ExecStartPre' service; then
      echo "the app's text made a line of its own"; exit 1
    fi
    touch "$out"
  ''
