"""Does each computer find the box on its own network, and open its files?

CI's discovery jobs (.github/workflows/ci.yml) run this on a Linux, a
macOS and a Windows runner. It boots the test box (nix/tests/discovery/box.nix)
in QEMU on a link shared with the runner, claims it as its owner, and then
asks the runner's own operating system, with the tools a person's computer
uses:

  found       the box is listed: Bonjour or Avahi browse `_smb._tcp`, and on
              Windows File Explorer's Network view (WS-Discovery)
  SMB         the owner's share mounts with their LosOS name and password; a
              file written there is read back, and shows up in LosOS Cloud
  WebDAV      LosOS Cloud's WebDAV address mounts (or, where the runner has
              no WebDAV client, answers PROPFIND, PUT and GET); a file
              written there is read back over SMB
  off         with the share switched off, the SMB entry and port are gone
              and Bonjour and Avahi list LosOS Cloud's `_webdavs._tcp` entry
              in its place, which still opens

Every step prints what it saw; the first that fails ends the run non-zero.
A boot whose guest never starts is booted again before the run gives up.

    python3 check.py --os linux|macos|windows --box DIR --netdev ARGS [--kvm]
"""

import argparse
import base64
import errno
import json
import os
import platform
import re
import shutil
import socket
import ssl
import subprocess
import sys
import tempfile
import time
import urllib.parse
import urllib.request
from pathlib import Path

HOST = "mattbox"
LOCAL = f"{HOST}.local"
BOX_IP = "192.168.77.2"
OWNER = "matus"
PASSWORD = "Correct-Horse-Battery-9"
SERIAL_PORT = 4555
WORK = Path(tempfile.mkdtemp(prefix="losos-discovery-"))


class NoDavClient(Exception):
    """The computer has no WebDAV file system to mount the address with."""


class BootTimeout(Exception):
    """The box did not come up far enough to answer on its serial port."""


# A boot that comes up takes a few minutes under TCG and seconds under KVM.
# One that has not answered in a quarter of an hour is not slow, it never
# started: on the macOS runner QEMU has stayed alive with the console open and
# the guest silent for the whole half hour it was given. Boot it again rather
# than spend the lane on it.
BOOT_ATTEMPTS = 3
BOOT_TIMEOUT = 900


def say(msg):
    print(f"[{time.strftime('%H:%M:%S')}] {msg}", flush=True)


def run(cmd, check=True, timeout=300, quiet=False, **kw):
    shell = isinstance(cmd, str)
    if not quiet:
        say(f"$ {cmd if shell else ' '.join(cmd)}")
    p = subprocess.run(cmd, shell=shell, capture_output=True, text=True, timeout=timeout, **kw)
    out = (p.stdout or "") + (p.stderr or "")
    if not quiet and out.strip():
        print(out.rstrip(), flush=True)
    if check and p.returncode != 0:
        if quiet:
            # The command carries the password; what it printed does not.
            raise SystemExit(f"failed ({p.returncode}): {out.strip() or 'no output'}")
        raise SystemExit(f"failed ({p.returncode}): {cmd}")
    return p.returncode, out


def until(what, fn, timeout=600, every=5):
    """Calls fn until it returns something truthy; fails after timeout."""
    end = time.time() + timeout
    last = None
    while time.time() < end:
        try:
            got = fn()
            if got:
                say(f"ok: {what}")
                return got
        except Exception as e:  # noqa: BLE001 - every attempt may fail until it does not
            last = e
        time.sleep(every)
    raise SystemExit(f"timed out: {what} (last error: {last})")


