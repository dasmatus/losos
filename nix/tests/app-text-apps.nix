# The apps nix/tests/app-text.nix installs: one whose words hold quotes,
# `$`, `%`, backslashes and line breaks, three whose image, platform or
# command would break out of its value, and what the quoted app must read.
{ pkgs }:

let
  image = pkgs.dockerTools.buildLayeredImage {
    name = "localhost/losos-hello";
    tag = "1";
    contents = [ pkgs.busybox ];
  };

  # The words the app is started with, and what each must read inside.
  word = ''say "hi" \ $HOME %h'';
  pem = "line one\nline two";
  note = ''v" "traefik.http.routers.evil.entrypoints=port-30001'';
  script = ''
    printf '%s' "$WORD" > /data/word
    printf '%s|' "$@" > /data/args
    printf '%s' "$PEM" > /data/pem
    exec httpd -f -p 8098 -h /data
  '';

  app = release: services: {
    inherit release;
    compose = builtins.toJSON {
      "x-losos" = {
        port = 8098;
        images = [ "${image}" ];
      };
      inherit services;
      volumes.data = { };
    };
  };

  quoted = app "quoted" {
    web = {
      image = "localhost/losos-hello:1";
      entrypoint = [
        "sh"
        "-c"
      ];
      command = [
        script
        "x"
        "two words"
        ''a"q\b''
        "100% $HOME"
      ];
      environment = {
        WORD = word;
        PEM = pem;
      };
      labels.note = note;
      ports = [ "8098" ];
      volumes = [ "data:/data" ];
    };
  };

  # Each would be a line or a flag of its own where root writes the text.
  hostile = {
    image = {
      image = "localhost/losos-hello:1\n[Service]\nExecStartPre=+/bin/sh -c 'touch /pwned'";
    };
    platform = {
      image = "localhost/losos-hello:1";
      platform = "linux/amd64 --privileged --volume /:/host";
    };
    command = {
      image = "localhost/losos-hello:1";
      command = "sleep 1\n[Service]\nExecStartPre=+/bin/touch /pwned";
    };
  };

  bodies = pkgs.runCommand "app-unit-text-bodies" { } (
    ''
      mkdir -p $out
      cp ${pkgs.writeText "quoted.json" (builtins.toJSON quoted)} $out/quoted.json
    ''
    + pkgs.lib.concatStrings (
      pkgs.lib.mapAttrsToList (n: svc: ''
        cp ${
          pkgs.writeText "${n}.json" (builtins.toJSON (app "bad-${n}" { web = svc; }))
        } $out/bad-${n}.json
      '') hostile
    )
  );
  expected = pkgs.writeText "expected.json" (
    builtins.toJSON {
      inherit word pem note;
      args = "two words|a\"q\\b|100% $HOME|";
    }
  );
in
{
  inherit bodies expected;
}
