---
title: Webseite der Edge
sidebar_position: 6.5
mdx:
  format: md
---

# Webseite der Edge

Ein lokales Edge-Gateway hat unter `/manage/` eine Webseite für die Leute, die
es betreuen. Sie hält einen Satz Einstellungen und eine Liste der Personen für alle Boxen, die dem Gateway
beigetreten sind, zeigt, wie weit jede Box damit ist, und installiert oder
entfernt Apps auf einer Box. Die offiziellen LosOS-Edges haben diese Seite
nicht, und eine Box lehnt es ab, von einer verwaltet zu werden.

Eine Box tritt bei, wenn ein Administrator sie auf ihrer Mesh-Seite mit dem
Gateway verbindet. Ab dann verwaltet das Gateway sie. Einen eigenen Schalter
dafür gibt es nicht: Eine Box, die nicht verwaltet werden soll, verlässt das
Gateway.

Auch sonst muss zum Beitreten nichts eingeschaltet sein. Die Box öffnet eine
Verbindung zum Gateway, und durch sie kommen nur die Aufrufe des Gateways. Erst
**Auch von außerhalb erreichbar** veröffentlicht die Namen der Box, und dieser
Schalter bleibt, wie du ihn gesetzt hast. Bis das Gateway die Box aufgenommen
hat, behält sie ihre eigenen Einstellungen, und ihre Mesh-Seite sagt, worauf sie
wartet.

## Einschalten

Setze auf der Edge `losos.edgeGateway.manage.enable`. Von selbst ist es auf einem
Gateway an, das die Boxen seines eigenen Netzes aufnimmt
(`losos.edgeGateway.lan.openEnrolment`), also auch auf einem
[Edge-Gateway-Rechner](edge-federation.md). Eine offizielle LosOS-Edge
(`losos.edgeGateway.official.cluster`) kann es nicht einschalten: Die
Konfiguration lässt sich dann nicht bauen.

Die Seite antwortet unter der Adresse der Edge im lokalen Netz, unter der
die Boxen sie finden, zum Beispiel `http://<edge>.local:8443/manage/`.

## Ersteinrichtung {#first-time-setup}

![Der erste Schritt der Einrichtung, der nach dem Code auf dem Bildschirm des Gateways fragt.](@site/docs/img/edge-setup-de.png)

Ein Gateway ohne Administrator öffnet statt der Anmeldung seine Einrichtung. Sie
hat fünf Schritte:

1. **Der Code auf dem Bildschirm des Gateways.** Acht Zeichen, angezeigt mit der
   Adresse der Seite. Eine Edge ohne Bildschirm hat den Code in
   `/var/lib/losos-registrar/setup-code`.
2. **Der erste Administrator**, ein Name und ein Passwort.
3. **Eine Authenticator-App.** Scanne den QR-Code und tippe die sechs Ziffern
   ein. Auch jede spätere Anmeldung fragt danach.
4. **Der Verwaltungsschlüssel.** Die Seite übergibt ihn dem Browser wie ein neues
   Passwort, also bietet der Browser oder ein Passwortmanager an, ihn unter dem
   Namen `manage-key` zu speichern. Du kannst ihn auch kopieren oder ausdrucken.
5. **Deine Boxen** und wie sie sich verbinden.

Nur wer den Bildschirm des Gateways lesen kann, kann es einrichten. Als Erster im
Netz zu sein reicht nicht. Der Code gilt nicht mehr, sobald es einen
Administrator gibt, und nach dreißig falschen Codes innerhalb von zwei Minuten
nimmt das Gateway fünf Minuten lang keinen an. Danach steht auf dem Bildschirm,
wer das Gateway wann eingerichtet hat. Wenn du nicht weißt, wer das war, melde
dich mit dem Verwaltungsschlüssel vom Bildschirm an und entferne diesen
Administrator.

Die Seite läuft über einfaches `http`, also gehen Code, Passwort und Schlüssel
unverschlüsselt durch das lokale Netz. Richte das Gateway in einem Netz ein, dem
du vertraust.

Wenn du die Seite nach Schritt 2 schließt, melde dich mit dem neuen Namen an. Das
Gateway zeigt den QR-Code so lange, bis ein Code aus der App einmal gepasst hat.

### Der Verwaltungsschlüssel {#the-manage-key}

Den Verwaltungsschlüssel erzeugt die Edge beim ersten Start: 64 Zeichen, `0` bis
`9` und `a` bis `f`, abgelegt in `/var/lib/losos-registrar/manage-key`. Wer ihn
hat, kann die Seite benutzen, also bewahre ihn bei deinen anderen
Admin-Passwörtern auf. Ein Edge-Gateway-Rechner zeigt ihn nach der Einrichtung
auf seinem Bildschirm; eine Konsolenanmeldung hat er nicht. Um den Schlüssel auf
einer einfachen Edge zu wechseln, lösche die Datei und starte den Registrar neu.
Die Edge erzeugt einen neuen, und der alte gilt nicht mehr.