class Serial:
    """The box's root shell on its serial port, for what no client can do."""

    def __init__(self):
        self.sock = until(
            "serial console",
            lambda: socket.create_connection(("127.0.0.1", SERIAL_PORT), timeout=5),
            timeout=120,
            every=2,
        )
        self.sock.settimeout(2)
        self.buf = b""

    def read(self):
        try:
            chunk = self.sock.recv(65536)
        except socket.timeout:
            return b""
        except OSError as e:
            raise BootTimeout(f"the box's serial port closed: {e}") from e
        if not chunk:
            # QEMU closed the console (it exited); nothing more will arrive.
            raise BootTimeout("the box's serial port closed: QEMU is gone")
        self.buf += chunk
        return chunk

    def sh(self, cmd, timeout=600):
        """Runs cmd as root on the box and returns its output."""
        tag = f"M{int(time.time() * 1000)}"
        line = f"echo {tag}B; ( {cmd} ) 2>&1 | base64 -w0; echo; echo {tag}E $?\n"
        self.buf = b""
        self.sock.sendall(line.encode())
        end = time.time() + timeout
        pat = re.compile(rf"{tag}B\r?\n([A-Za-z0-9+/=\r\n]*)\r?\n{tag}E (\d+)".encode())
        while time.time() < end:
            try:
                self.read()
            except BootTimeout as e:
                raise SystemExit(f"lost the box while running {cmd!r}: {e}") from e
            m = pat.search(self.buf)
            if m:
                return base64.b64decode(m.group(1).replace(b"\r", b"").replace(b"\n", b"")).decode(errors="replace")
        raise SystemExit(f"timed out on the box: {cmd}")

    def wait_shell(self, timeout=BOOT_TIMEOUT):
        end = time.time() + timeout
        while True:
            try:
                self.sock.sendall(b"\n")
            except OSError as e:
                raise BootTimeout(f"the box's serial port is gone: {e}") from e
            time.sleep(2)
            self.read()
            if b"root@" in self.buf:
                say("ok: root shell on the box's serial port")
                return
            if time.time() >= end:
                # Where the boot stopped is the one thing a red leg needs and
                # the runner's own log does not carry: the console is a TCP
                # port, not QEMU's stderr.
                console = self.buf.decode(errors="replace").strip()
                raise BootTimeout(
                    f"no root shell on the box's serial port after {timeout} s; "
                    + (f"the console last said:\n{console[-2000:]}" if console else "the console said nothing")
                )


def boot(args, attempt=1):
    box = Path(args.box)
    cmdline = (box / "cmdline").read_text().strip()
    accel = "kvm" if args.kvm else "tcg,thread=multi"
    cmd = [
        args.qemu,
        "-machine", "q35",
        "-accel", accel,
        "-cpu", "host" if args.kvm else "max",
        "-smp", str(args.cpus),
        "-m", "4096",
        "-kernel", str(box / "bzImage"),
        "-initrd", str(box / "initrd"),
        "-append", cmdline,
        "-display", "none",
        "-serial", f"tcp:127.0.0.1:{SERIAL_PORT},server=on,wait=off",
        "-netdev", args.netdev,
        "-device", "virtio-net-pci,netdev=lan,mac=52:54:00:77:00:02",
    ]
    if args.sudo:
        cmd = ["sudo"] + cmd
    say(f"booting the box (boot {attempt}): " + " ".join(cmd))
    # Appended: the artifact keeps every boot's errors, not just the last's.
    log = open(WORK / "qemu.log", "a")
    if attempt > 1:
        log.write(f"\n--- boot {attempt} ---\n")
        log.flush()
    return subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT)


def stop(qemu):
    qemu.terminate()
    try:
        qemu.wait(timeout=30)
    except subprocess.TimeoutExpired:
        qemu.kill()
        qemu.wait()


def boot_until_shell(args, client, attempts=BOOT_ATTEMPTS, timeout=BOOT_TIMEOUT):
    """Boots the box and hands back (QEMU, Shell) once its root shell answers.

    A boot that never starts costs a boot, not the lane: QEMU has been left
    alive with the console open and the guest silent, on a runner whose
    virtualisation was not going to come up that time, while the next boot was
    fine. The console's tail goes in the reason, so a run that gives up says
    where the box stopped.
    """
    problem = None
    for attempt in range(1, attempts + 1):
        if attempt > 1:
            # The console's port is the previous boot's; let it go first.
            time.sleep(5)
        qemu = boot(args, attempt)
        serial = None
        try:
            def link_and_alive():
                code = qemu.poll()
                if code is not None:
                    log = (WORK / "qemu.log").read_text()[-2000:]
                    raise SystemExit(
                        f"QEMU exited {code} before the link came up"
                        + (f":\n{log}" if log.strip() else " (qemu.log empty)")
                    )
                return client.link_up()

            until("the link to the box is up", link_and_alive, timeout=300)
            serial = Serial()
            serial.wait_shell(timeout=timeout)
            return qemu, serial
        except (BootTimeout, SystemExit) as e:
            problem = e
            say(f"the box did not come up on boot {attempt} of {attempts}: {e}")
            if serial is not None:
                serial.sock.close()
            stop(qemu)
    raise SystemExit(f"the box's root shell never answered in {attempts} boots: {problem}")


