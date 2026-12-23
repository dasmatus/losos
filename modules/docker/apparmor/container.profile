# What a container on an account's Docker may do (modules/docker/apparmor.nix).
# Everything not allowed here is refused: mounting, user namespaces, changing
# profile, io_uring, and any capability or network family not listed.
abi <abi/5.0>,

profile @NAME@ flags=(attach_disconnected,mediate_deleted) {
  # The container's own files. It sees no others, and Unix permissions and
  # its user namespace still hold for these.
@FILES@

  # Docker's default set, which the container holds in its own user
  # namespace only.
  capability chown,
  capability dac_override,
  capability fowner,
  capability fsetid,
  capability kill,
  capability mknod,
  capability net_bind_service,
  capability net_raw,
  capability audit_write,
  capability setfcap,
  capability setgid,
  capability setpcap,
  capability setuid,
  capability sys_chroot,

  # The families a service needs. No packet sockets, so no sniffing of the
  # network it shares with the box's other containers.
  network inet,
  network inet6,
  network unix,
  network netlink raw,
  unix,
  mqueue,

  # Docker stops the container from outside; inside, processes see each other.
  signal (receive) peer=unconfined,
  signal (send, receive) peer=@NAME@,
  ptrace (read, trace, readby, tracedby) peer=@NAME@,
  ptrace (readby, tracedby) peer=unconfined,

  # The kernel's switches. A process may write its own entries (/proc/<pid>),
  # and nothing beside them.
  deny /proc/* w,
  deny /proc/[^1-9]*/** wklx,
  deny /proc/sysrq-trigger rwklx,
  deny /proc/{kcore,keys,key-users,kallsyms,kmsg,sched_debug,timer_list} rwklx,
  deny /sys/** wklx,
  deny /sys/firmware/{,**} rwklx,
  deny /sys/kernel/{debug,security,tracing}/{,**} rwklx,

  # Raw memory, the kernel log and whole disks.
  deny /dev/{mem,kmem,port,kmsg} rwklx,
  deny /dev/{sd,vd,nvme,mmcblk,dm-,loop,mapper/}* rwklx,

  # A container engine's socket is a way out of any container.
  deny /{,var/}run/{docker,containerd,podman}.sock rwklx,
  deny /{,var/}run/{docker,containerd,podman,losos-docker}/{,**} rwklx,
}
