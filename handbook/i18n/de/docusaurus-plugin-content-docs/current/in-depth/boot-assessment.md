---
title: Startbewertung
sidebar_position: 8.5
mdx:
  format: md
---

# Startbewertung

Die Box baut sich nachts selbst neu, und niemand sieht ihr beim Starten zu.
Kann eine neue Generation nicht starten, muss die Box von selbst zur
letzten zurückkehren, die es konnte. Das übernimmt GRUB, auf Rechnern mit
UEFI wie mit BIOS. Das Modul ist `boot-assessment` aus losos-project/common,
eingeschaltet in `modules/boot-assessment.nix`.

## So funktioniert es

1. Jede Installation einer neuen Generation (der nächtliche Neubau, ein
   Apply in den Admin-Seiten) gibt ihr **drei Versuche** im Umgebungsblock
   von GRUB, `/boot/grub/grubenv` auf der ESP. Sie hält auch fest, welcher
   Menüeintrag die letzte als gut bekannte Generation startet.
2. Vor jedem Start verbraucht GRUB einen Versuch. Ist keiner mehr übrig,
   startet er stattdessen die gute Generation und markiert die neue als
   gescheitert.
3. Sobald die Box läuft, wartet `losos-boot-health` bis zu 15 Minuten, bis
   `multi-user.target`, `lososd` und `nginx` aktiv sind. Sind sie es, wird
   die gestartete Generation die gute. Scheitert eine oder läuft die Zeit
   ab, startet eine Generation, die noch auf Probe ist, neu, um ihren
   nächsten Versuch zu verbrauchen.
4. Eine als gescheitert markierte Generation bekommt keine neuen Versuche,
   sodass der Neubau desselben Baums in der nächsten Nacht nicht endlos
   wiederholt wird. Eine andere Generation beginnt wieder mit drei.

## Was einen Start beendet

| Fehler | Was passiert |
| ------ | ------------ |
| Kernel-Panic | `panic=10` startet nach zehn Sekunden neu. Der Versuch ist verbraucht. |
| Die initrd hängt oder kann `/persist` nicht einhängen | Der Watchdog in der initrd startet nach zehn Minuten neu. Zeit, in der eine Passwortabfrage offen ist, zählt nicht. |
| Ein Dienst scheitert nach dem Start | Die Gesundheitsprüfung scheitert und startet neu, solange Versuche übrig sind. |
| Stromausfall oder Reset während eines Starts | Der Versuch wurde vor dem Kernel verbraucht und zählt also. |
| UEFI oder BIOS | Gleich. GRUB hält seinen Umgebungsblock auf der vfat-ESP, die er von beiden Firmwares aus beschreiben kann. |

Nach dem letzten Versuch startet GRUB die gute Generation. Die gescheiterte
bleibt bis zur nächsten Installation der erste Menüeintrag, aber GRUB
startet sie nicht wieder.

## Den Zustand lesen

`grub-editenv /boot/grub/grubenv list` zeigt ihn:

- `losos_good`: die letzte Generation, die die Gesundheitsprüfung bestand
- `losos_trial`, `losos_tries`: die Generation auf Probe und ihre übrigen Versuche
- `losos_fallback`: der Menüeintrag, den GRUB startet, wenn kein Versuch übrig ist
- `losos_failed`: eine Generation, der die Versuche ausgingen

Die erste Generation einer neuen Installation hat nichts, wohin sie
zurückkehren könnte, und wird daher nicht gezählt. Sie wird die gute, sobald
sie zum ersten Mal die Gesundheitsprüfung besteht.

## Boxen, die mit systemd-boot starteten

Ältere UEFI-Boxen starteten mit systemd-boot. Der erste Wechsel zu GRUB
entfernt die Einträge von systemd-boot für jede Generation außer der
laufenden, weil die Kernel beider Bootloader zusammen nicht in die 500 MiB
große ESP passen. Die laufende bleibt, bis GRUB die Box gestartet hat, dann
verschwinden auch die übrigen Dateien von systemd-boot. GRUB wird außerdem
nach `EFI/BOOT/BOOTX64.EFI` kopiert, sodass ihn auch eine Firmware findet,
die ihre Booteinträge verliert.
