# What Docker's own plugin on an account's Docker may do
# (modules/docker/apparmor.nix, modules/docker/ports.nix): read the engine's
# socket and the kernel's list of listening ports, and talk to the gate.
# Everything not allowed here is refused, every capability among them.
abi <abi/5.0>,

profile @NAME@ flags=(attach_disconnected,mediate_deleted) {
  /losos-docker-ports mr,
  / r,

  # Where Docker finds the plugin, the engine, and the gate on the box. The
  # kernel names a socket by its place on the box, which rootlesskit moves under
  # /run/.ro<number>. The accounts' folders are closed to each other.
  /run/docker/plugins/ r,
  /run/docker/plugins/** rw,
  /docker.sock rw,
  /gate/gate.sock rw,
  /run/{,.ro*/}losos-docker/*/docker.sock rw,
  /run/{,.ro*/}losos-docker-ports/*/gate.sock rw,

  /proc/*/net/{tcp,tcp6,udp,udp6} r,
  /proc/*/{maps,cgroup} r,
  /proc/sys/vm/overcommit_memory r,
  /sys/kernel/mm/transparent_hugepage/hpage_pmd_size r,
  /dev/{null,zero,urandom} rw,

  network unix stream,
  unix,

  # Docker stops the plugin from outside.
  signal (receive) peer=unconfined,
  signal (send, receive) peer=@NAME@,
  ptrace (readby, tracedby) peer=unconfined,
}
