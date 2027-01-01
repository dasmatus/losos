---
title: Issues in LosOS Repos
sidebar_position: 4.55
slug: /manual/issues
---

# Issues in LosOS Repos

![Das Projekt salmon-linux in LosOS Repos: seine Issues nach Status gruppiert, jedes mit Kürzel, Priorität, Labels, Fälligkeit und zuständiger Person, und in der Seitenleiste Posteingang, Meine Issues und die Projekte.](@site/docs/img/git-issues-de.png)

LosOS Repos hält die Issues der Box: Fehler, Aufgaben und Ideen, für Code und
für alles andere. Du findest sie unter **Issues** in der Seitenleiste von
LosOS Repos, in einer Liste für alle Projekte der Box. Die Adresse ist
`https://<box>.local/repos/issues`.

## Projekte und Kürzel \{#projects-and-keys}

Jedes Issue gehört zu einem Projekt, und jedes Projekt hat ein kurzes
Kürzel. Ein Issue heißt nach Kürzel und Nummer: `BT-12` ist Issue 12 des
Projekts mit dem Kürzel `BT`. Der Name ändert sich nie, du kannst ihn also in
einen Commit, einen Chat oder eine Mail schreiben.

Ein Repository bekommt sein eigenes Projekt, sobald jemand zum ersten Mal
seine **Issues** öffnet. Das Kürzel entsteht aus dem Namen des Repositorys,
und die Nummern der Issues sind die des Repositorys: `BT-12` und
`backup-tool#12` sind dasselbe Issue. Ein Projekt kann auch ohne Repository
bestehen, für Arbeit, die kein Code ist. **Neues Board** unter **Alle Issues**
und in der Seitenleiste legt eins an und öffnet dann sein Board mit einem neuen
Issue zum Ausfüllen. Solange die Box kein Projekt hat, zeigen die Listen
**Neues Board** statt **Neues Issue**, denn jedes Issue gehört zu einem
Projekt. Ein Projekt ist entweder privat, offen nur für die Leute, die du
hinzufügst, und für alle, die sein Repository sehen, oder offen für alle mit
einem Konto auf der Box, die dann auch seine Issues ändern dürfen.

## Status, Priorität und der Rest \{#status-priority-and-the-rest}

Ein Issue läuft durch den Ablauf seines Projekts. Ein neues Projekt hat
sechs Status: Backlog, Todo, In Progress, In Review, Done und Canceled.
Jeder Status gehört zu einer von fünf Arten: Backlog, zu erledigen, in
Arbeit, erledigt und abgebrochen. Die Listen, das Board und die
Schließwörter unten richten sich nach der Art. Ein Projekt kann seine
Status also umbenennen oder eigene hinzufügen.

Neben dem Status hat ein Issue:

- eine Priorität: dringend, hoch, mittel, niedrig oder keine;
- eine zuständige Person;
- Labels, die entstehen, wenn du einen neuen Namen tippst;
- eine Schätzung in Punkten (1, 2, 3, 5, 8, 13 oder 21);
- ein Fälligkeitsdatum;
- einen Zyklus (siehe unten);
- ein übergeordnetes Issue, das es zum Unter-Issue macht. Das übergeordnete
  zeigt, wie viele seiner Unter-Issues erledigt sind.

Zwei Issues können zusammenhängen: eines blockiert das andere, eines ist
ein Duplikat des anderen, womit das Duplikat abgebrochen wird, oder sie
hängen einfach zusammen.

Jedes Issue behält seinen Verlauf: wer es angelegt hat, jede Änderung von
Status, Priorität, Person, Label oder Zyklus, jeden Kommentar und die
Commits und Pull-Requests, die es genannt haben.

![Issue SL-7 neben der Liste geöffnet: Status, Priorität, zuständige Person, Label, Zyklus, Schätzung und Repository, Aufteilen, die Unter-Issues und ein Kommentarfeld.](@site/docs/img/git-issue-de.png)

### Einen Kommentar schreiben

Das Feld unter einem Issue ist das aus [LosOS Chat](./chat.md). Schreib
etwas und drück `Enter` zum Kommentieren oder `Shift+Enter` für eine neue
Zeile. Die Knöpfe neben dem Text:

- die Büroklammer fügt Dateien von deinem Computer an, je bis 100 MiB. Du
  kannst Dateien auch in das Feld ziehen oder einfügen;
- die Wolke fügt Dateien aus LosOS Cloud an, der Smiley öffnet die Emoji;
- das Mikrofon nimmt eine Sprachnachricht auf. Noch ein Druck sendet sie.

Die Dateien öffnet, wer das Projekt sehen darf. Ein neues Issue und die
Beschreibung schreibst du im selben Feld, dort speichert aber `Strg+Enter`.

## Listen, das Board und Ansichten \{#lists-the-board-and-views}

