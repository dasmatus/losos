# A service of backend/store-core/data/services.json in nix/tests/store-docker.nix:
# an image under ConvertX's name, which writes down what the box gave it. The
# list says it keeps its data in /app/data and signs its sessions with a value
# made for this install.
{ pkgs }:

let
  name = "ghcr.io/c4illin/convertx";
  record = pkgs.writeText "svc-list.json" (
    builtins.toJSON {
      id = "svc-list";
      kind = "service";
      name = "ConvertX";
      source = "dockerhub";
      installRef = "${name}:latest";
      target = "box";
      runAs = "notshared";
      values.port = 13100;
    }
  );
in
{
  image = pkgs.dockerTools.buildImage {
    inherit name;
    tag = "latest";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sh"
      "-c"
      "echo $JWT_SECRET >> /app/data/seen; exec /bin/httpd -f -p $PORT -h /app/data"
    ];
  };
  script = builtins.replaceStrings [ "@record@" ] [ "${record}" ] (builtins.readFile ./listed.py);
}