def https_ctx(ca):
    ctx = ssl.create_default_context(cafile=str(ca))
    # Python 3.13 checks RFC 5280 to the letter by default; the box's
    # certificate is its own issuer, which browsers and the three systems
    # accept once trusted.
    ctx.verify_flags &= ~getattr(ssl, "VERIFY_X509_STRICT", 0)
    return ctx


def http(method, url, ca, body=None, auth=None, headers=None):
    h = dict(headers or {})
    data = None
    if body is not None:
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        h.setdefault("Content-Type", "application/json")
    if auth:
        h["Authorization"] = "Basic " + base64.b64encode(f"{auth[0]}:{auth[1]}".encode()).decode()
    req = urllib.request.Request(url, data=data, method=method, headers=h)
    try:
        with urllib.request.urlopen(req, context=https_ctx(ca), timeout=60) as r:
            return r.status, r.read()
    except urllib.error.HTTPError as e:
        return e.code, e.read()


# --- the three operating systems -------------------------------------------


class Linux:
    def link_up(self):
        return True

    def dav_client(self):
        return True

    smb_mount = Path("/mnt/losos-smb")
    dav_mount = Path("/mnt/losos-dav")

    def trust(self, ca):
        self.ca = ca
        run(f"sudo cp {ca} /usr/local/share/ca-certificates/losos-box.crt && sudo update-ca-certificates")

    def resolve(self):
        _, out = run(f"getent hosts {LOCAL}", check=False)
        return BOX_IP in out

    def browse(self, kind):
        _, out = run(f"avahi-browse -prt {kind}", check=False, timeout=60)
        return [l for l in out.splitlines() if l.startswith("=") and "IPv4" in l]

    def found(self):
        smb = [l for l in self.browse("_smb._tcp") if f";{HOST};" in l]
        dav = [l for l in self.browse("_webdavs._tcp") if HOST in l]
        say(f"Avahi: {len(smb)} SMB entry, {len(dav)} WebDAV entry for {HOST}")
        # wsdd's discovery client sends the probe File Explorer sends.
        env = os.environ.copy()
        env["XDG_RUNTIME_DIR"] = env.get("XDG_RUNTIME_DIR") or str(WORK)
        _, wsd = run(
            'socket="$XDG_RUNTIME_DIR/wsdd.sock"; rm -f "$socket"; '
            'timeout 20 wsdd --discovery --no-host --listen "$socket" & sleep 12;'
            ' echo list | socat -t 5 - UNIX-CONNECT:"$socket"; wait',
            check=False,
            timeout=60,
            env=env,
        )
        return len(smb) == 1 and not dav and HOST in wsd.lower()

    def off(self):
        smb = [l for l in self.browse("_smb._tcp") if f";{HOST};" in l]
        dav = [l for l in self.browse("_webdavs._tcp") if HOST in l]
        say(f"Avahi: {len(smb)} SMB entry, {len(dav)} WebDAV entry for {HOST}")
        return not smb and len(dav) == 1

    def mount_smb(self):
        run(f"sudo mkdir -p {self.smb_mount}")
        run(
            f"sudo mount -t cifs //{LOCAL}/{OWNER} {self.smb_mount}"
            f" -o username={OWNER},password={PASSWORD},vers=3.1.1,seal,uid=$(id -u),gid=$(id -g)"
        )
        return self.smb_mount

    def unmount_smb(self):
        run(f"sudo umount {self.smb_mount}", check=False)

    def mount_dav(self, url):
        run(f"sudo mkdir -p {self.dav_mount}")
        secrets = WORK / "davfs-secrets"
        secrets.write_text(f"{url} {OWNER} {PASSWORD}\n")
        # davfs2 refuses `secrets` in the system davfs2.conf ("unknown
        # option"); a mount run as root reads /etc/davfs2/secrets instead.
        run(f"sudo install -o root -g root -m 600 {secrets} /etc/davfs2/secrets")
        # mount.davfs reads the certificate after it drops to its own user,
        # which cannot enter this run's 700 work folder.
        cert = "/etc/davfs2/certs/losos-box.pem"
        run(f"sudo install -D -o root -g root -m 644 {self.ca} {cert}")
        run(
            "printf 'use_locks 0\\ntrust_server_cert %s\\n' "
            f"{cert} | sudo tee /etc/davfs2/davfs2.conf >/dev/null"
        )
        run(f"sudo mount -t davfs {url} {self.dav_mount} -o uid=$(id -u),gid=$(id -g)", timeout=120)
        return self.dav_mount

    def unmount_dav(self):
        run(f"sudo umount {self.dav_mount}", check=False, timeout=120)

    def smb_closed(self):
        _, out = run(f"timeout 10 bash -c '</dev/tcp/{BOX_IP}/445' && echo open || echo closed", check=False)
        return "closed" in out


