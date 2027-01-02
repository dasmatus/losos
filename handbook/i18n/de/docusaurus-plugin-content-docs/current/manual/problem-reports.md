---
title: Problemberichte
sidebar_position: 6.5
slug: /manual/problem-reports
---

# Problemberichte

Eine Box hat keine Shell und oft niemanden, der zusieht, deshalb führt sie
selbst eine Liste dessen, was schiefging. Ist etwas auf dieser Liste neu
für das Projekt, schreibt sie einen Bericht, den du ganz lesen und als
GitHub-Issue an die Entwickler schicken kannst. Nichts verlässt die Box,
bevor du es abschickst.

![Einstellungen, Probleme: der Hinweis, dass Berichte an dasmatus/losos auf GitHub gehen und die Box zuerst fragt; unter Was schiefging ein Absturz von eva-sync.service, markiert Absturz, mit Lesen und senden und Ausblenden, und ein filler.service, das mit einem Fehler endete, markiert Im Handbuch: Kein Platz mehr; unter Ausgeblendet wurde ollama beendet, weil der Box der Speicher ausging.](@site/docs/img/settings-problems-de.png)

## Was die Box aufzeichnet \{#what-the-box-notices}

Einmal pro Minute liest die Box ihr Protokoll und sucht drei Arten von
Problemen:

- ein Dienst, der **mit einem Fehler endete**, etwa ein fehlgeschlagener
  Start oder eine Zeitüberschreitung;
- ein Programm, das **abgestürzt** ist, beendet durch ein Signal wie
  `SIGSEGV` oder `SIGABRT`;
- ein Programm, das der Kernel **beendet hat, weil der Box der Speicher
  ausging**.

Lief die ganze Box minutenlang nicht, etwa weil der Computer, auf dem ihre
virtuelle Maschine läuft, in den Ruhezustand ging, ist auch das ein Eintrag und
nicht einer für jeden Dienst, der danach neu gestartet wurde. Siehe [Die Box
stand still](../troubleshooting/stood-still.md).

Ein Dienst, der nicht startet, lässt auch das **Übernehmen** oder das nächtliche
Update fehlschlagen, das gerade lief. Das ist ein Eintrag, und zwar für den
Dienst, und sein Bericht enthält die Ausgabe des Updates. Ein Übernehmen, das
aus einem anderen Grund fehlschlägt, etwa an einem Build-Fehler, hat einen
eigenen Eintrag.

Dasselbe Problem noch einmal ist ein Eintrag mit einer Anzahl, kein neuer.
**Einstellungen → Probleme** listet sie, das neueste zuerst.

Die Box schreibt keine Core-Dumps. Der Core-Dump eines laufenden Dienstes
enthielte dessen Geheimnisse, deshalb wird der Bericht aus dem Protokoll
geschrieben.

## Probleme, die das Handbuch erklärt \{#problems-the-handbook-explains}

Manche Fehler haben hier schon eine Seite, etwa eine Festplatte ohne
[Platz](../troubleshooting/out-of-room.md) oder ein
[Übernehmen, das nichts herunterladen kann](../troubleshooting/apply-fails.md).
Bei ihnen nennt der Eintrag die Seite, verlinkt sie und bietet keinen
Bericht an: Die Seite sagt, was zu tun ist, und die Entwickler wissen es
schon.

## Einen Bericht lesen \{#reading-a-report}

**Lesen und senden** öffnet den ganzen Text, genau so, wie GitHub ihn
bekäme:

- was passiert ist, wann und wie oft;
- der Zustand des Dienstes;
- das Protokoll dieses Dienstes um die Zeit des Fehlers, oder die Zeilen
  des Kernels bei einem Absturz oder einem Speichermangel;
- die Ausgabe des Systemumbaus, wenn er an dem Dienst gescheitert ist;
- die Maschine: Release, Firmware, Prozessor, Speicher und Kernel.

Gesendet wird mit dem eigenen Knopf **Auf GitHub senden** darin.

Bevor du ihn siehst, entfernt die Box, was dich erkennbar machen könnte:
IP- und MAC-Adressen, E-Mail-Adressen, lange Schlüssel und Tokens, Tor- und
I2P-Namen, den eigenen Namen der Box und die Namen der Leute, die sie
nutzen. Lies ihn trotzdem. Ein Dateiname oder eine Meldung im Protokoll
kann mehr verraten, als du öffentlich haben willst.

![Der Berichtsdialog zum Absturz von eva-sync.service (SIGSEGV): der ganze Text, den GitHub bekäme, in einem Codeblock, darunter ein Notizfeld sowie Schließen und Auf GitHub senden.](@site/docs/img/settings-problems-report-de.png)

## Einen senden \{#sending-one}

**Auf GitHub senden** fragt GitHub nach einem Code. Öffne
`github.com/login/device` auf einem beliebigen Handy oder Computer, melde
dich an und gib den Code ein, den der Bereich zeigt. Der Bericht geht dann
als Issue unter deinem GitHub-Konto hinaus, damit die Entwickler dich
dazu fragen können. Die Box behält die Anmeldung nur, bis der Bericht
gesendet ist. Sie sendet genau den Text, den du gelesen hast; nach einer
Stunde öffne den Bericht vorher noch einmal.

Vorher kannst du eine Notiz hinzufügen, etwa was du gerade gemacht hast.
Sie steht über dem Bericht.

Hat jemand dasselbe Problem schon gemeldet, wird dein Bericht seinem Issue
als Kommentar hinzugefügt, statt ein zweites zu öffnen. Der Titel jedes
Berichts endet mit einem kurzen Fingerabdruck wie `[8c1f04e2]`, und der
macht zwei Berichte zu demselben.

**Abbrechen** beendet das Warten auf den Code jederzeit. Nichts wird
gesendet.

**Ausblenden** nimmt einen Eintrag von der Liste. Er kommt zurück, wenn
das Problem wieder auftritt.

![Derselbe Berichtsdialog wartet auf GitHub (Warte auf die Eingabe des Codes…): der Code WDJB-MJHT, der Knopf zum Öffnen von github.com/login/device und Abbrechen.](@site/docs/img/settings-problems-code-de.png)

## Aus dem Installer \{#from-the-installer}

Das Installationsmedium meldet auf dieselbe Weise, auf seinem eigenen
Bildschirm:

- Wenn eine Installation an etwas **scheitert**, das dieses Handbuch nicht
  erklärt, bietet der Bildschirm einen Bericht an. Erklärt das Handbuch
  es, nennt der Bildschirm stattdessen die Seite.
- Während die Installation läuft, beobachtet der Installer die
  **Auslastung von Speicher und Prozessor**. Das Medium läuft ganz aus dem
  Speicher. Bleibt der Speicher ein paar Sekunden über 90 % oder der
  Prozessor eine Minute über 95 %, sagt er das am Ende, auch wenn die
  Installation fertig wurde, und bietet einen Bericht an.

Der ganze Bericht steht auf Bildschirm 7: Halte **Alt** und drücke **F7**,
um ihn zu lesen, und **Alt+F1** bringt dich zurück. Mit **R** sendest du
ihn. Der Bildschirm zeigt dann die Adresse und den Code für ein anderes
Gerät und am Ende die Adresse des Issues. Jede andere Taste geht weiter,
ohne zu senden.

## Ohne JavaScript \{#without-javascript}

Die [Seiten ohne JavaScript](without-javascript.md) haben denselben Bereich
**Probleme**. Während sie auf den Code wartet, lädt sich die Seite alle
paar Sekunden selbst neu.
