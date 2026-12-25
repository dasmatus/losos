---
title: Webseite der Edge
sidebar_position: 6.5
mdx:
  format: md
---

# Webseite der Edge

Eine Firmen-Edge hat unter `/manage/` eine Webseite für die Leute, die sie
betreuen. Sie listet die Boxen, die die Edge weiterleitet, und ändert auf
jeder Box, deren Besitzer es erlaubt, die Einstellungen von LosOS Cloud und
LosOS Repos und die KI-Schalter und installiert oder entfernt Apps. Die offiziellen LosOS-Edges
haben diese Seite nicht, und eine Box lehnt es ab, von einer verwaltet zu
werden.

Die Seite ist das Werkzeug der Firma, nicht des Besitzers. Für alles andere
hat der Besitzer weiter die Admin-Seiten der Box, und er entscheidet auf der
Box, ob die Edge sie überhaupt verwalten darf.

## Einschalten

Setze auf der Edge `losos.edgeGateway.manage.enable`. Ein
[Edge-Gateway-Rechner](edge-federation.md) hat es schon an.

Beim ersten Start erzeugt die Edge einen Verwaltungsschlüssel: 64 Zeichen,
`0` bis `9` und `a` bis `f`, abgelegt in
`/var/lib/losos-registrar/manage-key`. Wer den Schlüssel hat, kann die Seite
benutzen, also bewahre ihn bei den anderen Admin-Passwörtern der Firma
auf. Ein Edge-Gateway-Rechner zeigt den Schlüssel mit der Adresse der Seite
auf seinem Bildschirm; eine Konsolenanmeldung hat er nicht. Um den Schlüssel
auf einer einfachen Edge zu wechseln, lösche die Datei und starte den Registrar neu. Die Edge
erzeugt einen neuen, und der alte gilt nicht mehr.

Die Seite antwortet unter der Adresse der Edge im lokalen Netz, unter der
die Boxen sie finden, zum Beispiel `http://<edge>.local:8443/manage/`.

Skripte können über GraphQL unter `POST /manage/api/graphql` die Liste der
Boxen, die Statistik und die eigenen Einstellungen der Edge lesen, mit dem
Verwaltungsschlüssel als Bearer-Token. Sie können dort auch den Uplink und den
Cluster setzen, eine Box vergessen und einen Entwurf der Einstellungen
erstellen. Änderungen in einer Box und die signierte Einstellungsdatei laufen
weiterhin über die JSON-Routen, die auch die Seite aufruft.

## Anmelden

Die Seite fragt nach dem Verwaltungsschlüssel und prüft ihn bei der Edge,
bevor sie weitermacht. Sie behält den Schlüssel nur im Browser-Tab, also
meldet das Schließen des Tabs dich ab. **Abmelden** in der Seitenleiste tut dasselbe sofort.

Sagt die Edge, sie kenne den Schlüssel nicht, ist er vertippt oder wurde
gewechselt. Sagt sie, sie verwalte keine Boxen, ist
`losos.edgeGateway.manage.enable` aus.

## Die Liste der Boxen

![Die Liste der Boxen auf der Edge: zwei hier verwaltet, eine, deren Besitzer die Verwaltung nicht eingeschaltet hat.](@site/docs/img/edge-manage-boxes-de.png)

**Boxen** listet jede Box, die die Edge weiterleitet, mit ihrem Namen und der
Zeit ihres letzten Heartbeats. Die Liste lädt alle 10 Sekunden neu.

- **Hier verwaltet** heißt, der Besitzer der Box hat auf ihrer Mesh-Seite
  **Den Firmen-Edge diese Box verwalten lassen** eingeschaltet. **Verwalten**
  öffnet die Box.
- **Nicht eingeschaltet** heißt, der Besitzer hat das nicht getan. Die Edge
  leitet die Box weiter, kann sie aber nicht ändern. Braucht die Firma das,
  frage den Besitzer.

Eine Box sagt bei jedem Heartbeat, ob ihr Besitzer es erlaubt, also zeigt
sich eine Änderung auf der Box hier innerhalb eines Heartbeats. Eine Box,
die keine Heartbeats mehr schickt, wird aus der Liste entfernt.

## Edge-Einstellungen

Auf einem [Edge-Gateway-Rechner](edge-federation.md) enthält
**Edge-Einstellungen** die Einstellungen der Edge selbst. Solange das Gateway
nicht in Besitz genommen ist, nimm es zuerst mit einer vom Besitzer signierten
Einstellungsdatei in Besitz.

Jedes Feld darf leer bleiben; ein leeres Feld behält den Wert des
veröffentlichten Images. Felder, die in den aktuellen vom Besitzer
signierten Einstellungen schon stehen, sind ausgefüllt, und jedes Feld zeigt
die Vorgabe aus dem Image.

- **Stille Box nach (Sekunden) entfernen**: wie lange eine Box keinen
  Heartbeat senden darf, bevor ihre Routen entfernt werden.
- **Routen alle (Sekunden) neu prüfen**: wie oft die Edge ihre Routen neu
  prüft.
- **Markt**: wo das veröffentlichte Image den Markt betreibt. Marktgebühr in
  Basispunkten, Obergrenze für Minzen-Gebühren, Offline-Käufer nach Sekunden
  erstatten, Währung, Rückkehradresse nach Checkout und Verkäufer direkt
  bezahlen. Verkäufer direkt bezahlen kann die Image-Vorgabe behalten oder
  einschalten/ausschalten.

