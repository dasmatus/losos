---
title: LosOS Repos
sidebar_position: 4.6
slug: /manual/losos-repos
---

# LosOS Repos

![Ein Repository in LosOS Repos: seine Dateien und die README, im Kopf der Chat-Knopf und die Klon-Adresse.](@site/docs/img/git-repository.png)

LosOS Repos ist der eigene Git-Server der Box. Er hält deine Repositorys,
nimmt Pushes und Klone über HTTPS an und hat Seiten, auf denen du Code
liest, Pull-Requests öffnest und sie reviewst.

Öffne ihn unter `https://<name>.local/repos/`. `<name>` ist der Name der
Box, wie er auf ihrem Bildschirm steht. Du meldest dich mit LosOS Login
an. Wer die Box eingerichtet hat, ist der Besitzer, und seine Repositorys
liegen unter `notshared`.

## Repositorys \{#repositories}

Die erste Seite zeigt deine Repositorys, die, die jemand mit dir teilt,
und die, die alle auf der Box lesen können. **Neues Repository** legt eins
an und fragt, wer es sieht. Ein leeres Repository zeigt die Befehle, mit
denen du einen ersten Branch hineinpushst.

**Eingeladen** in der Seitenleiste unter **Repos** zeigt nur die privaten
Repositorys, [zu denen andere dich hinzugefügt haben](#choose-who-works-on-it).
In der Liste der ersten Seite stehen sie weiterhin.

Die Seiten eines Repositorys stehen in der Seitenleiste:

- **Code** zeigt die Dateien eines Branches und darunter das README. Oben
  wählst du einen anderen Branch, oder du öffnest eine Datei und liest sie
  mit Zeilennummern. Markdown-Dateien erscheinen als formatierter Text.
  Auch HTML und `style`-Attribute darin wirken, und Bilder und Links gelten
  ab dem Ordner der Datei. Skripte, Formulare und `<style>`-Blöcke werden
  weggelassen.
- **Pull-Requests** zeigt die offenen und die geschlossenen.
- **Commits** und **Branches** zeigen die Geschichte. **Vergleichen** bei
  einem Branch zeigt, was er hat und der Standard-Branch nicht.
- **Worktrees** zeigt die Checkouts, die in das Repository pushen (siehe
  unten).
- **Einstellungen** benennt das Repository um, ändert seine
  Beschreibung und wer es sieht, und löscht es. Nur der Besitzer des Repositorys und seine
  Admins sehen sie.

![Die erste Seite von LosOS Repos: die Repositorys, jedes mit einem Abzeichen, wer es sieht, und Neues Repository.](@site/docs/img/git-repos-de.png)

### Wer ein Repository sieht \{#who-can-see-a-repository}

Jedes Repository hat eine von drei Einstellungen, die ein Abzeichen neben
seinem Namen zeigt:

- **Privat**: du und die Leute, die du hinzufügst. Das ist die Vorgabe.
- **Diese Box**: alle mit einem Konto auf der Box, sobald sie angemeldet
  sind.
- **Öffentlich**: alle, die die Box erreichen, auch ohne Anmeldung. Sie
  können den Code, die Geschichte und die Pull-Requests lesen und es
  klonen. Über einen Edge sind das alle im Internet.

Bei jeder Einstellung können nur du und die Leute, die du hinzufügst,
pushen. Wer `/repos/` ohne Anmeldung öffnet, sieht die öffentlichen
Repositorys und einen Knopf **Anmelden**.

![Die Einstellungen eines Repositorys: Name und Beschreibung, Wer es sieht auf Diese Box und der Schalter für das KI-Review.](@site/docs/img/git-settings-de.png)

### Wer daran arbeitet \{#choose-who-works-on-it}

In den **Einstellungen** eines Repositorys gibt es den Abschnitt **Personen**.
Tippe unter **Jemanden hinzufügen** einen Teil eines Namens: Das Feld bietet
alle mit einem Konto auf dieser Box an und die Personen der mit ihr
[gekoppelten](../in-depth/hivemind.md#koppeln) Boxen, jeweils mit dem Namen
ihrer Box. Wähle eine Person und was sie darf, und drücke **Hinzufügen**:

- **Lesen**: ein privates Repository öffnen und klonen.
- **Schreiben**: auch pushen und Pull-Requests zusammenführen.
- **Verwalten**: auch die Einstellungen ändern. Nur für Personen dieser Box.

Die Liste unter dem Feld zeigt alle, die du hinzugefügt hast. Dort änderst du,
was jemand darf, oder entfernst die Person. Ihre Gesichter stehen auch neben dem
Namen des Repositorys, für alle, die dorthin pushen dürfen; zeig darauf, um die
Namen zu lesen. Eine Chat-Adresse einer Box, die
nicht gekoppelt ist, etwa `eva@kitchenbox.local`, kannst du ganz eintippen. Wie
sie sich dann anmeldet, steht unter
[Leute von anderen Boxen](#people-of-other-boxes).

### Aus VCS importieren \{#import-from-vcs}

**Aus VCS importieren** auf der ersten Seite kopiert ein Repository von einer
anderen Seite auf die Box. Gib die Adresse an, zum Beispiel
`https://gitlab.com/group/name`, oder nur `owner/name` für eines auf GitHub.

| Von | Was mitkommt |
|---|---|
| GitHub | Code, Issues, Pull-Requests, Kommentare und Labels |
| GitLab, auch ein eigener Server | Dasselbe, Merge-Requests als Pull-Requests |
| Codeberg, Forgejo und Gitea, auch ein eigener Server | Dasselbe wie von GitHub |
| Bitbucket | Code, Pull-Requests und Kommentare |
| Jeder andere Git-Server | Der Code |

Der Code kommt mit allen Branches und Tags. Daten und Autoren bleiben gleich. Die
Reviews und die Checks kommen bei den offenen Pull-Requests mit. Zuständige, das
Wiki und Releases werden nicht kopiert, und auf der anderen Seite ändert sich
nichts.

Auch die Nummern bleiben gleich, `#12` meint also weiterhin dasselbe Issue.
GitLab zählt Merge-Requests getrennt, und hier gibt es jede Nummer nur einmal. Hat
ein GitLab-Projekt Issues, bekommen seine Merge-Requests deshalb höhere Nummern:
In einem Projekt mit 340 Issues wird aus `!12` die `#1012`. Vertrauliche Issues
und interne Notizen auf GitLab bleiben weg, ebenso offene Pull-Requests aus Forks
auf Bitbucket.

#### Alles einer Person oder Gruppe importieren \{#import-everything-a-person-or-a-group-has}

Gib die Adresse einer Person, einer Gruppe oder einer Organisation an, zum
Beispiel `https://github.com/owner`. Die Box zeigt ihre Repositories. Nimm den
Haken bei denen weg, die du nicht willst, und drücke **Importieren**. Sie kommen
nacheinander. Ein Repository, das dort privat ist, bleibt hier privat. Eines,
dessen Namen du hier schon benutzt, lässt sich nicht auswählen. Haben zwei
Projekte einer GitLab-Gruppe denselben Namen, bekommt das zweite den Namen seiner
Untergruppe davor.

#### Tokens \{#tokens}

Ein privates Repository braucht einen Token, der es lesen darf: Inhalt, Issues,
Pull-Requests und Checks auf
[GitHub](https://github.com/settings/personal-access-tokens), oder `read_api` und
`read_repository` auf
[GitLab](https://gitlab.com/-/user_settings/personal_access_tokens). Zwei Seiten
brauchen ihn auch für öffentliche Repositories:

- GitHub beantwortet ohne ihn nur 60 Anfragen pro Stunde, zu wenig für ein großes
  Repository.
- GitLab zeigt Kommentare, Freigaben und Checks nur mit Token.

Will die Seite auch einen Namen, schreibe `Name:Token`. Bitbucket will als Namen
deine E-Mail-Adresse. Die Box speichert den Token nicht.

#### Während des Imports \{#while-it-runs}

Eine Zeile über dem Repository sagt, wie weit der Import ist. Antwortet die Seite
nicht, fragt die Box noch dreimal nach, etwa drei Minuten lang. Bricht der Import
trotzdem ab, [lösche das Repository](#delete-a-repository) und importiere es
erneut. Auch der Neustart jede Nacht um 00:07 hält einen Import an, starte einen
großen also morgens.

Die Box importiert nicht von Adressen in deinem eigenen Netzwerk, denn sonst
könnte sich jeder mit einem Konto hier darüber dort umsehen.

### Ein Repository löschen \{#delete-a-repository}

Drücke am Ende der **Einstellungen** eines Repositorys **Dieses Repository
löschen**, gib seinen Namen ein und drücke **Löschen**. Der Code, die
Pull-Requests, die Issues und das Wiki werden für alle gelöscht und lassen sich
nicht wiederherstellen. Wird das Repository noch importiert, endet der Import.

Auch sein Projekt unter [Issues](issues) wird gelöscht, außer du hast es
umbenannt, ein weiteres Repository damit verknüpft oder ein Issue darin
angelegt, das zu keinem Repository gehört. Geklonte Kopien bleiben auf den Computern der Leute.

## Klonen und pushen \{#clone-and-push}

Die Adresse eines Repositorys steht oben auf seinen Seiten, mit einem
Knopf, der sie kopiert:

```sh
git clone https://<name>.local/repos/notshared/notes.git
```

git fragt nach einem Namen und einem Token. `losos repos setup` aus dem
[Terminal-Client](terminal#use-losos-cloud-and-losos-repos-from-this-computer)
macht ein Token für einen Rechner und gibt es git, sodass Klonen und
Pushen danach kein Passwort mehr brauchen.

Jedes Repository liegt außerdem als [speedrun](https://github.com/dasmatus/losos/tree/main/tools/speedrun)-Speicher
neben seiner Git-Kopie, und beide halten dieselbe Geschichte: Ein Commit hat
dieselbe SHA-1, egal auf welchem Weg er kam. speedrun klont und pusht über
dieselbe Adresse, nur ohne `.git`, und nimmt denselben Token oder den
Credential-Helper von Git:

```sh
speedrun clone https://<name>.local/repos/notshared/notes
speedrun sync push https://<name>.local/repos/notshared/notes
```

## Commits \{#commits}

Ein Klick auf einen Commit öffnet seine Seite: in der Liste **Commits**, beim
letzten Commit eines Branches oder in einem Pull-Request. Die Seite zeigt, wer
den Commit wann gemacht hat, seine ganze Nachricht, seinen Vorgänger und jede
Zeile, die er geändert hat.

- **Dateien bei diesem Commit** zeigt die Dateien des Repositorys auf dem
  damaligen Stand.
- **Zu diesem Commit zurückgehen** setzt alle Dateien des Branches auf den
  Stand dieses Commits zurück. LosOS Repos fügt dafür einen neuen Commit
  hinzu. Die späteren Commits bleiben im Verlauf, und auch zu ihnen kann man
  so zurückgehen. Den Knopf sehen nur Leute, die pushen dürfen.

## Issues \{#issues}

Fehler, Aufgaben und Ideen zu einem Repository und zu Arbeit, die kein
Code ist, stehen im Issue-Tracker unter **Issues** in der Seitenleiste.
Die **Issues** eines Repositorys öffnen dort sein Projekt. Siehe
[Issues in LosOS Repos](issues).

## Pull-Requests \{#pull-requests}

Pushe einen Branch und drück dann **Pull-Request öffnen** auf der Seite
Code oder **Vergleichen** auf der Seite Branches. Wähl den Branch, in den
gemergt werden soll, gib einen Titel und eine Beschreibung ein und drück
**Pull-Request öffnen**. Als Titel steht die erste Zeile des ältesten Commits
schon da, als Beschreibung die `pull_request_template.md` des Repositorys, wenn
der Ziel-Branch eine in `.github/`, in `docs/` oder auf der obersten Ebene hat.

**Als Entwurf öffnen** öffnet einen, an dem du noch arbeitest. Ein Entwurf lässt
sich nicht mergen, und Code-Owner werden erst gefragt, wenn du **Bereit zum
Review** drückst. **Wieder zum Entwurf machen** macht das rückgängig.

**Pull-Requests** listet die offenen und die geschlossenen auf. Jede Zeile
zeigt die Nummer, den Autor, das Alter, die Labels, wie viele Prüfungen
bestanden sind, den Stand des Reviews, die Kommentare, die verknüpften Issues
und wem er zugewiesen ist. Eine abgebrochene Prüfung zählt nicht als
fehlgeschlagen. Such nach Titel, Branch, Label oder Nummer, grenz die Liste
mit den Menüs darüber ein und sortier sie. Die Adresse der Seite behält deine
Auswahl, du kannst sie also als Link verschicken.

Ein Pull-Request, der in den Branch eines anderen offenen gemergt wird, liegt
auf ihm. Die Liste zeigt seinen Platz, zum Beispiel 2/5, und seine Seite
listet alle unter **Stack** in der Reihenfolge auf, in der du sie mergst.

Ein Pull-Request hat drei Reiter:

- **Unterhaltung** enthält die Beschreibung, die Kommentare und die Reviews
  der Reihe nach und den Kasten zum Mergen.
- **Commits** zeigt die Commits des Branches.
- **Geänderte Dateien** zeigt die Änderungen, Datei für Datei. Die Dateiliste
  findet eine Datei nach ihrem Namen und bringt dich zu ihr. **Untereinander**
  zeigt alte und neue Zeilen untereinander, **Nebeneinander** nebeneinander.
  Ein geändertes Bild siehst du vorher und nachher. **Hinweise anzeigen** nennt
  die Parameter in Aufrufen (siehe
  [Hinweise in geändertem Code](#hints-in-changed-code)).

Wer ihn geöffnet hat und alle, die pushen dürfen, können Titel, Ziel-Branch und
Beschreibung ändern. Das Menü an einem Kommentar ändert oder löscht deinen
eigenen; wer das Repository verwaltet, kann jeden löschen. An einem geänderten
Kommentar steht **bearbeitet**. `#12` in einem Text verweist auf diesen
Pull-Request oder dieses Issue.

**Zugewiesen** und **Labels** stehen rechts, darunter die Issues, die das Mergen
schließt.

### Hinweise in geändertem Code \{#hints-in-changed-code}

Schalte unter **Geänderte Dateien** **Hinweise anzeigen** ein, dann steht vor
jedem Wert in einem Aufruf der Name des Parameters:
`water(litres: 12, minutes: 45)`. Die Hinweise stehen nur in den neuen Zeilen,
und beim Kopieren einer Zeile bleiben sie weg. Den Schalter gibt es, wenn ein
Pull-Request, ein Vergleich oder ein Commit Rust, TypeScript, JavaScript oder
Python ändert.

Die Namen kommen von einem Sprachserver: rust-analyzer für Rust, der von
TypeScript für TypeScript und JavaScript, basedpyright für Python. Er läuft in
deinem Browser und nicht auf der Box. Dein Browser lädt dafür den Code des
Repositorys bei diesem Commit und braucht einige Hundert Megabyte Speicher. Ein
Repository mit mehr als 64 MB solchem Code ist zu groß. Am längsten dauert
Rust, beim Code von LosOS etwa zehn Sekunden auf einem Laptop. Der Server hat
keinen Zugriff auf deine Anmeldung und keinen auf das Netz. Aufrufe eines
Pakets, das nicht im Repository liegt, bekommen keine Namen, und Aufrufe in
einem Rust-Makro wie `vec![…]` auch nicht.

Die Box holt einen Sprachserver, wenn jemand die Hinweise zum ersten Mal
einschaltet. Sie sucht die Version im Register von
[Mason](https://mason-registry.dev), das auch Editoren benutzen, lädt das Paket
von npm, prüft und behält es. Einmal am Tag sieht sie nach einer neueren
Version. rust-analyzer kommt mit LosOS. Die meisten Sprachserver von Mason sind
Programme für Linux, macOS und Windows, die ein Browser nicht ausführen kann,
deshalb installiert die Box diese drei. Wer nicht angemeldet ist, sieht Hinweise
nur von Servern, die die Box schon hat.

### Review \{#review}

Zeig unter **Geänderte Dateien** auf eine Zeile und drück **+**, um sie zu
kommentieren. **Sofort kommentieren** schickt den Kommentar gleich ab.
**Zum Review hinzufügen** hält ihn in deinem Review, bis du es abschickst.
Wenn du fertig bist, wähl **Kommentar**, **Freigeben** oder **Änderungen
anfordern**, schreib eine Zusammenfassung, wenn du magst, und drück
**Review abschicken**. Wer den Pull-Request geöffnet hat, kann den eigenen
nur kommentieren.

Ein Kommentar zu einer Zeile beginnt einen Thread. Antworte darunter und drück
**Erledigt**, wenn die Sache geklärt ist; ein erledigter Thread klappt sich
zusammen, und **Wieder öffnen** öffnet ihn erneut. Ein Thread, dessen Zeile
sich seitdem geändert hat, ist als veraltet markiert.

**Reviewer** rechts bittet Leute um ein Review und zeigt den Stand jedes
Reviews.

### Code-Owner \{#code-owners}

Eine Datei namens `CODEOWNERS` legt fest, wer für welche Dateien zuständig ist.
Leg sie in `.github/`, auf die oberste Ebene des Repositorys oder in `docs/`,
und zwar in dem Branch, in den die Pull-Requests gehen. LosOS Repos liest das
Format von GitHub:

```
# Alles, solange keine spätere Zeile etwas anderes sagt
*           @matus
/website/   @eva @jana
*.md        @jana
```

Es zählt die letzte Zeile, die auf eine Datei passt. Ändert ein Pull-Request
Dateien mit Ownern, bittet LosOS Repos sie um ein Review, und weitere, wenn ein
Push neue Dateien dazunimmt. Ein Schild neben dem Namen eines Reviewers
kennzeichnet einen Code-Owner. Dateien, die keine Zeile nennt, gehören dem
Besitzer des Repositorys, der nicht gefragt wird.

Ein Code-Owner muss in das Repository pushen dürfen. Teams (`@org/team`) und
E-Mail-Adressen in der Datei werden übersprungen. Mergen geht auch ohne die
Freigabe der Code-Owner.

### Checks \{#checks}

Wenn ein Werkzeug ein Ergebnis zum neuesten Commit eines Branches meldet,
etwa ein Build oder ein Testlauf, erscheint es auf dem Reiter Unterhaltung
über dem Kasten zum Mergen.

Die Checks sind nach Ergebnis gruppiert, die fehlgeschlagenen aufgeklappt. Der
Kasten zum Mergen sagt, wenn ein Check fehlgeschlagen ist, abgebrochen wurde
oder noch läuft. Mergen kannst du dann trotzdem.

### Bilder von anderen Seiten \{#pictures-from-other-sites}

Ein Bild in einer Beschreibung oder einem Kommentar kann auf einer anderen Seite
liegen. Deine Box liest es und gibt es weiter, diese Seite sieht also die
Adresse der Box und nicht die der Lesenden. Aus ihrem eigenen Netz liest die Box
keine Bilder.

### Mergen \{#merge}

Der Kasten zum Mergen bietet drei Wege:

- **Merge-Commit** behält jeden Commit und fügt einen hinzu, der die
  Branches verbindet.
- **Squash** packt alle Änderungen des Branches in einen Commit.
- **Fast-Forward** zieht den Basis-Branch bis zum Branch vor, wenn die
  Basis nichts hat, was dem Branch fehlt.

**`<branch>` danach löschen** entfernt den Branch nach dem Mergen. Einen Merge
mit Konflikten lehnt die Box ab; merge den Basis-Branch in deinen, pushe und
versuch es noch einmal.

Solange noch etwas im Weg steht, lässt **Mergen, sobald bereit** die Box in
deinem Namen mergen, wenn alle Checks bestanden sind, niemand Änderungen verlangt
und es keinen Konflikt gibt. Ein abgebrochener Check ist nicht bestanden. Pusht
jemand, der nicht direkt in das Repository pushen darf, oder ändert sich der
Ziel-Branch, schaltet es sich aus, ebenso mit **Ausschalten**.

**Ohne Mergen schließen** schließt einen Pull-Request,
ohne seinen Branch zu mergen, und **Wieder öffnen** öffnet ihn erneut. Soll
beim Mergen deines Pull-Requests ein älterer geschlossen werden, schreib
[`Replaces #12`](./issues.md#commits-and-pull-requests) in die Beschreibung.

![Ein gemergter Pull-Request im Reiter Unterhaltung: die Beschreibung, ein zustimmendes Review mit einem Zeilenkommentar, die bestandenen Checks und der Merge, rechts der Reviewer.](@site/docs/img/git-pull-de.png)

## Worktrees \{#worktrees}

Ein Worktree ist ein Checkout eines Repositorys auf einem Rechner, angelegt
mit `git worktree add`. Gib jedem einen Namen und sag, auf welchem Rechner er
liegt, dann schickt jeder Push von dort beides mit:

```sh
git config extensions.worktreeConfig true
git worktree add ../fix-backup -b fix-backup
cd ../fix-backup
git config --worktree push.pushOption "worktree=fix-backup"
git config --worktree --add push.pushOption "computer=laptop"
git push -u origin fix-backup
```

**Worktrees** zeigt ihn dann mit seinem Branch, seinem letzten Push und dem
Pull-Request zu diesem Branch, falls es einen gibt. Ein Pull-Request, dessen
Branch aus einem benannten Worktree gepusht wird, zeigt dessen Namen in
seinem Kopf. **Vergessen** nimmt einen Worktree von der Liste; sein nächster
Push setzt ihn wieder darauf.

![Die Seite Worktrees: zwei Worktrees mit Computer, Branch, Besitzer und letztem Push, einer davon gemergt und sein Branch gelöscht, und die Befehle, die einen Worktree benennen.](@site/docs/img/git-worktrees-de.png)

## Wiki \{#wiki}

Jedes Repository kann ein Wiki haben: Seiten in Markdown in
`<Repository>.wiki.git`, gelesen und geschrieben von denselben Leuten wie
das Repository. **Wiki** im Menü eines Repositorys öffnet seine
veröffentlichte Seite. In [LosOS Wiki](wiki) werden die Seiten geschrieben,
und dort stehen die Wikis aller Repositorys, die du lesen darfst.

![Ein Repository in LosOS Repos, mit Wiki in seinem Menü.](@site/docs/img/losos-repos-repository-de.png)

## Leute von anderen Boxen \{#people-of-other-boxes}

Wer ein Konto auf einer anderen LosOS-Box in deinem Netz hat, kann ohne
Konto auf deinem Gerät bei deinen öffentlichen Repositorys mitmachen. Die
Person meldet sich mit ihrer Chat-Adresse an, der Adresse, die LosOS Chat
unter ihrem Namen zeigt, etwa `@eva:kitchenbox.local`.

1. Auf der Repository-Seite deines Geräts drückt sie **Mit Chat-Adresse**,
   tippt die Adresse und drückt **Weiter auf deiner Box**.
2. Ihre eigene Box öffnet sich und fragt, ob sie deiner sagen soll, wer sie
   ist. Sie drückt **`<name>.local` Bescheid geben**.
3. Sie ist zurück auf deinem Gerät, angemeldet als `@eva:kitchenbox.local`.

![Evas eigene Box fragt, bevor sie mattbox.local sagt, wer Eva ist.](@site/docs/img/git-other-box-vouch.png)

Ihre Box sagt deiner nur die Chat-Adresse und den Namen. Dein Gerät prüft die
Antwort beim Chat-Server ihrer Box, bevor es sie annimmt. Wer ein Konto auf
deinem Gerät hat, meldet sich wie bisher mit LosOS Login an.

So angemeldet kann sie kommentieren, reviewen und Pull-Requests öffnen. In
deine Branches pushen kann sie nicht. Sie pusht in Branches, deren Name mit
ihrem Anmeldenamen hier beginnt, zum Beispiel `eva@kitchenbox.local/hours`,
und bittet in einem Pull-Request um die Änderung. **Git-Passwort kopieren**
auf der Repository-Seite kopiert das Passwort, nach dem git fragt; der
Benutzername ist egal.

```sh
git push https://<name>.local/repos/notshared/site.git HEAD:eva@kitchenbox.local/hours
```

Zusammenführen dürfen nur du und deine Admins. **Abmelden** beendet ihre
Anmeldung auf diesem Computer.

![Ein Pull-Request aus Evas eigenem Branch, mit einer Antwort des Repository-Besitzers.](@site/docs/img/git-other-box-pull.png)

## Ein Chatraum für ein Repository \{#a-chat-room-for-a-repository}

Mit LosOS Chat auf dem Gerät haben die **Einstellungen** eines Repositorys
den Schalter **In LosOS Chat über dieses Repository reden**. Schalte ihn
ein, und das Gerät macht in deinem Chat einen Raum für das Repository, mit
LosOS Repos darin. LosOS Repos schreibt dort jeden Push, Pull-Request,
Kommentar, jede Zusammenführung und jedes Prüfergebnis hinein.

![Die Einstellungen eines Repositorys, In LosOS Chat über dieses Repository reden eingeschaltet, mit einem Link zum Raum.](@site/docs/img/git-repository-room.png)

Im Kopf des Repositorys steht dann für alle, die angemeldet sind, ein
Knopf **Chat**. Einem öffentlichen Repository kann jede Person beitreten,
auch aus dem Chat ihrer eigenen Box. Einem privaten tritt man bei, wenn du
die Person im Chat einlädst.

Schaltest du ihn aus, hören die Beiträge auf. Der Raum und sein Inhalt
bleiben in deinem Chat.

## Einstellungen \{#settings}

`losos.repos.enable` schaltet LosOS Repos aus. `losos.repos.site.requireSignIn`
verlangt von allen eine Anmeldung, bevor LosOS Repos etwas zeigt, auch
öffentliche Repositorys. Beide stehen im Bereich **Erweitert**.