class MacOS:
    def link_up(self):
        return True

    def dav_client(self):
        return True

    smb_mount = Path.home() / "losos-smb"
    dav_mount = Path.home() / "losos-dav"

    def trust(self, ca):
        run(f"sudo security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain {ca}")

    def resolve(self):
        _, out = run(f"dscacheutil -q host -a name {LOCAL}", check=False)
        # HTTPS uses Python's resolver, which must see the mDNS answer too.
        return BOX_IP in out and any(
            addr[4][0] == BOX_IP
            for addr in socket.getaddrinfo(LOCAL, 443, type=socket.SOCK_STREAM)
        )

    def browse(self, kind):
        # dns-sd never exits on its own.
        _, out = run(f"dns-sd -B {kind} local. & sleep 8; kill $!", check=False, timeout=60)
        return [l for l in out.splitlines() if " Add " in l]

    def found(self):
        smb = [l for l in self.browse("_smb._tcp") if l.rstrip().endswith(HOST)]
        dav = [l for l in self.browse("_webdavs._tcp") if HOST in l]
        say(f"Bonjour: {len(smb)} SMB entry, {len(dav)} WebDAV entry for {HOST}")
        return len(smb) == 1 and not dav

    def off(self):
        smb = [l for l in self.browse("_smb._tcp") if l.rstrip().endswith(HOST)]
        dav = [l for l in self.browse("_webdavs._tcp") if HOST in l]
        say(f"Bonjour: {len(smb)} SMB entry, {len(dav)} WebDAV entry for {HOST}")
        return not smb and len(dav) == 1

    def mount_smb(self):
        self.smb_mount.mkdir(exist_ok=True)
        pw = urllib.parse.quote(PASSWORD, safe="")
        run(f"mount_smbfs -N '//{OWNER}:{pw}@{LOCAL}/{OWNER}' {self.smb_mount}", quiet=True)
        say(f"mounted //{OWNER}@{LOCAL}/{OWNER} on {self.smb_mount}")
        run(f"smbutil statshares -m {self.smb_mount}", check=False)
        return self.smb_mount

    def unmount_smb(self):
        run(f"umount {self.smb_mount}", check=False)

    def mount_dav(self, url):
        self.dav_mount.mkdir(exist_ok=True)
        # mount_webdav reads the name and password from a descriptor: each
        # as a 4-byte length in network order followed by the bytes.
        import struct

        blob = b"".join(struct.pack(">I", len(x)) + x for x in (OWNER.encode(), PASSWORD.encode()))
        r, w = os.pipe()
        os.write(w, blob)
        os.close(w)
        say(f"$ mount_webdav -s -a {r} {url} {self.dav_mount}")
        p = subprocess.run(
            ["mount_webdav", "-s", "-a", str(r), url, str(self.dav_mount)],
            pass_fds=(r,),
            capture_output=True,
            text=True,
            timeout=180,
        )
        os.close(r)
        print((p.stdout + p.stderr).rstrip(), flush=True)
        if p.returncode == errno.ENODEV:
            # mount_webdav exits with the errno it met. ENODEV is the
            # kernel turning the webdav file system down, which a hosted
            # runner's virtual Mac does in under a second, before any
            # request reaches the box.
            raise NoDavClient(f"mount_webdav: no WebDAV file system on this Mac (errno {p.returncode})")
        if p.returncode != 0:
            raise SystemExit(f"mount_webdav failed ({p.returncode})")
        return self.dav_mount

    def unmount_dav(self):
        run(f"umount {self.dav_mount}", check=False, timeout=120)

    def smb_closed(self):
        _, out = run(f"nc -z -G 5 {BOX_IP} 445 && echo open || echo closed", check=False)
        return "closed" in out


