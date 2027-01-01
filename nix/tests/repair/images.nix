# The broken services' images: a web server that says on its log which
# setting it misses, and stops.
{ pkgs }:

let
  site = pkgs.writeTextDir "site/index.html" "<!doctype html><title>Notes</title><h1>Notes on this box</h1>";
  start = pkgs.writeShellScriptBin "start" ''
    if [ -z "$(eval echo "\$$1")" ]; then
      echo "error: $1 is not set, password is $NOTES_PASSWORD" >&2
      exit 1
    fi
    exec ${pkgs.busybox}/bin/httpd -f -p "''${PORT:-$2}" -h /site
  '';
  image =
    name: setting: port:
    pkgs.dockerTools.buildImage {
      inherit name;
      tag = "latest";
      copyToRoot = [
        pkgs.busybox
        start
        site
      ];
      config.Cmd = [ "/bin/start" setting (toString port) ];
    };
in
{
  notes = image "notes-site" "SITE_ROOT" 8091;
  money = image "ihatemoney/ihatemoney" "SQLALCHEMY_DATABASE_URI" 8000;
  wiki = image "pages/wiki-site" "PAGES_ROOT" 8092;
}
