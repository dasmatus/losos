---
title: Härtung
sidebar_position: 8
mdx:
  format: md
---

# Härtung

![Einstellungen, Sicherheit: die drei zusätzlichen Schutzmaßnahmen, alle standardmäßig aus.](@site/docs/img/settings-security-de.png)

`losos.hardening.enable` ist standardmäßig eingeschaltet. Es setzt:

- KSPP-Kernelparameter
- sysctls für Kernel-Pointer, Logs, eBPF, ptrace, `userfaultfd`,
  `fs.protected_*` und den Netzwerk-Stack
- eine Blacklist für Kernelmodule, die auch ein explizites `modprobe`
  blockiert
- ein tmpfs-`/tmp` und `noexec` auf `/dev/shm`
- `noexec` auf `/var` und `/persist` nur für root zugänglich, damit ein
  Dienst, der dort zum Schreiben einer Datei gebracht wird, sie nicht
  ausführen kann. Einzige Ausnahme ist der Auftragsordner von Mesh CI, denn
  ein Build führt aus, was er erzeugt hat
- dbus-broker
- systemd-Sandboxing für `nginx` und `lososd`
- die Uhr über NTS (siehe unten)
- kein setuid für `sudo`, `su`, `passwd`, `chsh`, `newgrp`, `sg` und
  `mount.cifs`, denn auf der Box meldet sich niemand an
- `proc_mem.force_override=never`, damit ein Prozess seinen eigenen
  schreibgeschützten Code nicht über `/proc/PID/mem` ändern kann
- keine 32-Bit-Programme (`ia32_emulation=0`), auch nicht in Containern

Diese gelten unabhängig davon, ob es eingeschaltet ist:

- Microcode für Intel und AMD, geladen vor dem Start des Kernels
- `nosuid,nodev` auf `/` und `/persist`, auf `/boot` zusätzlich `noexec`

:::note[Warum das Modul sie selbst setzt]
NixOS hat sein Hardened-Profil in 26.05 entfernt, und `linux_hardened` gibt
es nicht mehr, deshalb setzt `modules/hardening.nix` diese Werte direkt.
:::

## Die Uhr {#the-clock}

chrony stellt die Uhr über NTS (Network Time Security). So kann die Box
prüfen, welcher Server geantwortet hat und dass niemand die Antwort verändert
hat. Sie fragt fünf Server verschiedener Organisationen, und zwei davon müssen
übereinstimmen. Auf einfaches NTP weicht sie nie aus. In einem Netzwerk, das
den TCP-Port 4460 blockiert, läuft die Box mit ihrer eigenen Hardware-Uhr
weiter, die nur langsam abweicht.

Eine Box mit leerer Uhrenbatterie startet mit einem Datum in der
Vergangenheit, zu dem noch kein Zertifikat gültig ist. Bis zur ersten
Aktualisierung übergeht chrony deshalb die Datumsangaben der Zertifikate,
prüft aber weiterhin ihre Namen und Signaturen.

## mDNS {#mdns}

Die Box kündigt `<name>.local` und ihre Dienste über systemd-resolved an,
nicht über Avahi. resolved ist ohnehin Teil des Systems, läuft als eigener
Benutzer in der Sandbox seiner Upstream-Unit und gibt nichts anderem auf
der Box einen Weg, Dienste anzukündigen. Sein zweites Namensprotokoll,
LLMNR, ist nur an, solange die Windows-Freigabe an ist
(`losos.cloud.windows.enable`): Windows findet die Box über einen bloßen
Namen und fragt per LLMNR nach ihrer Adresse. Avahi lief als root mit einer
weniger strengen Sandbox, weil es Netlink brauchte, um Änderungen an den
Netzwerkschnittstellen zu erkennen. Es ist entfernt und läuft nicht neben
resolved weiter, denn zwei Responder an einem Port beantworten jede Frage
doppelt.

mDNS ist auf jeder physischen Netzwerkschnittstelle an, ohne Liste von
Namen, weil der Name der einzige Weg zu einer Box ohne Bildschirm und ohne
Shell ist. `nix/tests/hardening.nix` prüft, dass zwei Boxen einander
weiterhin finden.

## AppArmor

AppArmor ist immer an und hat keinen Schalter. Jeder Container
auf den Dockern der Box läuft unter einem eigenen Profil; was es verweigert,
steht unter [Docker pro Konto](docker.md#apparmor). Von den eigenen Programmen
der Box sind nur die wenigen eingeschränkt, für die nixpkgs ein Profil hat.
Eine früher installierte Box bekommt AppArmor mit dem nächsten Update und
Neustart, auch wenn AppArmor dort ausgeschaltet war.

## Optional {#opt-in}

Jede dieser Optionen kann etwas kaputt machen, deshalb ist jede standardmäßig
aus. Schalte sie im Bereich Sicherheit der Einstellungsseite ein oder im
Terminal mit dem Client `losos`:

```sh
losos options set hardening.malloc true     # GrapheneOS hardened_malloc
losos options set hardening.nosmt true      # disable SMT; about half the cores
losos options set hardening.usbguard true   # block USB devices not present at boot
```

Jeder Befehl ist ein eigenes Apply mit eigenem Rebuild.

:::note[Was hardened_malloc nicht erreicht]
`hardened_malloc` arbeitet per Preloading und erreicht deshalb weder Docker,
containerd noch statische Go-Binaries, und auch nichts innerhalb eines
Containers.
:::

## Bewusst weggelassen {#left-out-on-purpose}

`nix/tests/hardening.nix` prüft, dass diese ausgeschaltet bleiben:

| Einstellung           | Warum nicht                                                     |
| --------------------- | --------------------------------------------------------------- |
| strikter `rp_filter`  | Verwirft mDNS-Antworten (der einzige Weg, die Box zu finden) und verhindert, dass Overlay-Netzwerke funktionieren. Er steht auf `2` (lose). |
| keine User-Namespaces | Stoppt Rootless Docker und containerd.                          |
| `noexec` auf `/tmp`   | Dort laufen Nix-Builds, und der nächtliche Rebuild muss funktionieren. |

Auch diese lässt LosOS weg:

| Einstellung                  | Warum nicht                                              |
| ---------------------------- | -------------------------------------------------------- |
| `hidepid` auf `/proc`        | systemd unterstützt es nicht. Dienste bekommen stattdessen `ProtectProc=invisible`. |
| striktes DNSSEC              | Abfragen scheitern hinter Routern, die es nicht weiterreichen. |
| zufällige MAC-Adresse        | Der Router könnte der Box keine feste Adresse geben.     |
| LUKS-Integrität              | cryptsetup kann ein solches Volume nicht vergrößern.     |