Skripte können dasselbe über GraphQL unter `POST /manage/api/graphql`, mit dem
Verwaltungsschlüssel oder einer Sitzung als Bearer-Token: Boxen, Statistik und Einstellungen lesen,
die Einstellungen aller Boxen (`fleetSet`) oder einer Box (`fleetBoxSet`) ändern,
Personen und Anmelderegeln lesen und ändern (`people`, `personAdd`),
Uplink und Cluster setzen und eine Box vergessen. Apps auf einer Box und die
signierte Einstellungsdatei laufen über die JSON-Routen, die auch die Seite
aufruft.

## Anmelden

Ein Administrator des Gateways meldet sich mit Name, Passwort und dem
sechsstelligen Code einer Authenticator-App an. Die erste Anmeldung zeigt einen
QR-Code für die App. Eine Sitzung endet nach zwei Stunden ohne Benutzung,
spätestens nach zwölf Stunden, beim Neustart des Gateways und mit **Abmelden** in
der Seitenleiste. Die Seite behält sie nur im Browser-Tab, also meldet auch das
Schließen des Tabs dich ab.

Nach dreißig falschen Passwörtern oder Codes innerhalb von zwei Minuten lehnt das
Gateway diesen Namen fünf Minuten lang ab.

**Verwaltungsschlüssel verwenden** öffnet die Seite ohne Namen, wenn niemand mehr
das Passwort oder das Telefon hat. Wird der letzte Administrator entfernt, öffnet
die Seite wieder die Ersteinrichtung, mit einem neuen Code.

Sagt die Edge, sie kenne den Schlüssel nicht, ist er vertippt oder wurde
gewechselt. Sagt sie, sie verwalte keine Boxen, ist
`losos.edgeGateway.manage.enable` aus.

## Administratoren \{#administrators}

**Administratoren** zeigt, wer sich mit Namen anmelden darf.

- **Administrator hinzufügen** nimmt einen Namen und ein Passwort. Gib beides der
  Person; die App richtet sie bei der ersten Anmeldung selbst ein.
- **Neues Passwort** meldet die Person auch ab. Wähle **Authenticator-App neu
  einrichten**, wenn sie das Telefon mit der App verloren hat.
- **Entfernen** meldet die Person ab und nimmt ihren Namen von der Liste.