**Entwurf erstellen** liefert eine vollständige `settings.json`. Passport
und Gebühren bleiben unverändert; nur die Edge-Einstellungen werden ersetzt.
Speichere die Datei und signiere sie auf deinem eigenen Rechner mit deinem
aktuellen Besitzer-OpenPGP-Schlüssel als abgetrennte Signatur (zum Beispiel
`gpg --detach-sign --armor settings.json`, daraus entsteht
`settings.json.asc`); wähle dann oben **Einstellungen ändern**, gib
`settings.json` und `settings.json.asc` an und speichere. Wer die Einstellungen
eines nicht in Besitz genommenen Gateways signiert, wird damit sein
Besitzer; spätere Änderungen brauchen eine Signatur vom selben Besitzer.

An der laufenden Edge ändert sich nichts. Eine Änderung ist eine neue,
vom Besitzer signierte Einstellungsdatei und ein Neustart, keine Änderung
an Ort und Stelle: die Edge schreibt die Datei, startet neu und misst sie in
PCR 15. Das veröffentlichte Image selbst bleibt unverändert; Felder, die
nicht gesetzt sind, behalten die Werte des Images. Nix-Image-Werte wie
`losos.edgeGateway.heartbeatTtl`, `losos.edgeGateway.reconcileInterval` und
`losos.edgeGateway.market.feeBps` sind Vorgaben, die diese Seite überschreiben
kann.

## Statistik

Die Karte **Statistik** über der Liste zählt die Anfragen, die der Traefik
der Edge in der letzten Stunde beantwortet hat, den Anteil der Serverfehler
und die gesendete Menge, mit einem Balken pro Minute. **Öffnen** führt zur
Seite Statistik, `/manage/statistics`: dieselbe Stunde genauer, die
Antworten nach Klasse (2xx, 3xx, 4xx, 5xx) und eine Zeile pro Box und Name,
die die Edge weiterleitet, mit Anfragen, Fehlern, gesendeten Bytes und dem
95. Perzentil der Antwortzeit.

Der Registrar liest die Prometheus-Zähler von Traefik alle 15 Sekunden auf
einem Loopback-Port (`losos.edgeGateway.traefikMetricsPort`, 8091), den von
außerhalb der Maschine niemand erreicht, und hält die letzten 60 Minuten im
Speicher. Ein Neustart des Registrars beginnt die Stunde von vorn; die
Zeilen der Routen zählen seit dem Start von Traefik, wie die Seite darunter
sagt, und nehmen die Antwortzeit aus der letzten Stunde.

## Die Seite einer Box

![Die Seite einer Box: Einstellungen von LosOS Cloud und LosOS Repos, die installierten Apps und die App-Suche.](@site/docs/img/edge-manage-box-de.png)

Die Seite einer Box hat vier Teile, dieselben wie die Bereiche Store und KI
auf der Box selbst:

- **Einstellungen von LosOS Cloud und LosOS Repos.** Standardsprache,
  Telefonregion, wie lange gelöschte Dateien und alte Versionen bleiben, das
  Standardkontingent, öffentliche Links mit Passwort und Ablauf, und bei
  LosOS Repos Anmeldung, Privatsphäre und Push. Die Föderation von LosOS Cloud
  mit anderen Boxen ist auch hier. Eine Einstellung, die die Box in ihrer eigenen
  Konfiguration festgelegt hat, erscheint nicht.
- **KI.** Die Schalter aus dem [Bereich KI](/manual/ai.md) der Box: der, der
  die ganze KI ausschaltet, und einer je Funktion. Welches Modell die Box
  nutzt, gehört nicht dazu.
- **Installierte Apps.** Was auf der Box läuft, mit einer Schaltfläche zum
  Entfernen jeder App.
- **App-Suche.** Die Suche im App-Store, mit einer Schaltfläche zum
  Installieren bei jedem Treffer.

Geänderte Einstellungen sammeln sich in einer Leiste unten. **Anwenden**
schickt sie an die Box, die sie prüft, in ihrer Konfigurationsgeschichte
speichert und neu baut, genau wie wenn der Besitzer eine Änderung auf der
Box anwendet. Die Leiste zeigt den Neubau, bis er fertig ist.

## Was die Edge nicht kann

Jeder Aufruf der Seite geht durch den eigenen Tunnel der Box zur Box, und
die Box entscheidet. Sie antwortet nur, wenn der Aufruf das Tunnel-Token der
Box enthält und der Schalter des Besitzers genau diese Edge nennt. Dann lässt
sie die Edge an die App-Einstellungen, an die KI-Schalter und an das, was jede
angemeldete Seite liest, an nichts sonst.

Die Edge kann deshalb nicht:

- Dateien von jemandem öffnen, weder in LosOS Cloud, LosOS Repos noch sonstwo;
- Personen anlegen, ändern oder entfernen oder Passwörter zurücksetzen;
- Speicher, Sicherungen, Netzwerk, Teilen oder Updates ändern;
- den Arbeitsspeicher der Box an KI-Modelle verleihen oder das Modell der Box
  wählen;
- den Schalter einschalten oder ihn an lassen, wenn der Besitzer ihn
  ausschaltet.

Eine veränderte Seite auf der Edge bekommt nicht mehr Zugriff, weil die Box
jeden Aufruf selbst prüft. Der Schalter gehört zu der Edge, die die Box
nutzte, als der Besitzer ihn einschaltete. Wechselt die Box später zu einer
anderen Edge, gilt er für diese nicht. Schaltet der Besitzer den Schalter aus,
lehnt die Box den nächsten Aufruf der Edge ab und erscheint nach ihrem
nächsten Heartbeat als **Nicht eingeschaltet**. Eine in dem Moment offene
Seite der Box meldet, dass die Box die Edge abgelehnt hat.
