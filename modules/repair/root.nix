# The whole file system of OpenCode's container (modules/repair.nix): the
# program, the C library it needs, the certificates and its settings. No
# shell, no other program, and nothing of the box.
#
# OpenCode comes as its makers build it, the build for processors without
# AVX2, since a box can be an old mini PC. To move it to a newer release,
# change the version (modules/t3code/versions.nix, T3 Code reads it too)
# and the hash (`nix store prefetch-file <url>`).
{
  pkgs,
  lib,
  authority ? null,
}:
let
  version = (import ../t3code/versions.nix).opencode;
  name = "opencode-linux-x64-baseline";
  opencode = pkgs.fetchurl {
    url = "https://registry.npmjs.org/${name}/-/${name}-${version}.tgz";
    hash = "sha256-mUk8G5bRAvql44B8Xy4g9/HfwuWRXwwDw3ZjrcMIpb4=";
  };

  config = pkgs.writeText "opencode.json" (
    builtins.toJSON (
      {
        "$schema" = "https://opencode.ai/config.json";
        autoupdate = false;
        share = "disabled";
        # It reads the web and does nothing else. The rules check again what
        # it used (backend/repair-core/src/events.rs).
        permission = {
          "*" = "deny";
          webfetch = "allow";
          websearch = "allow";
        };
        plugin = [ "file:///etc/opencode/limit.ts" ];
        agent.title.disable = true;
        agent.build.steps = 12;
      }
    )
  );
in
pkgs.runCommand "losos-repair-root" { } ''
  mkdir -p $out/{bin,lib64,proc,sys,dev,tmp,run,home} $out/etc/{opencode,ssl,config/opencode}
  tar -xzf ${opencode} -C $out/bin --strip-components=2 package/bin/opencode
  for lib in ld-linux-x86-64.so.2 libc.so.6 libm.so.6 libdl.so.2 libpthread.so.0 \
    libresolv.so.2 libnss_dns.so.2 libnss_files.so.2; do
    install -m 0755 "$(readlink -f ${pkgs.glibc}/lib/$lib)" "$out/lib64/$lib"
  done
  cp ${config} $out/etc/opencode/opencode.json
  cp ${./limit.ts} $out/etc/opencode/limit.ts
  cat ${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt ${lib.optionalString (authority != null) authority} \
    > $out/etc/ssl/ca.crt
  echo "nameserver 127.0.0.53" > $out/etc/resolv.conf
  echo "hosts: files dns" > $out/etc/nsswitch.conf
  echo "127.0.0.1 localhost" > $out/etc/hosts
  echo "repair:x:${toString (import ./uid.nix)}:${toString (import ./uid.nix)}::/home:/none" > $out/etc/passwd
  # It makes this one itself where it is missing, and ends where it cannot.
  touch $out/etc/config/opencode/.gitignore
  touch $out/etc/{hostname,mtab,group}
  # Podman puts files over these, and cannot make them here.
  touch $out/run/.containerenv
''
