---
title: Super-duper-sicherer Nachrichtenmodus
sidebar_position: 4.61
slug: /manual/super-duper-secure-messaging
---

# Super-duper-sicherer Nachrichtenmodus

Super-duper-sicherer Nachrichtenmodus (SDSMM) fügt [Chat](chat) eigene
SimpleX-Unterhaltungen hinzu, direkte wie Gruppenunterhaltungen, neben
deinen Matrix-Räumen und Direktnachrichten. Er ist standardmäßig an; normaler
Chat ändert sich nicht. Zunächst nur Text: keine Dateien; Anrufe bleiben
in Matrix.

## Was er garantiert

- **Keine Benutzerkennungen.** Keine Telefonnummer, kein Benutzername,
  keine ID; Kontakte werden nur durch einen einmaligen Einladungslink
  oder seinen QR-Code hinzugefügt, der über einen anderen Kanal geschickt
  wird.
- **Double-Ratchet-Ende-zu-Ende-Verschlüsselung.** Mit Post-Quantum-Schutz;
  Relay-Server (SMP) können Nachrichten nicht lesen.
- **Tor standardmäßig.** Jede Verbindung zu SimpleX-Relays geht über Tor;
  `.onion`-Adressen der Relays werden bevorzugt; kein Relay sieht die
  IP-Adresse der Box.
- **Privates Nachrichtenrouting.** Der Server des Empfängers sieht nicht, mit
  welchem Server die Box sich verbindet.
- **Verschlüsselt im Ruhezustand.** Die SimpleX-Datenbank auf der Box ist
  verschlüsselt (SQLCipher, zufälliger Schlüssel, an das TPM oder ohne
  TPM an den eigenen Schlüssel der Box gebunden, nie im Klartext abgelegt).
- **Keine Nachrichteninhalte im Log.** Nachrichteninhalte werden nie
  protokolliert; nichts läuft über Synapse oder Matrix; von der Box geht
  nichts anderes aus als für SimpleX-Relays verschlüsselte Daten.

## Ausschalten

Er ist überall an, wo Chat an ist. Zum Ausschalten öffne **Einstellungen** >
**Funktionen** und schalte **Super-duper-sicherer Nachrichtenmodus** aus.

Die Nix-Optionen, die auch unter **Einstellungen** > **Erweitert** gesetzt
werden können:

- `losos.superDuperSecureMessaging.enable` lässt Super-duper-sicherer Nachrichtenmodus laufen, solange `losos.chat.enable` an ist; standardmäßig an.
- `losos.superDuperSecureMessaging.tor.enable` schickt jede Verbindung zu SimpleX-Relays durch Tor und bevorzugt `.onion`-Adressen; standardmäßig ist es eingeschaltet.
- `losos.superDuperSecureMessaging.tor.socksPort` setzt den SOCKS-Port von Tor auf dem Loopback-Interface der Box nur für simplex-chat; er ist `9065`.
- `losos.superDuperSecureMessaging.smpServers` listet SimpleX-SMP-Relay-Server, die statt der vorgegebenen Server von SimpleX verwendet werden; eine leere Liste behält die Vorgaben.
- `losos.superDuperSecureMessaging.suggestions.enable` zeigt den Hinweis auf Vertraulichkeit, wenn eine Unterhaltung etwas enthält, das das Gesetz vertraulich zu halten verlangt; standardmäßig ist es eingeschaltet.
- `losos.superDuperSecureMessaging.port` setzt den WebSocket-API-Port von simplex-chat auf dem Loopback-Interface; er ist `5225`.

## Tor ausschalten

:::warning[Relays sehen die IP-Adresse der Box]
Wenn `losos.superDuperSecureMessaging.tor.enable` auf `false` steht, gehen
Verbindungen zu SimpleX-Relays nicht mehr durch Tor, und die Relays sehen
dann die IP-Adresse der Box. Tor auszuschalten ist möglich, wird aber
nicht empfohlen.
:::

## Einen Kontakt hinzufügen

Unter **Super-duper-sicherer Nachrichtenmodus** in der Liste der
Unterhaltungen beginnst du eine neue Unterhaltung. Zwei Möglichkeiten:

- **Einladung erstellen:** die Box erstellt eine einmalige Einladung und
  zeigt sie als Link oder QR-Code; schick sie der anderen Person über
  einen Kanal, dem du vertraust; sie funktioniert einmal.
- **Einladung einfügen:** füge einen Link ein, den du bekommen hast.

![Der Dialog für einen neuen SDSMM-Chat in Chat mit QR-Code, Einmal-Einladungslink und Kopieren-Schaltfläche.](@site/docs/img/chat-super-duper-secure-invite.png)

## Gruppen

Neben Direktunterhaltungen gibt es auch Gruppen. Erstell eine Gruppe, gib
ihr einen Namen und teile ihren Einladungslink mit den Leuten, die dazukommen
sollen; Nachrichten sind Ende-zu-Ende-verschlüsselt für jedes Mitglied;
Relay-Server können sie nicht lesen; Gruppen sind nur Text.

## Hinweis auf Vertraulichkeit