**Meine Issues** zeigt, was dir zugewiesen ist, über alle Projekte.
**Alle Issues** zeigt alles, was du sehen darfst. Ein Projekt hat seine
Issues, sein **Backlog** mit den Issues, die noch niemand begonnen hat, und
seine **Zyklen**.

Jede Liste kannst du als Liste, nach Status gruppiert, oder als Board mit
einer Spalte je Status zeigen. Auf dem Board ziehst du eine Karte in eine
andere Spalte, um ihren Status zu ändern, oder nach oben und unten, um die
Reihenfolge zu ändern. **Filter** grenzt eine Liste nach Status, Priorität,
Person, Label, Zyklus und mehr ein, und **Anzeige** wählt, wie sie
gruppiert und sortiert wird. **Ansicht speichern** behält Filter und
Darstellung unter einem Namen in der Seitenleiste; eine Ansicht behältst du
für dich oder teilst sie mit allen, die das Projekt sehen.

Die Gesichter über einer Liste gehören den Personen, denen ihre Issues
zugewiesen sind. In einem offenen Issue stehen neben **Aktivität** die
Gesichter aller, die daran beteiligt waren. Zeig darauf, um die Namen zu lesen.

Markierst du Issues mit ihren Kästchen oder mit `X`, öffnet sich eine
Leiste, die Status, Priorität, Person oder Labels aller auf einmal ändert.

![Dasselbe Projekt als Board: eine Spalte je Status, die Issues als Karten und Ansicht speichern.](@site/docs/img/git-issues-board-de.png)

## Zyklen \{#cycles}

Ein Zyklus ist ein Zeitabschnitt, meist eine oder zwei Wochen, mit den
Issues, die in ihn gehören. **Zyklen** eines Projekts listet sie mit dem
Anteil erledigter Issues auf, und **Dieser Zyklus** zeigt die Issues des
Zyklus, der heute läuft.

## Der Posteingang \{#the-inbox}

**Posteingang** listet, was mit den Issues passiert ist, denen du folgst:
eines wurde dir zugewiesen, jemand hat dich mit `@` genannt, ein Kommentar,
ein neuer Status, ein Commit oder Pull-Request, der es nennt. Du folgst
einem Issue, das du angelegt hast, das dir zugewiesen ist, das du
kommentiert hast oder in dem du genannt wurdest, und jedem, bei dem du die
Glocke einschaltest. Die Zahl neben **Posteingang** zählt, was du noch
nicht gelesen hast.

## Die Tastatur \{#the-keyboard}

Alles geht auch ohne Maus. Drück `?` auf den Issue-Seiten für die Liste.
Die häufigsten:

