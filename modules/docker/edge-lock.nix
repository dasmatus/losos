# Shell for an edge's mesh Swarm, which locks at rest like a box's
# (lock.nix) but has no lososd to keep its key. modules/edge-mesh.nix runs
# both; each needs docker, coreutils and systemd-creds on the unit's path,
# DOCKER_HOST, and docker answering.
{ pkgs }:
let
  keepSecret = import ../credentials-keep.nix { inherit pkgs; };
  sealed = "/var/lib/losos-mesh/swarm-unlock-key.cred";
  creds = "systemd-creds --no-ask-password --name=swarm-unlock-key";
in
{
  # A daemon that came back locked gets the sealed key, and a moment to
  # find its Swarm again.
  unlock = ''
    if [ "$(docker info --format '{{.Swarm.LocalNodeState}}')" = locked ]; then
      ${creds} decrypt ${sealed} - | docker swarm unlock
      for _ in $(seq 60); do
        [ "$(docker info --format '{{.Swarm.LocalNodeState}}')" = active ] && break
        sleep 1
      done
      echo "unlocked the Swarm after a restart"
    fi
  '';

  # Docker makes the key when autolock goes on. Autolock stays on only when
  # the key is sealed: without it the Swarm would not outlive a restart.
  # Every minute's pass tries again, so a trial seal goes first: a chip that
  # refuses must not have the Swarm locked, however briefly, each time.
  lock = ''
    seal() {
      docker swarm unlock-key -q | ${creds} --tpm2-pcrs= encrypt - ${sealed}.new &&
        ${keepSecret} ${sealed}.new ${sealed}
    }
    install -d -m 0700 ${builtins.dirOf sealed}
    if [ "$(docker info --format '{{.Swarm.Cluster.Spec.EncryptionConfig.AutoLockManagers}}')" != true ]; then
      if ! echo trial | ${creds} --tpm2-pcrs= encrypt - - >/dev/null; then
        echo "nothing can be sealed here now; the Swarm stays unlocked" >&2
      elif docker swarm update --autolock=true >/dev/null && ! seal; then
        docker swarm update --autolock=false >/dev/null
        echo "the Swarm's unlock key could not be sealed; it stays unlocked" >&2
      fi
    elif [ ! -s ${sealed} ] && ! seal; then
      docker swarm update --autolock=false >/dev/null
      echo "the Swarm's unlock key is gone and could not be sealed again; it is unlocked now" >&2
    fi
  '';
}
