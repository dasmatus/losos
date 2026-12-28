---
title: Die Box stand still
sidebar_position: 10.5
slug: /troubleshooting/stood-still
---

# Die Box stand still

<div className="losos-symptom">

**Was du siehst:** Einstellungen → Probleme meldet **Die Box stand länger als
eine Minute still**.

</div>

Länger als eine Minute lief auf der Box nichts. Danach hat die Box einen oder
mehrere ihrer Dienste neu gestartet, weil sie zu hängen schienen. Deine
Dateien sind nicht betroffen, und die Dienste laufen wieder.

## Warum es passiert \{#why-it-happens}

Die Box ist dann fast immer eine virtuelle Maschine:

- der Computer, auf dem sie läuft, **ging in den Ruhezustand** oder wurde
  zugeklappt;
- jemand hat die virtuelle Maschine **angehalten**, oder ein Snapshot oder
  ein Backup hat es getan;
- die **Festplatte des Computers war voll**: QEMU, in dem die virtuelle
  Maschine läuft, hält sie an, wenn es nicht mehr schreiben kann;
- dem Computer gingen **Prozessorzeit oder Speicher** aus, und die virtuelle
  Maschine bekam keine Prozessorzeit.

Dienste melden sich alle anderthalb Minuten beim System, und einer, der sich
drei Minuten nicht meldet, wird neu gestartet. Nach einer Pause kann das System
die fehlenden Minuten mitzählen, bevor der Dienst sich wieder gemeldet hat.

## Was zu tun ist \{#what-to-do}

1. **Einmal, nach einem Ruhezustand oder einer Pause, von der du weißt:**
   nichts. Wähle **Ausblenden**.
2. **Lass den Computer nicht in den Ruhezustand gehen.** Schalte auf dem
   Computer, auf dem die Box läuft, den automatischen Ruhezustand aus. Solange
   er schläft, erreicht niemand die Box, und das nächtliche Update und das
   Backup laufen womöglich nicht.
3. **Schaffe Platz auf der Festplatte dieses Computers**, nicht auf der Box.
   Eine virtuelle Festplatte wächst, während die Box sie füllt. Lass also
   Platz für ihre volle Größe.
4. **Lass der virtuellen Maschine genug Prozessorzeit und Speicher.** Schließe,
   was Prozessor oder Speicher des Computers beschäftigt, oder gib der
   virtuellen Maschine weniger Speicher und Prozessoren, als der Computer hat.
5. **Wenn die Box keine virtuelle Maschine ist** und der Eintrag wiederkommt,
   versagt vielleicht ihre Hardware, meist die Festplatte. Mach ein
   [Backup](../manual/backup-and-erase.md) und lies dann
   [Hilfe bekommen](./getting-help.md).