class Windows:
    smb_drive = "S:"
    dav_drive = "W:"

    def ps(self, script, check=True, timeout=300):
        return run(["powershell", "-NoProfile", "-NonInteractive", "-Command", script], check=check, timeout=timeout)

    def trust(self, ca):
        run(["certutil", "-addstore", "-f", "Root", str(ca)])

    def resolve(self):
        _, out = self.ps(f"(Resolve-DnsName {LOCAL} -Type A -ErrorAction Stop).IPAddress", check=False)
        return BOX_IP in out

    def network_view(self):
        # Query a fresh Shell Network namespace on every attempt. WS-Discovery
        # is asynchronous, so main() retries this observation for ten minutes.
        _, out = self.ps(
            "$shell = New-Object -ComObject Shell.Application; "
            "$network = $shell.NameSpace(18); "
            "try { $network.Self.InvokeVerb('refresh') } catch { }; "
            "Start-Sleep -Seconds 2; "
            "$network.Items() | ForEach-Object { $_.Name }",
            check=False,
            timeout=120,
        )
        return [l.strip() for l in out.splitlines() if l.strip()]

    def found(self):
        items = self.network_view()
        say(f"File Explorer, Network view: {items}")
        return any(i.upper() == HOST.upper() for i in items)

    def off(self):
        items = self.network_view()
        say(f"File Explorer, Network view after SMB was disabled: {items}")
        return not any(i.upper() == HOST.upper() for i in items)

    def diagnostics(self):
        # Best-effort snapshot to distinguish profile/firewall problems from
        # WS-Discovery visibility and SMB endpoint failures.
        checks = [
            ("adapter", "Get-NetAdapter -Name losos-lan | Format-List Name,Status,LinkSpeed; Get-NetIPAddress -InterfaceAlias losos-lan -AddressFamily IPv4 | Format-Table IPAddress,PrefixLength"),
            ("network profile", "Get-NetConnectionProfile -InterfaceAlias losos-lan | Format-List InterfaceAlias,NetworkCategory,IPv4Connectivity"),
            ("discovery services", "Get-Service fdPHost,FDResPub,SSDPSRV,upnphost | Format-Table Name,Status,StartType"),
            ("Private firewall rules", "Get-NetFirewallRule -PolicyStore ActiveStore | Where-Object { $_.Enabled -eq 'True' -and $_.Profile.ToString().Contains('Private') -and $_.Group -in @('@FirewallAPI.dll,-32752','@FirewallAPI.dll,-28502') } | Format-Table Name,DisplayName,Group,Profile,Enabled"),
            ("SMB endpoint", f"Test-NetConnection {BOX_IP} -Port 445 -WarningAction SilentlyContinue | Format-List ComputerName,RemotePort,TcpTestSucceeded"),
            ("File Explorer Network view", "$shell = New-Object -ComObject Shell.Application; $network = $shell.NameSpace(18); try { $network.Self.InvokeVerb('refresh') } catch { }; Start-Sleep -Seconds 2; $network.Items() | ForEach-Object { $_.Name }"),
            ("recent discovery events", "Get-WinEvent -FilterHashtable @{LogName='System'; StartTime=(Get-Date).AddMinutes(-20)} -ErrorAction SilentlyContinue | Where-Object { $_.ProviderName -match 'FunctionDiscovery|FDResPub|fdPHost|WSD' } | Select-Object -First 20 TimeCreated,ProviderName,Id,LevelDisplayName,Message | Format-List"),
        ]
        for label, script in checks:
            say(f"--- discovery diagnostics: {label} ---")
            self.ps(script, check=False, timeout=60)

    def mount_smb(self):
        run(["net", "use", self.smb_drive, f"\\\\{HOST.upper()}\\{OWNER}", PASSWORD, f"/user:{OWNER}", "/persistent:no"])
        self.ps(f"Get-SmbConnection | Format-List ServerName,ShareName,Dialect,UserName", check=False)
        return Path(self.smb_drive + "\\")

    def unmount_smb(self):
        run(["net", "use", self.smb_drive, "/delete", "/y"], check=False)

    def link_up(self):
        # Wait for QEMU to connect the TAP adapter, set its profile, and
        # verify link state and the static address used by this test. Look the
        # profile up by interface index, not alias, and report which of the
        # three is missing instead of stopping at the first failed lookup: on
        # Windows Server 2025 the profile is absent until the link is up.
        code, out = self.ps(
            "$a = Get-NetAdapter -Name losos-lan -ErrorAction SilentlyContinue; "
            "$ip = @(Get-NetIPAddress -InterfaceAlias losos-lan -AddressFamily IPv4 -ErrorAction SilentlyContinue | "
            "Where-Object { $_.IPAddress -eq '192.168.77.1' }); "
            "$p = $null; "
            "if ($a) { $p = Get-NetConnectionProfile -InterfaceIndex $a.ifIndex -ErrorAction SilentlyContinue; "
            "if ($p -and $p.NetworkCategory -ne 'Private') { "
            "Set-NetConnectionProfile -InterfaceIndex $a.ifIndex -NetworkCategory Private -ErrorAction SilentlyContinue; "
            "$p = Get-NetConnectionProfile -InterfaceIndex $a.ifIndex -ErrorAction SilentlyContinue } }; "
            "Write-Output ('STATUS=' + $(if ($a) { $a.Status } else { 'missing' })); "
            "Write-Output ('EXPECTED_IP_COUNT=' + $ip.Count); "
            "Write-Output ('PROFILE=' + $(if ($p) { $p.NetworkCategory } else { 'none' }))",
            check=False,
        )
        ready = code == 0 and "STATUS=Up" in out and "EXPECTED_IP_COUNT=1" in out and "PROFILE=Private" in out
        if not ready:
            say(f"losos-lan not ready for discovery: {out.strip()}")
        return ready

    def dav_client(self):
        # Windows Server ships the WebDAV redirector as a feature that wants
        # a restart, which a runner cannot take.
        code, out = self.ps("Start-Service WebClient; (Get-Service WebClient).Status", check=False)
        return code == 0 and "Running" in out

    def mount_dav(self, url):
        unc = url.replace("https://", "\\\\").replace(f"{LOCAL}/", f"{LOCAL}@SSL\\").replace("/", "\\").rstrip("\\")
        run(["net", "use", self.dav_drive, unc, PASSWORD, f"/user:{OWNER}", "/persistent:no"], timeout=180)
        return Path(self.dav_drive + "\\")

    def unmount_dav(self):
        run(["net", "use", self.dav_drive, "/delete", "/y"], check=False)

    def smb_closed(self):
        _, out = self.ps(f"(Test-NetConnection {BOX_IP} -Port 445 -WarningAction SilentlyContinue).TcpTestSucceeded", check=False)
        return "False" in out


