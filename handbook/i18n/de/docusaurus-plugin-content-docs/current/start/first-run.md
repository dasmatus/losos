---
title: Der erste Start
sidebar_position: 3
---

# Der erste Start

Wenn du die Adresse der Box zum ersten Mal öffnest, zeigen die Admin-Seiten
eine Einrichtung mit fünf Schritten, jeder auf einer eigenen Seite. Geh sie bald nach der Installation
durch, von einem Rechner in deinem eigenen Netzwerk aus. Wer den Assistenten
zuerst abschließt, dem gehört die Box.

## Schritt 1: Dieser Box vertrauen \{#step-1-trust-this-box}

Die Box liefert HTTPS mit einem Zertifikat aus, das sie selbst erstellt hat.
Dein Browser hat dieses Zertifikat noch nie gesehen und vertraut ihm deshalb
noch nicht. Alles nach diesem Schritt soll über die verschlüsselte
Verbindung laufen, auch das Passwort, das du gleich festlegst. Deshalb bittet
dich der Assistent, zuerst das Zertifikat zu installieren.

<img src={require("@site/docs/img/wizard-step1-trust-de.png").default} alt="Schritt 1 des Assistenten: die einzeiligen Installer für macOS, Linux und Windows, der Download des Zertifikats und der Fingerabdruck zum Vergleichen." width="520" />

Am schnellsten geht es mit einer Zeile im Terminal, angezeigt für den
Rechner, an dem du sitzt:

```bash title="macOS und Linux"
curl -fsSL http://<address>/setup/trust.ts | node
```

```powershell title="Windows (PowerShell)"
irm http://<address>/setup/trust.ps1 | iex
```

Was diese Zeile tut und was nicht:

- Sie fügt **ein Zertifikat** zu den Speichern hinzu, die deine Browser
  lesen, nur für deinen Benutzer: dem Anmelde-Schlüsselbund unter macOS, dem
  Speicher für vertrauenswürdige Stammzertifizierungsstellen des Benutzers
  unter Windows, den NSS-Speichern, die Chrome und Firefox unter Linux
  verwenden. Sie installiert keine Software und fragt nie nach
  Administratorrechten. Wenn du diesen einen Eintrag löschst, ist alles
  rückgängig gemacht.
- Sie kommt **von der Box, in deinem eigenen Netzwerk**, nicht aus dem
  Internet. Sie ist kurz, und du kannst den Link in einem Tab öffnen und sie
  vorher lesen.
- Sie gibt den **Fingerabdruck** des Zertifikats aus, den du mit dem auf der
  Seite des Assistenten vergleichst.
- macOS fragt einmal nach deinem Kontopasswort. Es fragt der
  Schlüsselbund, nicht das Skript. Windows zeigt einen eigenen Dialog
  „Dieses Stammzertifikat installieren?“.

:::note[Das Zertifikat auf dem Handy]
Handys haben kein Terminal. Lade auf einem Handy `losos-ca.crt` von derselben
Seite herunter und füge es in den Einstellungen des Handys als
vertrauenswürdiges Zertifikat hinzu. Auf einem Rechner kannst du dasselbe
von Hand machen.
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
`https://<box>/auth/`. Dasselbe Passwort öffnet LosOS Cloud und LosOS Repos.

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
ihn getrennt von der Box auf. Er öffnet die Admin-Seiten, wenn LosOS Login
nicht antwortet. Die Seite kann ihn nicht noch einmal anzeigen. Siehe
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
Passwort, weil sie es nirgends speichert. Auf einer Seite, die über
einfaches http geöffnet ist, oder auf einer Box ohne LosOS Login sagt der
Assistent das, und der Browser bleibt stattdessen mit dem
Ersatzschlüssel angemeldet.

Beim ersten Mal öffnet sich über der Übersicht eine kurze Tour. Jeder
Schritt zeigt ein kleines bewegtes Bild der Seite mit dem Eintrag in der
Seitenleiste, unter dem die jeweilige Funktion liegt. Jede Box hat sechs
Schritte: die Apps von LosOS Cloud, weitere Apps hinzufügen, den Speicher,
das Verleihen der Box in der Nacht, das nächtliche Update und wo du die Tour
wiederfindest. Die Tour fragt die Box, was sie sonst noch hat, und fügt für
jedes einen Schritt hinzu: Office, LosOS Repos, Arbeitsspeicher für
KI-Modelle verleihen, einen Namen, über den man sie bezahlt, Chat und
Anrufe, Mit KI bauen, Profilbilder und Leute hinzufügen. Eine Box
ohne all das zeigt die sechs Schritte.
**Tour überspringen** schließt sie, und dieser Browser öffnet sie nicht
mehr von selbst. **Tour starten** unter Einstellungen, Über oder im Menü
unter deinem Namen holt sie zurück.

Die Leute, die du hinzufügst, bekommen bei ihrer ersten Anmeldung eine
eigene Tour, in der es nicht um den Betrieb der Box geht: eine Begrüßung,
dann einen Schritt für alles von Office, LosOS Repos, Chat und Anrufen,
Profilbildern und dem eigenen Passwort, was diese Box hat und sie öffnen
dürfen, und zuletzt, wo sie die Tour wiederfinden. Sie gilt für jede
Person einzeln, wer sie überspringt, überspringt sie also nicht für die
nächste. Ohne JavaScript öffnet **Tour starten** im Menü unter deinem
Namen dieselben Schritte als Liste von Links.

![Der erste Schritt der Tour über der Übersicht: ein Bild der Seite mit den sechs Apps von LosOS Cloud, „1 von 6“ sowie Tour überspringen und Weiter.](@site/docs/img/tour-de.png)
