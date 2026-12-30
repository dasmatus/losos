---
title: Webseite der Edge
sidebar_position: 6.5
mdx:
  format: md
---

# Webseite der Edge

Ein lokales Edge-Gateway hat unter `/manage/` eine Webseite für die Leute, die
es betreuen. Sie hält einen Satz Einstellungen für alle Boxen, die dem Gateway
beigetreten sind, zeigt, wie weit jede Box damit ist, und installiert oder
entfernt Apps auf einer Box. Die offiziellen LosOS-Edges haben diese Seite
nicht, und eine Box lehnt es ab, von einer verwaltet zu werden.

Eine Box tritt bei, wenn ein Administrator sie auf ihrer Mesh-Seite mit dem
Gateway verbindet. Ab dann verwaltet das Gateway sie. Einen eigenen Schalter
dafür gibt es nicht: Eine Box, die nicht verwaltet werden soll, verlässt das
Gateway.

## Einschalten

Setze auf der Edge `losos.edgeGateway.manage.enable`. Von selbst ist es auf einem
Gateway an, das die Boxen seines eigenen Netzes aufnimmt
(`losos.edgeGateway.lan.openEnrolment`), also auch auf einem
[Edge-Gateway-Rechner](edge-federation.md). Eine offizielle LosOS-Edge
(`losos.edgeGateway.official.cluster`) kann es nicht einschalten: Die
Konfiguration lässt sich dann nicht bauen.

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

Skripte können dasselbe über GraphQL unter `POST /manage/api/graphql`, mit dem
Verwaltungsschlüssel als Bearer-Token: Boxen, Statistik und Einstellungen lesen,
die Einstellungen aller Boxen (`fleetSet`) oder einer Box (`fleetBoxSet`) ändern,
Uplink und Cluster setzen und eine Box vergessen. Apps auf einer Box und die
signierte Einstellungsdatei laufen über die JSON-Routen, die auch die Seite
aufruft.

## Anmelden

Die Seite fragt nach dem Verwaltungsschlüssel und prüft ihn bei der Edge,
bevor sie weitermacht. Sie behält den Schlüssel nur im Browser-Tab, also
meldet das Schließen des Tabs dich ab. **Abmelden** in der Seitenleiste tut dasselbe sofort.

Sagt die Edge, sie kenne den Schlüssel nicht, ist er vertippt oder wurde
gewechselt. Sagt sie, sie verwalte keine Boxen, ist
`losos.edgeGateway.manage.enable` aus.

## Einstellungen für alle Boxen

![Die Einstellungen, die ein Edge-Gateway für seine Boxen hält, in Gruppen nach den Seiten der Box.](@site/docs/img/edge-manage-settings-de.png)

**Einstellungen** hält einen Wert jeder Option für alle Boxen. Die Optionen
stehen in Gruppen mit den Namen der Seiten, die sie auf einer Box zeigen:
Netzwerk, Sicherheit, Mesh, Markt, Store, KI, Funktionen, Hardware, Verlauf und
Erweitert.

- **Hier nicht festgelegt** heißt, das Gateway entscheidet die Option nicht. Jede
  Box behält ihren Wert, und die Zeile zeigt ihn.
- **Je nach Box anders** heißt dasselbe, und die Boxen haben verschiedene Werte.
- Sobald du eine Option änderst und **Anwenden** drückst, entscheidet das Gateway
  sie. Jede Box übernimmt den Wert, auch eine, die gerade aus ist oder später
  beitritt.
- **Nicht mehr festlegen** gibt eine Option zurück. Jede Box behält den Wert, den
  sie hat.
- **Pro Box festlegen** kennzeichnet eine Option, die auf jeder Box anders sein
  muss, etwa ihr Name oder wie viel ihrer Platte sie nutzt. Die Schaltfläche führt
  zu den Boxen.

Eine Option mit **Vorsicht** kann eine Box unerreichbar machen, deshalb fragt
**Anwenden** noch einmal nach. Das Gateway prüft jeden Wert, bevor es ihn
speichert, und die Box prüft ihn noch einmal.

Das Gateway schickt einer Box nur die Optionen, deren Werte dort anders sind. Die
Box speichert sie in ihrer Konfigurationsgeschichte und baut sich neu, wie nach
einer Änderung auf der Box selbst.

