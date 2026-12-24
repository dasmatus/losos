# The apps nix/tests/apps-update.nix installs, and the one an older box left.
{ pkgs }:

let
  image = pkgs.dockerTools.buildLayeredImage {
    name = "localhost/losos-hello";
    tag = "1";
    contents = [ pkgs.busybox ];
  };
  # Another image under the same name and tag, as a moving tag gives.
  moved = pkgs.dockerTools.buildLayeredImage {
    name = "localhost/losos-hello";
    tag = "1";
    contents = [
      pkgs.busybox
      (pkgs.writeTextDir "moved" "")
    ];
  };
  meta = {
    port = 8095;
    images = [ "${image}" ];
  };
  # A page that answers with its version, a secret and a config beside it.
  board = version: secret: meta: extra: {
    release = "board";
    title = "Board";
    compose = builtins.toJSON {
      "x-losos" = meta;
      services = {
        web = {
          image = "localhost/losos-hello:1";
          command = [
            "sh"
            "-c"
            "cat /run/secrets/pw > /data/seen; cp /settings /data/settings; echo ${version} > /tmp/index.html; exec httpd -f -p ${toString meta.port} -h /tmp"
          ];
          tmpfs = "/tmp";
          ports = [ (toString meta.port) ];
          secrets = [ "pw" ];
          configs = [ "settings" ];
          volumes = [ "data:/data" ];
          healthcheck = {
            test = [
              "CMD"
              "wget"
              "-qO"
              "/dev/null"
              "http://127.0.0.1:${toString meta.port}/"
            ];
            interval = "5s";
            timeout = "20s";
            retries = 3;
            start_period = "60s";
          };
        }
        // extra;
        worker = {
          image = "localhost/losos-hello:1";
          environment.VERSION = version;
          command = [
            "sleep"
            "100000"
          ];
        };
      };
      volumes.data = { };
      secrets.pw.file = "./pw";
      configs.settings.file = "./settings";
    };
    files = {
      pw = secret;
      settings = "colour = blue\n";
    };
  };
  apps = {
    first = board "one" "swordfish" meta { };
    # Starts, and never passes its check, on another port and another image.
    sick = board "two" "swordfish" {
      port = 8096;
      images = [ "${moved}" ];
    } { command = [ "sleep" "100000" ]; };
    third = board "three" "hunter2" meta { };
    # Works that are done once they end well, one of them at the third try,
    # beside a service that is up only after the four minutes.
    once = {
      release = "once";
      title = "Once";
      compose = builtins.toJSON {
        "x-losos".images = [ "${image}" ];
        services = {
          first = {
            image = "localhost/losos-hello:1";
            command = [ "true" ];
            restart = "no";
          };
          third = {
            image = "localhost/losos-hello:1";
            command = [
              "sh"
              "-c"
              "echo try >> /data/tries; test $(wc -l < /data/tries) -ge 3"
            ];
            volumes = [ "tries:/data" ];
            restart = "on-failure";
          };
          slow = {
            image = "localhost/losos-hello:1";
            command = [
              "sh"
              "-c"
              "sleep 270; touch /tmp/up; exec sleep 100000"
            ];
            tmpfs = "/tmp";
            healthcheck = {
              test = "test -e /tmp/up";
              interval = "5s";
              timeout = "20s";
              start_period = "600s";
            };
          };
        };
        volumes.tries = { };
      };
      files = { };
    };
    # Ends well each time, and is started again each time.
    ends = {
      release = "ends";
      title = "Ends";
      compose = builtins.toJSON {
        "x-losos".images = [ "${image}" ];
        services.job = {
          image = "localhost/losos-hello:1";
          command = [ "true" ];
        };
      };
      files = { };
    };
  };
  bodies = pkgs.linkFarm "apps-update-bodies" (
    pkgs.lib.mapAttrsToList (name: app: {
      name = "${name}.json";
      path = pkgs.writeText "${name}.json" (builtins.toJSON app);
    }) apps
  );

  legacy = pkgs.writeText "compose.yaml" (
    builtins.toJSON {
      "x-losos" = meta // {
        port = 8094;
      };
      services.web = {
        image = "localhost/losos-hello:1";
        command = [
          "sh"
          "-c"
          "echo again >> /data/notes; exec httpd -f -p 8094 -h /data"
        ];
        ports = [ "8094" ];
        volumes = [ "data:/data" ];
      };
      volumes.data = { };
    }
  );
  record = pkgs.writeText "app.json" (
    builtins.toJSON {
      release = "legacy";
      kind = "compose";
      title = "Legacy";
      runAs = "notshared";
      phase = "running";
      message = null;
      frontPort = 30040;
      appPort = 8094;
      installedAt = 1;
      updatedAt = 1;
    }
  );
  old = pkgs.writeShellScript "old-app" ''
    set -eu
    app=/var/lib/losos/apps/legacy
    install -d -m 0700 /var/lib/losos/apps "$app" "$app/source" "$app/source/files"
    install -m 0600 ${record} "$app/app.json"
    install -m 0600 ${legacy} "$app/source/compose.yaml"
    install -d /var/lib/losos-podman/held/legacy /etc/containers/systemd/losos-apps/legacy
    echo '{}' > /var/lib/losos-podman/held/legacy/compose.json
    data=/home/notshared/data/apps/legacy/data
    install -d -o notshared -g notshared -m 0700 /home/notshared/data/apps \
      /home/notshared/data/apps/legacy "$data"
    echo kept > "$data/notes"
    chown notshared:notshared "$data/notes"
    chmod 0600 "$data/notes"
    install -m 0644 -o notshared -g notshared "$data/notes" "$data/open"
  '';
in
{
  inherit bodies old;
}
