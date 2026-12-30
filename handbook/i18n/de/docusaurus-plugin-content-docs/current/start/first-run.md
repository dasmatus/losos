---
title: Der erste Start
sidebar_position: 3
---

# Der erste Start

Wenn du die Adresse der Box zum ersten Mal öffnest, zeigen die Admin-Seiten
eine Einrichtung mit fünf Schritten, jeder auf einer eigenen Seite. Geh sie bald nach der Installation
durch, von einem Rechner in deinem eigenen Netzwerk aus. Wer den Assistenten
zuerst abschließt, dem gehört die Box. Sie läuft auch in einem Browser
[ohne JavaScript](../manual/without-javascript#setting-up-a-new-box).

## Schritt 1: Dieser Box vertrauen \{#step-1-trust-this-box}

Die Box liefert HTTPS mit einem Zertifikat aus, das sie selbst erstellt hat.
Dieses Zertifikat steht nicht in der Liste vertrauenswürdiger Zertifikate deines
Browsers, deshalb vertraut er ihm noch nicht. Alles nach diesem Schritt soll
über die verschlüsselte Verbindung laufen, auch das Passwort, das du gleich
festlegst. Deshalb bittet dich der Assistent, zuerst das Zertifikat zu
installieren.

<img src={require("@site/docs/img/wizard-step1-trust-de.png").default} alt="Schritt 1 des Assistenten: die Geräteauswahl, der Download des Zertifikats und wie du die Datei mit dem Bildschirm der Box vergleichst." width="520" />

1. Drück **Zertifikat herunterladen**. Die Datei heißt `losos-ca.crt`.
2. Vergleich die Datei mit dem **Bildschirm der Box**, der unter der Adresse
   den Fingerabdruck des Zertifikats zeigt. Der Assistent sagt, wo dein Gerät
   ihn anzeigt: unter Windows als *Fingerabdruck* auf der Registerkarte
   **Details**, auf dem Mac als *SHA-256* in der Schlüsselbundverwaltung und
   auf dem Handy in den Details des Zertifikats. Unter Linux startest du
   `openssl x509 -in losos-ca.crt -noout -fingerprint -sha256`.
3. Wenn beide übereinstimmen, füg die Datei als vertrauenswürdige
   Zertifizierungsstelle hinzu. Der Assistent nennt die Schaltflächen für
   dein Gerät. Wenn nicht, lösch die Datei und hör auf: Etwas anderes in
   deinem Netzwerk hat an Stelle der Box geantwortet.

:::note[Warum der Bildschirm und nicht die Seite]
Die Seite und die Datei kommen beide über eine Verbindung, die noch nicht
verschlüsselt ist. Was in deinem Netzwerk die Datei austauschen könnte,
könnte auch den Fingerabdruck auf der Seite austauschen. Was der Bildschirm der
Box zeigt, kann es nicht ändern. Läuft die Box ohne Monitor, schließ dafür
einmal einen an.
:::

Starte dann den Browser neu und öffne die Seite erneut unter
`https://<name>.local` oder `https://<address>`. Du kannst diesen Schritt
auch überspringen und später darauf zurückkommen. Wenn etwas schiefgeht,
siehe die Seite [Zertifikatswarnung](../troubleshooting/certificate-warning).

## Schritt 2: Ein Passwort für alles \{#step-2-one-password-for-everything}

Wähle einen **Anmeldenamen** und lege das **Passwort des Besitzers** fest.
Der Name ist kleingeschrieben: Er beginnt mit einem Buchstaben, danach
folgen Buchstaben, Ziffern, `.`, `_` oder `-`, höchstens 32 Zeichen. Das
Passwort braucht mindestens 12 Zeichen mit einem Kleinbuchstaben, einem
Großbuchstaben, einer Ziffer und einem Sonderzeichen wie `-` oder `!`. Der
Assistent hakt jede Regel ab, während du tippst. Du wirst der erste
Administrator der Box und meldest dich an den Admin-Seiten mit diesem Namen
und Passwort bei LosOS Login an, der Anmeldeseite der Box unter
`https://<box>/auth/`. Mit demselben Passwort meldest du dich bei LosOS Cloud
und LosOS Repos an.

<img src={require("@site/docs/img/wizard-step2-password-de.png").default} alt="Schritt 2 mit eingetipptem Anmeldenamen und Passwort: Jede der vier Passwortregeln wird abgehakt, sobald sie erfüllt ist." width="520" />

Der Schritt wartet, bis LosOS Cloud seinen eigenen ersten Start beendet hat,
was auf einer frischen Box ein paar Minuten dauert. Solange zeigt die Seite
„Warten, bis diese Box fertig gestartet ist“ und den Grund. Sie macht von
selbst weiter.

<img src={require("@site/docs/img/wizard-step2-waiting-de.png").default} alt="Schritt 2, während LosOS Cloud sich noch installiert: Die Seite sagt, worauf sie wartet, und macht von selbst weiter." width="520" />

## Schritt 3: Heb den Ersatzschlüssel auf \{#step-3-keep-the-spare-key}

:::warning[Der Ersatzschlüssel erscheint nur einmal]
Die Seite zeigt einmal den
**Ersatz-Admin-Schlüssel**: 64 Zeichen, mit den Schaltflächen **Schlüssel
kopieren** und **Drucken**. Druck ihn aus oder schreib ihn auf und bewahre
ihn getrennt von der Box auf. Er meldet dich an den Admin-Seiten an, wenn LosOS
Login nicht antwortet. Die Seite kann ihn nicht noch einmal anzeigen. Siehe
[Anmeldung und der Ersatzschlüssel](../manual/sign-in-and-spare-key).
:::

Unter dem Schlüssel steht **Dein Konto in LosOS Cloud**: das Konto, das du
in den Apps für Computer und Handy eingibst, mit dem Passwort, das du gerade
festgelegt hast.

<img src={require("@site/docs/img/wizard-step3-spare-key-de.png").default} alt="Schritt 3: der Ersatz-Admin-Schlüssel mit Schlüssel kopieren und Drucken, darunter dein Konto in LosOS Cloud." width="520" />

## Schritt 4: Füge einen Passkey hinzu \{#step-4-add-a-passkey}

Ein **Passkey** meldet dich auf diesem Gerät mit Gesicht, Fingerabdruck oder
Bildschirmsperre an. **Passkey erstellen** legt einen an, **Jetzt nicht**
lässt ihn weg. Du kannst ihn auch später in den Sicherheitseinstellungen
hinzufügen. Die Apps auf Handy und Computer nutzen weiter das Passwort.
Browser erstellen Passkeys nur auf verschlüsselten Seiten. Auf einer Seite,
die über einfaches http geöffnet ist, sagt der Schritt deshalb, dass ein
Passkey warten kann.

<img src={require("@site/docs/img/wizard-step4-passkey-de.png").default} alt="Schritt 4: Zurück, Jetzt nicht und Passkey erstellen." width="520" />

## Schritt 5: Fast geschafft \{#step-5-nearly-home}

Der Assistent meldet dich mit dem Namen und dem Passwort aus Schritt 2 bei
LosOS Login an, du tippst also nichts mehr. Auf einer neuen Box startet
LosOS Login erst, wenn das Passwort gesetzt ist, und die Seite wartet mit
einem Hinweis darauf. Dann erscheint hinter der Karte dein Desktop, schon
angemeldet: die Übersicht der Admin-Seiten mit deinem Namen in der oberen
Leiste. **Los geht's** vergrößert ihn auf das ganze Fenster. Ab hier geht
es weiter unter [Die Admin-Seiten](../manual/admin-pages).

![Schritt 5: der angemeldete Desktop hinter der Karte mit „Willkommen zu Hause“ und „Du bist als matus angemeldet“ sowie Zurück und Los geht's.](@site/docs/img/wizard-step5-desktop-de.png)

Lädst du die Seite in diesem Schritt neu, fragt sie noch einmal nach dem
Passwort, weil sie es nirgends speichert. LosOS Login meldet nur über https
an. Auf einer Seite, die über einfaches http geöffnet ist, hat die Karte
eine Schaltfläche **Anmelden**, die die verschlüsselte Seite öffnet, auf der
du dein Passwort eingibst. Der Browser warnt vielleicht zuerst vor dem
Zertifikat. **Los geht's** bleibt auf der http-Seite, angemeldet mit dem
Ersatzschlüssel. Eine Box ohne LosOS Login öffnet sich ebenfalls mit dem
Ersatzschlüssel.

Beim ersten Mal öffnet sich über der Übersicht eine kurze Tour. Jeder
Schritt zeigt ein kleines bewegtes Bild der Seite mit dem Eintrag in der
Seitenleiste, unter dem die jeweilige Funktion liegt. Jede Box hat sechs
Schritte: die Übersicht, weitere Apps hinzufügen, den Speicher,
das Verleihen der Box in der Nacht, das nächtliche Update und wo du die Tour
wiederfindest. Die Tour prüft, was die Box sonst noch hat, und fügt für
jedes einen Schritt hinzu: Office, LosOS Repos, Arbeitsspeicher für
KI-Modelle verleihen, einen Namen, über den man sie bezahlt, Chat und
Anrufe, Mit KI bauen, Profilbilder und Leute hinzufügen. Eine Box
ohne all das zeigt die sechs Schritte.
**Tour überspringen** schließt sie, und dieser Browser öffnet sie nicht
mehr von selbst. **Tour starten** unter Einstellungen, Über oder im Menü unter
deinem Namen öffnet sie wieder.

Die Leute, die du hinzufügst, bekommen bei ihrer ersten Anmeldung eine
eigene Tour, in der es nicht um den Betrieb der Box geht: eine Begrüßung,
dann einen Schritt für alles von Office, LosOS Repos, Chat und Anrufen,
Profilbildern und dem eigenen Passwort, was diese Box hat und sie öffnen
dürfen, und zuletzt, wo sie die Tour wiederfinden. Sie gilt für jede
Person einzeln, wer sie überspringt, überspringt sie also nicht für die
nächste. Ohne JavaScript öffnet **Tour starten** im Menü unter deinem
Namen dieselben Schritte als Liste von Links.

![Der erste Schritt der Tour über der Übersicht: ein Bild der Seite mit der Begrüßung, den letzten Dateien, einer schnellen Nachricht, den offenen Pull-Requests und den zugewiesenen Aufgaben, „1 von 8“ sowie Tour überspringen und Weiter.](@site/docs/img/tour-de.png)