Einige Optionen bleiben bei der Box, und die Seite zeigt sie nicht: woher Updates
kommen, die Verschlüsselung und die Dateien ihrer Schlüssel, ihr Anmeldedienst,
ihre eigene Verbindung zum Gateway, Adressen von Diensten außerhalb und Ordner auf
ihrer Platte.

## Die Liste der Boxen

![Die Liste der Boxen auf dem Gateway: eine aktuell, eine offline und eine nicht beigetreten.](@site/docs/img/edge-manage-boxes-de.png)

**Boxen** listet jede Box, die die Edge weiterleitet, und jede, für die sie
Einstellungen hält. Die Liste lädt alle 10 Sekunden neu.

- **Aktuell**: Die Box hat die Einstellungen des Gateways.
- **Übernimmt die Einstellungen**: Die Box baut sich neu, oder das Gateway hat sie
  noch nicht erreicht.
- **Konnte die Einstellungen nicht übernehmen**: Die Box hat einen Wert abgelehnt,
  oder ihr Neubau ist fehlgeschlagen. Ihre Meldung steht in der Zeile. Das Gateway
  versucht es später noch einmal.
- **Offline, übernimmt die Einstellungen danach**: Die Box antwortet nicht.
- **Nicht beigetreten**: Die Edge leitet die Box weiter, aber kein Administrator
  hat sie mit diesem Gateway verbunden. Das Gateway kann sie nicht ändern.

**Nur diese Box** öffnet die Box.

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

![Die Seite einer Box: ihre installierten Apps und die nur für sie festgelegten Werte.](@site/docs/img/edge-manage-box-de.png)

Die Seite einer Box beginnt mit ihren Apps, mit einer Schaltfläche zum Entfernen
jeder App, und der App-Suche, mit einer Schaltfläche zum Installieren bei jedem
Treffer.

Darunter stehen dieselben Optionen wie in **Einstellungen**, mit den Werten
dieser Box. Eine Änderung hier gilt nur für diese Box, anstelle des Werts für alle
Boxen. **Gemeinsamen Wert nehmen** nimmt sie zurück.

## Auf einer beigetretenen Box

Ein Administrator der Box findet die Seiten, deren Optionen das Gateway festlegt,
in der Seitenleiste unter **Vom Edge verwaltet**. Sie zeigen die aktuellen Werte
und können sie nicht ändern. Eine Zeile über jeder nennt das Gateway und führt zu
seiner Seite. Eine Änderung an der Seite vorbei lehnt die Box mit Status 409 ab.

Der Beitritt hängt nicht davon ab, ob das Gateway erreichbar ist. Solange es aus
ist, behält die Box ihre Werte, und sie bleiben gesperrt.

Zum Verlassen öffne Einstellungen, dann Mesh, und drücke neben dem Namen des
Gateways **Verlassen**. Die Box behält die Werte, die sie hat, und ihre
Administratoren können sie wieder ändern. Einem anderen Gateway desselben Clusters
tritt sie nicht von selbst bei.

## Was die Edge nicht kann

Jeder Aufruf der Seite geht durch den eigenen Tunnel der Box zur Box, und die Box
entscheidet. Sie antwortet nur, wenn der Aufruf das Tunnel-Token der Box enthält
und von dem Gateway kommt, dem die Box beigetreten ist.

Ein Gateway verwaltet eine Box nur, wenn all das zutrifft, und die Box prüft es:

- Ein Administrator der Box hat sie mit dem Gateway verbunden.
- Das Gateway steht im eigenen Netz der Box.
- Das Gateway ist keine offizielle LosOS-Edge.

Das Gateway kann nicht:

- Dateien von jemandem öffnen, weder in LosOS Cloud, LosOS Repos noch sonstwo;
- ein Passwort, einen zweiten Faktor oder den Wiederherstellungsschlüssel lesen;
- Personen anlegen, ändern oder entfernen;
- die Box löschen oder ihre Sicherungen ändern;
- eine Box halten, die es verlässt.

Eine veränderte Seite auf der Edge bekommt nicht mehr Zugriff, weil die Box jeden
Aufruf selbst prüft. Jede Änderung des Gateways schreibt die Box in ihr
Audit-Protokoll.
