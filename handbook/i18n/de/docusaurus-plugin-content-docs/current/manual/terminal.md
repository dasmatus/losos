---
title: Der Terminal-Client
sidebar_position: 10
slug: /manual/terminal
---

# Der Terminal-Client

![Die Übersicht im Browser; der Terminal-Client zeigt dieselben Bereiche.](@site/docs/img/overview-de.png)

`losos` ist ein Terminalprogramm, das eine Box von einem anderen Rechner aus
verwaltet. Es zeigt dieselben Bereiche wie die Admin-Seiten, mit denselben
Worten und Farben, und braucht kein SSH, weil die Box keines hat.

Es meldet sich mit LosOS Login an, der eigenen Anmeldung der Box, so wie die
Admin-Seiten, LosOS Cloud und LosOS Repos. Du gibst es im Browser frei. Danach
handelt das Terminal als du: deine Rolle und die Teile der Box, die dir
gegeben wurden. Es gibt kein eigenes Terminal-Passwort und kein Zugangstoken
zum Abschreiben aus dem Bereich Zugriffstokens.

Es läuft auf 64-Bit-x86-Linux.

## Den Client installieren

Die [LosOS-App](offline-and-installing#set-up-from-the-app) installiert ihn
für dich. Von Hand geht es so:

```sh
tag=$(curl -fsSL 'https://api.github.com/repos/dasmatus/losos/releases?per_page=1' | sed -n 's/.*"tag_name": "\([^"]*\)".*/\1/p')
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag"
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag.sha256"
sha256sum -c "losos-linux-x86_64-$tag.sha256" && install -Dm755 "losos-linux-x86_64-$tag" ~/.local/bin/losos
```

Die Befehle holen das neueste
[Release](https://github.com/dasmatus/losos/releases) von LosOS von GitHub,
prüfen das Programm gegen seine veröffentlichte Prüfsumme und legen es nach
`~/.local/bin`. Stimmt die Prüfsumme nicht, wird nichts installiert.

`losos` hält die Anmeldung im Schlüsselbund des Desktops (GNOME Keyring,
KWallet oder KeePassXC) über `secret-tool`. Unter Debian und Ubuntu ist das
das Paket `libsecret-tools`, unter Fedora und Arch `libsecret`. Die Token
schreibt es nie in eine einfache Datei.

## Anmelden

```sh
losos login https://mattbox.local
losos
```

`login` nimmt die Adresse der Box von ihrem Bildschirm. Nimm `https://`.
LosOS Login antwortet nicht auf unverschlüsseltem `http://`; die Box leitet
diese Adresse nach `https://` weiter.

Ein Name, der auf `.local` endet, funktioniert auf jedem Rechner, auch auf
einem, der solche Namen nicht selbst auflösen kann. `losos` fragt zuerst
das Netz nach der Box mit diesem Namen, so wie die Box sich selbst ankündigt,
und fragt die eigene Namensauflösung des Rechners nur, wenn keine Box
antwortet. Wird der Name auch dann nicht gefunden, sagt `losos` das. Die
Adresse der Box von ihrem Bildschirm, etwa `https://192.168.1.20`, geht auch.

Beim ersten Mal, wenn das Zertifikat der Box ihr eigenes ist, zeigt `losos`
den SHA-256-Fingerabdruck des Zertifikats. Vergleiche ihn mit dem, den dein
Browser für die Box zeigt, und sag ja, wenn sie übereinstimmen. Danach
verbindet sich `losos` nur mit einer Box mit diesem Zertifikat. Zeigt die Box
später ein anderes, hält `losos` an und sagt es. Führe `login` erneut aus,
sobald du weißt, warum es sich geändert hat.

Dann meldet sich `losos` mit LosOS Login an. Es druckt einen Link und einen
Code:

```text
losos meldet sich bei https://mattbox.local mit LosOS Login an. Öffne diesen Link im Browser, melde dich an und erlaube das Terminal:
  https://mattbox.local/auth/consent/openid/device-authorization?user_code=WDJBMJHT
Die Seite zeigt den Code WDJBMJHT. Warte auf die Freigabe…
```

Öffne den Link, melde dich bei LosOS Login an wie immer, mit dem zweiten
Schritt, wenn du einen hast, prüfe, dass die Seite denselben Code zeigt, und
wähle **Accept**. Das Terminal macht allein weiter.

Du tippst dein Passwort nie ins Terminal. LosOS Login gibt ihm zwei Token:
eines, das eine Stunde lang Zugang zur Box gibt, und eines, das ein neues Paar
holt, wenn das abläuft. Wird das Terminal 30 Tage nicht benutzt, muss es sich
neu anmelden. Beide bleiben im Schlüsselbund. Ein zweites `losos` auf diesem
Rechner erneuert sie gemeinsam, damit eines das andere nicht aus Versehen
abmeldet.

Das Terminal handelt als du. Ein Administrator sieht jeden Bereich, den
es hat. Alle anderen sehen die Teile, die ihnen gegeben wurden, dieselben,
die die Admin-Seiten ihnen zeigen, und eine Änderung, die sie nicht machen
dürfen, wird abgelehnt. Eine Person, die LosOS Login nur das eigene Konto
öffnen lässt, kann das Terminal nicht benutzen, bis sie den verlangten Schritt
unter **Dein Konto** auf den Admin-Seiten erledigt hat.

```sh
losos logout https://mattbox.local
```

`logout` gibt beide Token an LosOS Login zurück und löscht seine Kopien. Die
Box nimmt sie sofort nicht mehr an.

`losos` allein öffnet die volle Ansicht: die Seitenleiste links, der Bereich
rechts, die Tasten unten. Die Kopfzeile nennt, wer angemeldet ist. Pfeile
oder `j` und `k` bewegen, Enter ändert eine Einstellung, Tab wechselt
zwischen Seitenleiste und Bereich, `/` sucht die Bereiche, `?` listet den
Rest und `q` beendet. Eine Änderung bleibt ein Entwurf, bis du `a` für
Übernehmen drückst, und die Box fragt, bevor sie sich neu baut, wie die
Admin-Seiten.

:::note[Was auf den Admin-Seiten bleibt]
Zugriffstokens, der Markt, Diagramme und alles, was Daten löscht, bleiben auf
den Admin-Seiten.
:::

## Eine alte Anmeldung

Ein Rechner, der sich früher mit einem Zugangstoken und einem GPG-Schlüssel
angemeldet hat, hat diese Anmeldung noch im Schlüsselbund. `losos` benutzt
sie nicht. Es sagt, die Anmeldung sei das alte Zugangstoken, und dass
`losos login` stattdessen mit LosOS Login anmeldet. `losos logout` entfernt
die alte Anmeldung. Anmelden kannst du dich nur mit LosOS Login.

## Im eigenen Netz der Box

Die Aufrufe des Terminals bleiben im eigenen Netz der Box, wie die
Admin-Seiten. LosOS Login, LosOS Cloud und LosOS Repos antworten über das
Internet. Das Terminal schickt seine Aufrufe nicht auf diesem Weg hinaus,
weil diese Aufrufe die Anmeldung enthalten.

## LosOS Cloud und LosOS Repos von diesem Rechner \{#use-losos-cloud-and-losos-repos-from-this-computer}

```sh
losos cloud setup
losos repos setup
```

Jedes richtet den Rechner, auf dem du es ausführst, mit der Anmeldung ein,
die `losos login` gemacht hat, also fragt keines nach deinem Passwort. Der
Bereich **Dieser Computer** der vollen Ansicht tut dasselbe mit einer Taste.
Jede Person bekommt ihr eigenes App-Passwort für LosOS Cloud und ihr eigenes
Token für LosOS Repos, in ihren eigenen Konten.

`cloud setup` bittet die Box um ein App-Passwort nur für diesen Rechner und
hält es im Schlüsselbund, wo der Dateimanager danach sucht. LosOS Cloud
erscheint dann in der Seitenleiste des Dateimanagers (GNOME Files und andere,
die GTK-Lesezeichen lesen), und das Öffnen zeigt deine Dateien, ohne nach
einem Passwort zu fragen. Der Dateimanager fragt einmal, das eigene
Zertifikat der Box anzunehmen, wenn er sich das erste Mal verbindet.

`git setup` bittet die Box um ein LosOS-Git-Token nur für diesen Rechner und
hält es im Schlüsselbund. git holt es dann von `losos`, wann immer es sich mit
der Box verbindet, sodass Klonen und Schieben kein Passwort brauchen:

```sh
git clone https://mattbox.local/repos/notshared/notes.git
```

Hat die Box ein eigenes Zertifikat, sagt der Client git, genau den Schlüssel
dieses Zertifikats anzunehmen, dieselbe Prüfung, die `losos` macht.

Beide heißen nach dem Rechner, etwa „LosOS on laptop“. `--device` wählt einen
anderen Namen. Um einem Rechner den Zugang zu nehmen, lösche seinen Eintrag
unter **Sicherheit** in den Einstellungen von LosOS Cloud oder unter
**Anwendungen** in LosOS Repos. Ein erneutes Einrichten ersetzt das Passwort
oder Token dieses Rechners.

## Einen Ordner abgleichen \{#keep-a-folder-in-sync}

```sh
losos sync
losos sync background on
```

Der erste Befehl macht `~/LosOS` und deine Dateien in LosOS Cloud einmal
gleich, in beide Richtungen. Der zweite macht das ab jetzt im Hintergrund,
nach jeder Anmeldung an diesem Computer. `losos sync status` zeigt den Stand,
`losos sync background off` beendet es. `--folder` nimmt einen anderen Ordner,
`--watch` lässt stattdessen ein `losos` im Terminal laufen.

Was mit einer auf beiden Seiten geänderten Datei geschieht, steht auf der
[Seite der App](offline-and-installing#sync-with-the-app). Ein ersetzter Ordner
oder eine ersetzte Box braucht `losos sync --fresh`: Es vergleicht alle Dateien
neu und löscht keine.

## In einem Skript

`losos graph` stellt der Box eine Frage in GraphQL und druckt die Antwort als
JSON:

```sh
losos graph '{ boxState { mode } }'
```

Es endet mit 1, wenn die Box mit einem Fehler antwortet, sodass ein Skript
das prüfen kann. Hat die Frage Variablen, schreib sie als JSON-Objekt
dahinter. Mit `-` anstelle der Frage liest `losos` sie von stdin:

```sh
losos graph - < question.graphql
```

`losos call` sendet eine Anfrage an eine Edge und druckt die Antwort.
`losos --help` listet jeden Befehl.

`login` in einem Skript druckt denselben Link und wartet. Ist das Zertifikat
das eigene der Box, gib seinen SHA-256 als `--fingerprint` an, den dein
Browser zeigt, damit das Skript nicht fragen muss.

`losos auth status` sagt, wer angemeldet ist, und `losos auth token` gibt das
Zugriffstoken für ein anderes Programm aus; läuft es bald ab, wird es vorher
erneuert. `losos auth login` und `losos auth logout` sind dasselbe wie
`losos login` und `losos logout`. Mit `--json` schreibt ein Befehl ein
JSON-Objekt pro Zeile, etwa `{"event":"approve","link":"…","code":"…"}`,
während er bei LosOS Login auf dich wartet. Wer das Token hat, kann bis zu
eine Stunde lang als du handeln, also schreib es nirgends auf. Wie du es mit
`curl` benutzt, zeigt [Die API der Box](../reference/api.md).
