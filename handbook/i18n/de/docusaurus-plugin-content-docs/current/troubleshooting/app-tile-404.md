---
title: Eine App-Kachel liefert 404
sidebar_position: 8
slug: /troubleshooting/app-tile-404
---

# Eine App-Kachel liefert 404

<div className="losos-symptom">

**Was du siehst:** Ein Klick auf **Dateien**, **Fotos** oder **Code** in der
Übersicht, oder ein altes Lesezeichen, öffnet eine Seite „Not Found“.

</div>

![Der Store: deine Apps, die Apps auf der Box und die Seiten unter Store in der Seitenleiste.](@site/docs/img/apps-de.png)

## „Not Found“ von einer App-Kachel \{#not-found-from-an-app-tile}

- **Die App ist aus.** **Dateien** und **Fotos** öffnen LosOS Cloud, das
  `losos.cloud.enable` im Bereich **Erweitert** ein- und ausschaltet.
  **Code** öffnet LosOS Repos, das der Bereich **Store** ein- und ausschaltet.
- **Die Box ist gerade gestartet.** LosOS Cloud öffnet ein paar Sekunden,
  nachdem die Box läuft. Warte und lade die Seite neu.

## „Not Found“ von einem alten Lesezeichen \{#not-found-from-an-old-bookmark}

Lesezeichen von vor LosOS Cloud öffnen Seiten, die es nicht mehr gibt. Öffne
stattdessen `https://<name>.local/cloud/`. Die LosOS-App betrifft das nicht.
