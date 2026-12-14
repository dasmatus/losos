---
title: Super-duper-sicherer Nachrichtenmodus
sidebar_position: 4.61
slug: /manual/super-duper-secure-messaging
---

# Super-duper-sicherer Nachrichtenmodus

Super-duper-sicherer Nachrichtenmodus fügt [Chat](chat) eigene
SimpleX-Unterhaltungen hinzu, direkte wie Gruppenunterhaltungen, neben
deinen Matrix-Räumen und Direktnachrichten. Er ist optional; normaler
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
- **Privates Nachrichtenrouting.** Der Server des Empfängers erfährt nicht,
  mit welchem Server die Box spricht.
- **Verschlüsselt im Ruhezustand.** Die SimpleX-Datenbank auf der Box ist
  verschlüsselt (SQLCipher, zufälliger Schlüssel, an das TPM oder ohne
  TPM an den eigenen Schlüssel der Box gebunden, nie im Klartext abgelegt).
- **Keine Nachrichteninhalte im Log.** Nachrichteninhalte werden nie
  protokolliert; nichts berührt Synapse oder Matrix; von der Box geht
  nichts anderes aus als für SimpleX-Relays verschlüsselte Daten.

## Einschalten

Öffne **Einstellungen** > **Funktionen** und schalte **Super-duper-sicherer
Nachrichtenmodus** ein. Chat ist standardmäßig an; dieser Modus braucht
ihn.

Die Nix-Optionen, die auch unter **Einstellungen** > **Erweitert** gesetzt
werden können:

- `losos.superDuperSecureMessaging.enable` schaltet Super-duper-sicherer Nachrichtenmodus ein, wenn `losos.chat.enable` eingeschaltet ist.
- `losos.superDuperSecureMessaging.tor.enable` schickt jede Verbindung zu SimpleX-Relays durch Tor und bevorzugt `.onion`-Adressen; standardmäßig ist es eingeschaltet.
- `losos.superDuperSecureMessaging.tor.socksPort` setzt den SOCKS-Port von Tor auf dem Loopback-Interface der Box nur für simplex-chat; er ist `9065`.
- `losos.superDuperSecureMessaging.smpServers` listet SimpleX-SMP-Relay-Server, die statt der vorgegebenen Server von SimpleX verwendet werden; eine leere Liste behält die Vorgaben.
- `losos.superDuperSecureMessaging.suggestions.enable` zeigt einen Hinweis zu sensiblen Themen, wenn eine Unterhaltung sensibel aussieht; standardmäßig ist es eingeschaltet.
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

## Gruppen

Neben Direktunterhaltungen gibt es auch Gruppen. Erstell eine Gruppe, gib
ihr einen Namen und teile ihren Einladungslink mit den Leuten, die dazukommen
sollen; Nachrichten sind Ende-zu-Ende-verschlüsselt für jedes Mitglied;
Relay-Server können sie nicht lesen; Gruppen sind nur Text.

## Karte zu sensiblen Themen

Wenn eine Matrix-Unterhaltung, eine Direktnachricht oder ein Raum
sensibel aussieht, erscheint eine Karte über dem Eingabefeld; das
Eingabefeld bleibt benutzbar. Sie nennt den Grund, zum Beispiel „Das sieht
nach Steuerangaben aus“. Eine Schaltfläche, **Zu „Super-duper-sicherer
Nachrichtenmodus“ wechseln**, ist alles. Sie kann nicht weggeklickt
werden, nur umgeschaltet. Das einzige Mittel, sie auszuschalten, ist
`losos.superDuperSecureMessaging.suggestions.enable`, unter **Einstellungen** >
**Funktionen** oder **Einstellungen** > **Erweitert**.

Der Hinweis erscheint, wenn eine Unterhaltung sensibles anmutet:

- Steuern;
- Bankdaten oder Gehalt;
- personenbezogene Daten;
- Beschäftigung oder HR;
- Gesundheit;
- Passwörter;
- rechtlich vertrauliche Angelegenheiten wie NDAs (Geheimhaltungsvereinbarungen),
  Betriebsgeheimnisse, Insider-Informationen, Rechtsberatung, Vorstrafen,
  familiäre Angelegenheiten und besondere Kategorien personenbezogener
  Daten nach der DSGVO.

Die Prüfung läuft in deinem Browser, nie auf der Box; was du schreibst
oder empfängst, wird dafür nicht irgendwohin geschickt. Ein kleines
mehrsprachiges Modell, **multilingual-e5-small** (MIT-Lizenz, 118 MB),
wird einmal von der Box geholt und vom Browser aufbewahrt. Ist KI auf der
Box ausgeschaltet, entscheidet stattdessen eine Wortliste.

Umgeschaltet wird nur per Klick. Ein Klick schreibt eine Nachricht mit
einem Einladungslink in die Matrix-Unterhaltung für die anderen; nichts
wird verschoben, alte Nachrichten bleiben, wo sie sind.

## Grenzen

- Nur Text; keine Dateien; Anrufe bleiben in Matrix; normaler Chat ändert sich nicht.
- Kontakte werden nur durch einmalige Einladungen hinzugefügt; keine Telefonnummer, kein Benutzername, keine ID.
- SimpleX-Relays sind die vorgegebenen Server von SimpleX, sofern `losos.superDuperSecureMessaging.smpServers` eigene nennt.
- Alte Nachrichten werden nicht verschoben.