| Taste | Macht |
| --- | --- |
| `C` | ein neues Issue |
| `J`, `K` | in der Liste nach unten und oben |
| `Enter` | das Issue öffnen |
| `X` | es markieren |
| `S`, `P`, `A`, `L` | Status, Priorität, Person oder Labels ändern |
| `0` bis `4` | die Priorität setzen |
| `B` | zwischen Liste und Board wechseln |
| `/` | in der Liste suchen |
| `Strg+K` | die [Suche](./admin-pages.md#search) öffnen: ein Issue, Projekt oder eine Ansicht finden oder das offene Issue ändern |

## Commits und Pull-Requests \{#commits-and-pull-requests}

Der Name eines Issues in einer Commit-Nachricht oder einem Pull-Request
verbindet beide: Das Issue zeigt den Commit oder Pull-Request, und alle, die
dem Issue folgen, sehen das im Posteingang. `BT-12`, `#12` und `owner/repo#12`
funktionieren alle.

Ein Schließwort vor dem Namen erledigt das Issue auch: `close`, `closes`,
`closed`, `fix`, `fixes`, `fixed`, `fixing`, `resolve`, `resolves` oder
`resolved`. Ein Commit mit `Fixes BT-12` setzt BT-12 auf Done, sobald er im
Hauptzweig des Repositorys ankommt. Ein Pull-Request, der ein Issue nennt,
setzt es auf In Review, wenn es noch niemand begonnen hatte, und wird er
gemergt, gehen die Issues, die er laut eigenem Text schließt, auf Done. Ein
Branch, der nach einem Issue heißt, etwa `bt-12-free-space`, nennt es auch.

`replace`, `replaces` und `replaced` sind auch Schließwörter und schließen
zusätzlich Pull-Requests. Wird ein Pull-Request mit `Replaces #12` gemergt oder
pusht jemand einen Commit mit diesem Text in den Hauptzweig, wird Pull-Request 12 ohne
Mergen geschlossen und bekommt einen Kommentar mit einem Link auf das, was ihn
ersetzt hat. Hatte LosOS Repos für Pull-Request 12 ein Issue angelegt,
übernimmt es der neue Pull-Request.

So schließen kann nur, wer das Issue ändern darf. Einen Pull-Request ersetzen
kann nur, wer ihn geöffnet hat, oder ein [Code-Owner](./losos-repos.md#code-owners)
aller Dateien, die er ändert. Das `Replaces` von jemand anderem lässt ihn
offen. Es zählt, wer das Wort geschrieben hat, nicht wer mergt. Bei einem
Commit, der in den Hauptzweig gepusht wird, zählt, wer ihn gepusht hat.

## Mit den anderen Apps \{#with-the-other-apps}

Aus dem Menü **⋯** oben an einem Issue:

- **Per Mail senden** öffnet LosOS Mail mit Namen und Link des Issues;
- **Im Chat teilen** öffnet es in LosOS Chat;
- **Fälligkeit in den Kalender** gibt das Fälligkeitsdatum als
  Kalenderdatei;
- **Kontakt der zuständigen Person** öffnet die Person in Kontakte.

Ein Rechtsklick auf ein Issue in einer Liste oder auf dem Board bietet **In
neuem Tab öffnen**, **Link kopieren**, **Kürzel und Titel kopieren**, **An
die Seitenleiste anheften** und dieselben Einträge für Mail und Chat.

**Issue anlegen** beginnt ein Issue aus einer anderen App. Es öffnet einen
neuen Tab mit Titel und Text schon ausgefüllt, die du vor dem Anlegen
ändern kannst:

- in LosOS Mail zitiert die Schaltfläche oben an einer Nachricht die
  Nachricht;
- in LosOS Chat zitiert sie das Menü einer Nachricht;
- in LosOS Cloud verlinkt das Rechtsklick-Menü einer Datei die Datei;
- in Office und Notizen zitiert die Leiste über markierten Wörtern sie.

Als Administrator heftest du ein Issue oder ein Projekt mit der Nadel oben
an die Seitenleiste der Admin-Seiten, und die [Suche](./admin-pages.md#search)
der Admin-Seiten findet Issues nach Wörtern oder Kürzel. Die Kachel
**Issues** auf der Übersicht zählt die offenen Issues, die dir zugewiesen
sind. Tippst du `@` in eine Beschreibung, einen Kommentar oder eine Karte in
LosOS Diagrams, stehen Issues neben Personen und Dateien zur Wahl, und
ebenso im Link-Knopf über markierten Wörtern in Office und Notizen.

![Die Übersicht mit zwei angehefteten Issues in der Seitenleiste und der Kachel Issues, die drei offene Issues zählt.](@site/docs/img/issues-pins.png)

![Die Suche der Admin-Seiten mit "free space", die Issue SL-6 unter den Issues in LosOS Repos findet.](@site/docs/img/issues-search.png)

Chat und Kontakte gibt es auf jeder Box, auf der sie laufen; Mail, wenn die Box teilt und in einem Mesh ist.
Jedes dir zugewiesene Issue mit Fälligkeitsdatum steht auch in einem
Kalender-Abo unter `https://<box>.local/repos/api/v1/tracker/calendar.ics`.
Eine Kalender-App abonniert es mit deinem Namen und einem Zugriffstoken von
LosOS Repos mit dem Bereich für Issues als Passwort.

Ist unter [Einstellungen → KI](./ai.md) **Issue-Aufteilung** an, kann
**Die KI der Box** an einem Issue es **In Schritte zerlegen**, die du
ankreuzt, um sie zu Unter-Issues zu machen, oder **Zusammenfassen**, was
gesagt wurde. Der Schalter ist experimentell und bleibt aus, bis du ihn
einschaltest. Das Modell läuft auf der Box, und nichts ändert sich, bis du
wählst, was bleibt.

## Wer was darf \{#who-may-do-what}

Wer das Repository eines Projekts sehen darf, sieht auch seine Issues,
darf sie kommentieren und neue öffnen; ein neues Issue von jemandem, der
das Repository nur lesen darf, behält Titel und Beschreibung und sonst
nichts. Ein Issue ändern braucht Schreibrecht auf Repository oder Projekt.
Ablauf, Labels, Zyklen und Mitglieder eines Projekts ändern seine
Administratoren.

## Eine Box mit Boards aus LosOS Cloud \{#a-box-that-had-losos-cloud-boards}

Die Boards aus LosOS Cloud werden einmal übernommen, beim ersten Start mit
Issues: Jedes Board wird ein Projekt mit seinen Spalten als Ablauf, seine
Karten werden Issues mit Labels, Personen, Fälligkeiten und Kommentaren,
und seine Mitglieder Mitglieder des Projekts. Ein Board, das zu einem
Repository gehörte, wird in das Projekt dieses Repositorys übernommen, und
eine Karte, die auf eines seiner Issues verwies, verschiebt dieses Issue,
statt ein zweites anzulegen. Die Kopie in LosOS Cloud bleibt, wie sie war. Was
übernommen wurde, steht in `/var/lib/losos-repos/boards/import.json`.