Es gibt nur eine Art von Administrator. Jeder kann jede Einstellung und jeden
anderen Administrator ändern. Die Liste liegt auf dem Gateway in
`/var/lib/losos-registrar/admins.json`, die Passwörter darin als argon2id-Hashes.
Sie gehört nur zu diesem Gateway: Die [Personen der Boxen](#people) sind eine
eigene Liste.

### Mit dem Passkey einer Box anmelden \{#passkey}

Die Seite des Gateways läuft in deinem Netzwerk über einfaches http, und Browser
bieten Passkeys nur über https an. Eine Box hat https und vielleicht schon deinen
Passkey, deshalb lässt das Gateway die Box sagen, wer du bist.

1. Melde dich am Gateway mit Name, Passwort und Code an.
2. Drücke unter **Administratoren** auf den Namen einer Box mit **verwenden**, auf
   der du ein Konto hast. Dein Konto dort braucht einen Passkey oder eine
   Authenticator-App.
3. Die Anmeldung der Box öffnet sich. Verwende deinen Passkey und drücke dann
   **Weiter**.

Danach hat das Anmeldeformular eine Schaltfläche **Deinen Passkey auf … verwenden**
mit dem Namen dieser Box. Passwort und Code funktionieren weiterhin, etwa wenn die
Box ausgeschaltet ist. **Nicht mehr verwenden** beendet die Verknüpfung, ebenso ein
neues Passwort mit **Authenticator-App neu einrichten**.

Das Gateway erfährt den Namen deines Kontos auf der Box und sonst nichts. Die Box
antwortet nur dem Gateway, mit dem sie verbunden ist, und jede Antwort gilt einmal,
höchstens zehn Minuten lang. Sie unterschreibt die Antwort mit dem Geheimnis, mit
dem sie sich registriert hat. Nach einer neuen Registrierung musst du die Box also
neu verknüpfen. Ein Administrator einer Box kann sich dort als jede Person anmelden.
Verknüpfe deshalb nur eine Box, deren Administratoren auch das Gateway verwalten
dürfen.

Dein Browser muss im selben Netzwerk sein wie die Box, die er unter ihrem Namen mit
`.local` öffnet.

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

Solange die Boxen in keinem Mesh sind, bieten **Boxen** und **Einstellungen** an,
mit allen auf einmal beizutreten. **Nicht jetzt** blendet das Angebot aus, bis
sich eine weitere Box verbindet. Eine Box, die noch den Namen hat, mit dem alle
anfangen, bekommt zuerst einen eigenen.

## Personen \{#people}

**Personen** zeigt, wer sich an den Boxen anmelden darf und welche Regeln für die
Anmeldung gelten. Jede Änderung geht sofort an alle Boxen, auch an eine, die
gerade aus ist oder später beitritt.

- Zum Hinzufügen einer Person gehören Name, Passwort und Rolle, wie auf einer Box.
- Zugriff ändern, Passwort ändern und Entfernen wirken wie auf einer Box, nur auf
  allen.
- **Sperren** verhindert jede Anmeldung der Person, bis du die Sperre aufhebst.
- Nach dem Zurücksetzen der zweiten Faktoren richtet die Person Authenticator-App
  und Passkeys an jeder Box neu ein.
- Eigene Rollen, die Zwei-Faktor-Regel, die Gültigkeit eines Passworts und die
  Regeln für neue Passwörter sind auf jeder Box gleich. Bis du sie hier speicherst,
  behält jede Box ihre eigenen.

Eine Box, die beitritt, behält ihre Konten. Sie stehen unter **Nur auf einer
Box**. **Auf jede Box übernehmen** macht ein solches Konto zu einem des Gateways:
Die Person meldet sich überall mit ihrem jetzigen Passwort an. Hat eine andere Box
ein Konto mit demselben Namen, wird es zum selben Konto und übernimmt dasselbe
Passwort. Prüfe also zuerst, dass beide derselben Person gehören. Ein Konto, das
nur eine Box hat, entfernst du, indem du es auf jede Box übernimmst und dann
entfernst.

Vier Dinge bleiben auf jeder Box:

- Wer eine Box übernommen hat, behält dort sein Konto, was auch immer sich am
  Gateway ändert.
- Name, Bild und Profilseite legt eine Person auf jeder Box fest.
- Authenticator-Apps und Passkeys werden auf jeder Box eingerichtet.
- Ein Moderator einer Box kann dort weiterhin jemanden stummschalten oder sperren.

Eine Person kann ihr Passwort an jeder Box ändern. Die Box gibt dem Gateway den
argon2id-Hash des neuen Passworts, und das Gateway schickt ihn an die anderen
Boxen. Die Boxen eines Gateways vertrauen einander also bei der Anmeldung: Ein
Administrator, der eine Box beherrscht, kann ein Passwort setzen, das an allen
gilt. Verbinde nur Boxen eines Haushalts oder einer Firma mit einem Gateway.

Die Liste liegt auf dem Gateway in `/var/lib/losos-registrar/people.json`, lesbar
nur für den Registrar. Die Administratoren des Gateways sind eine eigene Liste und
können sich mit diesem Konto nicht an einer Box anmelden.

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
in der Seitenleiste unter **Vom Edge verwaltet**, auch Benutzer. Sie zeigen die aktuellen Werte
und können sie nicht ändern. Eine Zeile über jeder nennt das Gateway und führt zu
seiner Seite. Bei jeder gesperrten Option steht, dass sie auf dem Gateway
festgelegt wird, und diese Zeile ist ein Link zu derselben Option dort, schon
geöffnet und markiert. Eine Änderung an der Seite vorbei lehnt die Box mit Status
409 ab.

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
- einen zweiten Faktor, den Wiederherstellungsschlüssel oder ein Passwort lesen:
  Von den Personen, die es führt, bekommt es den argon2id-Hash, nie das Passwort;
- das Konto der Person ändern oder entfernen, die die Box übernommen hat;
- die Box löschen oder ihre Sicherungen ändern;
- eine Box halten, die es verlässt.

Eine veränderte Seite auf der Edge bekommt nicht mehr Zugriff, weil die Box jeden
Aufruf selbst prüft. Jede Änderung des Gateways schreibt die Box in ihr
Audit-Protokoll.

## Wer was geändert hat \{#who-changed-what}

Die Mesh-Seite einer Box listet unter **Vom Edge-Gateway geändert** die letzten
500 Änderungen ihres Gateways: jede Option mit ihrem neuen Wert, jeden Aufruf, der
eine App installiert oder entfernt, die Zeit und den Namen des Administrators, der
es getan hat. Bei einer Änderung mit dem Verwaltungsschlüssel steht das dabei. Die
Liste bleibt, nachdem die Box das Gateway verlassen hat.

Die Box führt die Liste selbst, in `/var/lib/losos/gateway-log.json`, und das
Gateway kann sie weder lesen noch bearbeiten. Der Name in einem Eintrag ist der,
den das Gateway geschickt hat, also ist die Liste so zuverlässig wie das Gateway.
