# The Store's sources on a machine of their own (nix/tests/store-pages.nix):
# Docker Hub and GitHub by name, over TLS the box trusts. Two of them behave
# as they did on a real box: openai/plugins answers with a tree over two
# megabytes, and dasmatus/dots takes the request and hardly answers at all.
# Only a box from before the checked-in service list asks Docker Hub.
{ pkgs }:

let
  inherit (pkgs) lib;
  hosts = [
    "hub.docker.com"
    "api.github.com"
    "raw.githubusercontent.com"
    "www.mcphub.ai"
  ];

  tls = pkgs.runCommand "store-pages-tls" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=store sources" \
      -addext "subjectAltName=${lib.concatMapStringsSep "," (host: "DNS:${host}") hosts}" \
      -keyout $out/key.pem -out $out/cert.pem
  '';

  image = repo_name: pull_count: short_description: {
    inherit repo_name pull_count short_description;
    is_official = !lib.hasInfix "/" repo_name;
  };
  chart = name: image "bitnamicharts/${name}" 9000000 "Bitnami Helm chart for ${name}";
  searches = {
    postgres = [
      (image "postgres" 13416921702 "The PostgreSQL object-relational database system provides reliability and data integrity.")
      (image "cimg/postgres" 912430223 "")
    ];
    redis = [
      (image "mcp/redis" 201596 "Access to Redis database operations.")
      (image "redis" 12004652109 "Redis is the world's fastest data platform for caching, vector search, and NoSQL databases.")
    ];
    mariadb = [ (image "mariadb" 3323012143 "MariaDB Server is a high performing open source relational database, forked from MySQL.") ];
    nginx = [
      (image "nginx" 13753555081 "Official build of Nginx.")
      (image "nginx/nginx-prometheus-exporter" 500000000 "NGINX Prometheus Exporter for NGINX and NGINX Plus")
    ];
    jellyfin = [
      (image "jellyfin/jellyfin" 497595721 "The Free Software Media Browser")
      (image "jellyfin/jellyfin-vue" 1200000 "Jellyfin Vue is an alternative web frontend for Jellyfin.")
    ];
    navidrome = [ (image "deluan/navidrome" 70174886 "Official image for Navidrome Music Server") ];
    minio = [
      (chart "minio")
      (image "rook/minio" 666741 "Minio is a high performance distributed object storage server for cloud-native environments")
    ];
    syncthing = [
      (image "syncthing/syncthing" 157793164 "Open Source Continuous File Synchronization")
      (image "syncthing/relaysrv" 9000000 "The Syncthing relay server")
    ];
    grafana = [
      (image "mcp/grafana" 1337514 "MCP server for Grafana")
      (image "grafana/grafana" 5433167772 "The official Grafana docker container")
    ];
    prometheus = [
      (chart "prometheus")
      (image "prom/prometheus" 2069769737 "The Prometheus monitoring system and time series database.")
    ];
    home-assistant = [ (image "homeassistant/home-assistant" 815559576 "Open source home automation that puts local control and privacy first.") ];
    "home%20assistant" = [
      (image "homebrew/brew" 50000000 "The default Ubuntu Docker image containing the Homebrew open source package manager.")
      (image "linuxserver/homeassistant" 5590481 "")
    ];
    node-red = [ (image "nodered/node-red" 331939412 "Low-code programming for event-driven applications") ];
  };

  repositories = import ./skills.nix;
  pathOf = repo: name: (if repo == "openai/skills" then "skills/.curated" else "skills") + "/${name}/SKILL.md";
  tree = repo: skills: {
    name = "trees/${repo}.json";
    path = pkgs.writeText "tree.json" (
      builtins.toJSON {
        tree =
          lib.mapAttrsToList (name: _: { path = pathOf repo name; type = "blob"; }) skills
          ++ lib.optional (repo == "openai/plugins") {
            path = lib.concatStrings (lib.genList (_: "0123456789abcdef") (3 * 65536));
            type = "tree";
          };
      }
    );
  };
  files = repo: lib.mapAttrsToList (name: description: {
    name = "raw/${repo}/main/${pathOf repo name}";
    path = pkgs.writeText "SKILL.md" "---\nname: ${name}\ndescription: ${description}\n---\n\n# ${name}\n";
  });

  site = pkgs.linkFarm "store-pages-sources" (
    lib.mapAttrsToList (words: results: {
      name = "hub/${words}.json";
      path = pkgs.writeText "search.json" (builtins.toJSON { inherit results; });
    }) searches
    ++ lib.mapAttrsToList tree repositories
    ++ lib.concatLists (lib.mapAttrsToList files repositories)
  );

  host = locations: {
    onlySSL = true;
    sslCertificate = "${tls}/cert.pem";
    sslCertificateKey = "${tls}/key.pem";
    root = "${site}/none";
    inherit locations;
  };
in
{
  inherit hosts;
  certificate = "${tls}/cert.pem";

  machine = _: {
    networking.firewall.allowedTCPPorts = [ 443 ];
    services.nginx = {
      enable = true;
      virtualHosts = {
        "hub.docker.com" = host {
          "/v2/search/repositories/".extraConfig = ''
            root ${site}/hub;
            try_files /$arg_query.json =404;
          '';
        };
        "api.github.com" = host {
          "= /repos/dasmatus/dots/git/trees/main".extraConfig = ''
            alias ${site}/trees/dasmatus/dots.json;
            limit_rate 1;
          '';
          "~ ^/repos/(?<repo>[^/]+/[^/]+)/git/trees/main$".extraConfig = "alias ${site}/trees/$repo.json;";
        };
        "raw.githubusercontent.com" = host { "/".root = "${site}/raw"; };
        # The add-on directory older boxes ask; it answers 404 today.
        "www.mcphub.ai" = host { };
      };
    };
    virtualisation.vlans = [ 1 ];
  };
}
