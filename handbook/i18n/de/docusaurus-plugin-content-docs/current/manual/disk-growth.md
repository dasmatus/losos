---
title: Festplatte vergrößern
sidebar_position: 7
---

# Festplatte vergrößern

Der Installer lässt absichtlich 10 % der Festplatte ungenutzt. Die Box hält
ihre eigene Software auf demselben verschlüsselten Volume wie deine Dateien,
und diese Software wächst mit jedem Update. Ein Volume, das nie wachsen
könnte, wäre eines Tages voll, und das auf einer Box, auf der niemand eine
Shell öffnen kann.

## Die Reserve freigeben \{#claiming-the-reserve}

**Bereich Speicher → Reserve nutzen.** Ein Dialog sagt, wie viel Platz das
hinzufügt. Die Box vergrößert das Volume, die Verschlüsselungsschicht und
das Dateisystem, in dieser Reihenfolge. Nichts hält an, und nichts wird
ausgehängt. Die Füllstandsanzeige des Bereichs zeigt die Reserve als
schraffiertes Stück, bis du sie freigibst.

![Der Dialog Reserve nutzen: wie viel Platz er hinzufügt, mit Abbrechen an erster Stelle.](@site/docs/img/storage-use-reserve-de.png)

![Die drei Schichten, der Reihe nach vergrößert: das logische Volume, dann die Verschlüsselungsschicht, dann das Dateisystem.](@site/docs/img/disk-growth-de.svg)

Ist die Reserve aufgebraucht, lautet die Schaltfläche **Reserve genutzt**
und bleibt ausgegraut, in jedem Browser und auch nach einem Neuladen: Die
Box meldet die Reserve selbst.

## Eine Festplatte hinzufügen \{#adding-a-disk}

Eine Box ist eine Volume Group über alle fest eingebauten Festplatten, die
der Installer gefunden hat. Um später eine Festplatte hinzuzufügen, schließe sie an die Box an und
drücke **Festplatte hinzufügen…** unter **Einstellungen → Speicher**, in der
Weboberfläche oder im Terminal-Client `losos`. Das kann nur ein Administrator.

Die Box listet jede Festplatte, die sie erkennt, und bietet nur leere an:
ganze, fest verbaute Festplatten ab 1 GiB ohne Partitionen, Dateisystem oder
andere Signatur, nichts eingehängt, am selben Anschlusstyp wie die Festplatte,
von der die Box startet. Jede andere Festplatte erscheint mit dem Grund, warum
sie nicht angeboten wird. Gib zur Bestätigung den Namen der Festplatte ein; die
Box prüft ihn vor dem Schreiben noch einmal. Danach nimmt sie die Festplatte in
die Volume Group auf und vergrößert das Volume um ihren Platz.

:::danger[Die Festplatte wird gelöscht, und die Box braucht sie danach]
Alles auf der gewählten Festplatte geht verloren. Danach ist sie Teil des
Speichers der Box: Trenne oder entferne sie nicht, denn ohne sie kann die
Box ihren Speicher beim Start nicht öffnen. Sichere vorher.
:::

## Wenn der Platz ausgeht \{#running-out-of-room}

Die Übersicht zeigt **Fast voll** und dann **Kein Platz mehr**. Eine volle
Festplatte hindert LosOS Cloud daran, Uploads anzunehmen. Schlimmer noch, sie
kann den nächtlichen Neuaufbau verhindern. [Kein Platz
mehr](../troubleshooting/out-of-room) beschreibt die Schritte.

![Die Übersicht auf einer fast vollen Box: Die Kachel Dateien und die Speicherkarte warnen.](@site/docs/img/overview-almost-full-de.png)