Enthält eine Matrix-Unterhaltung (eine Direktnachricht oder ein Raum) etwas,
das das Gesetz vertraulich zu halten verlangt,
erscheint über dem Nachrichtenfeld ein Hinweis. Sein Titel lautet „Das Gesetz
verlangt, dass das vertraulich bleibt“, darunter stehen der Grund und das
Gesetz, das es verlangt. Du kannst weiter schreiben, aber **Senden**, Anhänge
und Sprachnachrichten bleiben gesperrt, bis du eines davon tust:

- **Zu SDSMM wechseln** verlegt die Unterhaltung dorthin.
- **Das ist nicht vertraulich** gibt das Nachrichtenfeld für den Text frei, der
  den Hinweis ausgelöst hat. Der nächste Text wird wieder geprüft.
- Formuliere den Text im Nachrichtenfeld um oder lösche ihn, dann verschwindet
  der Hinweis.

Die Assistenten von LosOS Tag kennen die Prüfung und wissen, worauf sie achtet.
Sie sollen solche Angaben aus ihren Antworten und ihren Überlegungen
heraushalten. Was ein Assistent schreibt, löst den Hinweis nicht aus.

Abschalten lässt sich der Hinweis mit
`losos.superDuperSecureMessaging.suggestions.enable` unter **Einstellungen** >
**Funktionen** oder **Einstellungen** > **Erweitert**.

Nach dem Wechsel hat die Matrix-Unterhaltung in diesem Browser kein
Nachrichtenfeld mehr. Ihre Nachrichten bleiben lesbar, und eine Schaltfläche
darunter führt zur Unterhaltung in SDSMM.

Wessen Recht er nennt, hängt von der Zeitzone des Browsers ab. In der Slowakei
nennt er die slowakischen Gesetze unten. Im übrigen EWR (die EU, Island,
Liechtenstein und Norwegen) nennt er nur EU-Recht wie die DSGVO. Überall
sonst, die Schweiz eingeschlossen, geht aus der Zeitzone nicht hervor, welches
Recht gilt: Sein Titel lautet dann „Das muss nach dem Gesetz meist vertraulich
bleiben“, und der Grund nennt die Pflicht (ärztliche Schweigepflicht,
Bankgeheimnis, Geschäftsgeheimnis) ohne ein Gesetz zu zitieren.

Die Gründe, die er erkennt, und das Recht, das er in der Slowakei nennt:

| Grund | Das Gesetz, das er nennt |
| --- | --- |
| Gesundheit | Art. 9 DSGVO; Krankenakten nach Gesetz Nr. 576/2004 |
| Orientierung, Religion, Politik, Gewerkschaft, Herkunft, Genetik | Art. 9 DSGVO |
| Vorstrafen | Art. 10 DSGVO; Gesetz Nr. 330/2007 über das Strafregister |
| Ausweisnummern, die Geburtsnummer | Art. 87 DSGVO; § 78 des Gesetzes Nr. 18/2018 |
| Karten- und Kontodaten | DSGVO; Bankgeheimnis, § 91 des Gesetzes Nr. 483/2001 |
| Steuersachen | Steuergeheimnis, § 11 des Gesetzes Nr. 563/2009 |
| Anwaltliche Schweigepflicht, Geschäftsgeheimnisse, NDAs | § 23 des Gesetzes Nr. 586/2003; § 17 Handelsgesetzbuch; EU-Richtlinie 2016/943 |
| Insiderinformationen | EU-Marktmissbrauchsverordnung Nr. 596/2014 |
| Passwörter und Zugangscodes | Art. 32 DSGVO; Cybersicherheitsgesetz Nr. 69/2018 |

Die Entscheidung wird in deinem Browser getroffen, nie auf der Box; was du
tippst oder bekommst, wird zur Prüfung nirgends hingeschickt. Zuerst laufen
exakte Prüfungen: eine Karten- oder IBAN-Nummer mit gültigen Prüfziffern, eine
gültige Geburtsnummer, ein Passwort samt Wert, eine genannte NDA. Jeden anderen
Text ab drei Wörtern, Namen nach einem @ und Links nicht mitgezählt, prüft ein kleines mehrsprachiges Modell, **multilingual-e5-small**
(MIT-Lizenz, 118 MB), das der Browser einmal von der Box lädt und behält. Es
vergleicht die Nachricht mit beschrifteten Beispielen auf Englisch, Deutsch
und Slowakisch und zeigt den Hinweis nur, wenn die Nachricht den Beispielen
eines Grundes klar ähnlicher ist als alltäglichem Plaudern. Auf zwei Kernen
braucht es etwa 20 ms pro Nachricht. Auf dem Testsatz des Projekts erkannte es
95 von 108 Nachrichten mit Grund und markierte 2 von 104 alltäglichen. Ist die
KI auf der Box aus, laufen nur die exakten Prüfungen.

Umgeschaltet wird nur per Klick. Ein Klick schreibt eine Nachricht mit
einem Einladungslink in die Matrix-Unterhaltung für die anderen; nichts
wird verschoben, alte Nachrichten bleiben, wo sie sind.

## Grenzen

- Nur Text; keine Dateien; Anrufe bleiben in Matrix; normaler Chat ändert sich nicht.
- Kontakte werden nur durch einmalige Einladungen hinzugefügt; keine Telefonnummer, kein Benutzername, keine ID.
- SimpleX-Relays sind die vorgegebenen Server von SimpleX, sofern `losos.superDuperSecureMessaging.smpServers` eigene nennt.
- Alte Nachrichten werden nicht verschoben.