# --- the run ----------------------------------------------------------------


def roundtrip(folder, name, text):
    """Writes a file through a mounted folder and reads it back."""
    path = Path(folder) / name
    path.write_text(text)
    back = until(f"{name} reads back through {folder}", lambda: path.read_text() == text and path.read_text(), timeout=60)
    say(f"wrote and read back {path}: {back!r}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--os", required=True, choices=["linux", "macos", "windows"])
    ap.add_argument("--box", required=True)
    ap.add_argument("--netdev", required=True)
    ap.add_argument("--qemu", default="qemu-system-x86_64")
    ap.add_argument("--cpus", type=int, default=os.cpu_count() or 2)
    ap.add_argument("--kvm", action="store_true")
    ap.add_argument("--sudo", action="store_true", help="run QEMU as root (vmnet on macOS)")
    ap.add_argument("--no-webdav-mount", action="store_true", help="check WebDAV over HTTP, not a mount")
    args = ap.parse_args()
    client = {"linux": Linux, "macos": MacOS, "windows": Windows}[args.os]()
    say(f"{platform.platform()}, work in {WORK}")

    qemu = None
    try:
        qemu, serial = boot_until_shell(args, client)
        until(
            "nginx, lososd, LosOS Cloud, Samba and wsdd running",
            lambda: serial.sh("systemctl is-active nginx lososd losos-cloud samba-smbd samba-wsdd").split().count("active") == 5,
            timeout=1800,
            every=15,
        )
        ca = WORK / "losos-box.crt"
        ca.write_text(serial.sh("cat /var/lib/losos-tls/cert.pem"))
        client.trust(ca)

        until(f"{LOCAL} resolves to {BOX_IP} over mDNS", client.resolve, timeout=300)
        base = f"https://{LOCAL}"
        until(
            "the box offers its claim",
            lambda: json.loads(http("GET", f"{base}/api/setup/claim", ca)[1]).get("ready"),
            timeout=1200,
            every=10,
        )
        status, body = http("POST", f"{base}/api/setup/claim", ca, {"name": OWNER, "password": PASSWORD})
        assert status == 200, (status, body)
        say("claimed the box as its owner")
        until("Samba knows the owner", lambda: OWNER in serial.sh("cat /var/lib/losos-windows/users.map"), timeout=300)

        try:
            until(
                f"{HOST} appears in File Explorer Network via WS-Discovery",
                client.found,
                timeout=600,
                every=15,
            )
        except SystemExit:
            if isinstance(client, Windows):
                client.diagnostics()
            raise

        say("Discovery visibility passed; now independently testing SMB share access.")
        dav = f"{base}/remote.php/webdav/"
        smb = client.mount_smb()
        try:
            roundtrip(smb, "from-smb.txt", f"Written over SMB by {args.os}\n")
            # The same file, from LosOS Cloud's side.
            until(
                "the file written over SMB is in LosOS Cloud",
                lambda: http("GET", dav + "from-smb.txt", ca, auth=(OWNER, PASSWORD))[1].decode().startswith("Written over SMB"),
                timeout=120,
            )
        finally:
            client.unmount_smb()

        mount = None
        if args.no_webdav_mount or not client.dav_client():
            say("no WebDAV client on this computer: WebDAV checked over HTTP")
        else:
            try:
                mount = client.mount_dav(dav)
            except NoDavClient as e:
                say(f"{e}: WebDAV checked over HTTP")
        if mount is None:
            status, _ = http("PUT", dav + "from-webdav.txt", ca, body=f"Written over WebDAV by {args.os}\n".encode(), auth=(OWNER, PASSWORD), headers={"Content-Type": "text/plain"})
            assert status in (201, 204), status
            status, body = http("PROPFIND", dav, ca, auth=(OWNER, PASSWORD), headers={"Depth": "1"})
            assert status == 207 and b"from-webdav.txt" in body, (status, body[:500])
            say("WebDAV: PUT and PROPFIND as the owner")
        else:
            try:
                roundtrip(mount, "from-webdav.txt", f"Written over WebDAV by {args.os}\n")
            finally:
                client.unmount_dav()
        smb = client.mount_smb()
        try:
            text = until("the file written over WebDAV reads over SMB", lambda: (Path(smb) / "from-webdav.txt").read_text(), timeout=120)
            assert text.startswith("Written over WebDAV"), text
        finally:
            client.unmount_smb()

        say("switching the share off on the box")
        serial.sh("/run/current-system/specialisation/off/bin/switch-to-configuration test", timeout=900)
        until("the SMB port is closed", client.smb_closed, timeout=300)
        until("the SMB entry is gone and LosOS Cloud's WebDAV entry is listed", client.off, timeout=600, every=15)
        status, body = http("PROPFIND", dav, ca, auth=(OWNER, PASSWORD), headers={"Depth": "1"})
        assert status == 207 and b"from-smb.txt" in body, (status, body[:500])
        say("WebDAV still opens with the share off")
        say("all good")
    finally:
        if qemu is not None:
            stop(qemu)
        print((WORK / "qemu.log").read_text()[-4000:])


if __name__ == "__main__":
    main()
