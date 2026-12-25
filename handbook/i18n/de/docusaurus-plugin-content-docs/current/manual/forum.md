---
title: LosOS Forum und Blogs
sidebar_position: 4.75
slug: /manual/forum
---

# LosOS Forum und Blogs

LosOS Forum ist der eigene Ort deiner Box zum Reden: Kategorien mit Themen und
Antworten für alles, was bleiben soll, und Kanäle für kurze Nachrichten.
Jede Person mit einem Konto auf der Box hat außerdem einen Blog, dem Leute
anderswo im Fediverse (Mastodon und andere ActivityPub-Server) folgen
können. Beides findest du unter `https://<adresse>/forum/` und
`https://<adresse>/blog/`, in der Seitenleiste unter **Forum** und
**Blogs**.

![LosOS Forum in der Kategorienansicht mit General, Announcements, Lounge und Blog comments sowie dem Umschalter für eine neue Kategorie darunter.](@site/docs/img/forum.png)

## Wer lesen und wer schreiben kann

Alle, die die Box erreichen, können das Forum und die Blogs lesen, auch
ohne Konto, also finden auch Suchmaschinen sie. Die Seiten zeichnet die Box
selbst, und sie funktionieren genauso mit ausgeschaltetem JavaScript.

Zum Schreiben meldest du dich mit LosOS Login an. Schreiben ist offen,
solange die Box einen offiziellen Edge direkt erreicht oder Teil des
Hauptclusters ist. Hinter einem lokalen Gateway oder ganz ohne Edge bleiben
die Seiten lesbar und sagen, warum nichts gepostet werden kann; die
Formulare kommen zurück, sobald die Verbindung wieder da ist.

## Kategorien und Themen

Die Startseite zeigt die Kategorien mit ihrem neuesten Thema. **Neueste** zeigt
die neuesten Themen aus allen Kategorien. Öffne eine Kategorie und starte mit **Neues
Thema** eins; Antworten kommen ans Ende des Themas. Beiträge sind Markdown.

Deine eigenen Beiträge kannst du ändern oder entfernen. Administratoren
können ein Thema außerdem oben in der Kategorie anheften, es für Antworten sperren,
jeden Beitrag entfernen und Kategorien hinzufügen. Nur Administratoren starten
Themen in **Announcements**.

## Kanäle

Ein Kanal wie **Lounge** ist ein laufendes Gespräch. Schreib eine Nachricht
und drück Enter; Umschalt+Enter beginnt eine neue Zeile. Neue Nachrichten
erscheinen alle paar Sekunden von selbst. Mit ausgeschaltetem JavaScript
sendet das Formular trotzdem, und die Seite zeigt die neuen Nachrichten
beim Neuladen.

## Dein Blog

Dein Blog liegt unter `/blog/<dein name>`. Mit **Beitrag schreiben** veröffentlichst
du einen Beitrag; der Text ist MDX, wie in LosOS Office und Notizen, und die
Box wählt die Adresse aus dem Titel. Du kannst einen Beitrag später ändern
oder zurückziehen.

Unter jedem Beitrag stehen Kommentare. Sie sind ein Thema in der Kategorie **Blog comments** des Forums, also sind eine Antwort dort und ein
Kommentar unter dem Beitrag dasselbe.

## Im Fediverse

Solange Schreiben offen ist und die Box einen öffentlichen Namen hat (deine
eigene Domain oder den Namen, den ihr Edge ihr gibt), ist jeder Blog auch
ein Fediverse-Konto, `@<dein name>@<öffentlicher name>`. Such es in
Mastodon und folge ihm wie jedem anderen Konto. Neue Beiträge, Änderungen
und Löschungen gehen an die Folgenden; ihre Antworten auf einen Beitrag
kommen als Kommentare darunter an, und eine Antwort, die ihr Autor löscht,
verschwindet auch hier.

Jede Anfrage zwischen Servern ist signiert. Die Box nimmt eine Aktivität nur
an, wenn ihre Signatur zum Schlüssel des Kontos passt, das als Absender
angegeben ist, und sie ruft nie Adressen in deinem eigenen Netz im Auftrag
anderer ab.

## Andere Apps

Andere Apps auf der Box lesen und schreiben im Forum mit GraphQL. Schick einen
`POST` an `/api/forum/graphql` mit `Content-Type: application/json` und dem
GraphQL-Text als `query` im Body: `{"query": "..."}`. So liest du die ersten 30
Kommentare unter einem Blogbeitrag:

```graphql
query {
  comments(ref: "blog:ana/hello") { posts { author body } }
}
```

Zum Lesen braucht es kein Konto. Zum Schreiben muss die Anfrage das
Sitzungscookie der Person von LosOS Login mitschicken; ein Token in
`Authorization` geht hier nicht. So schreibst du einen Kommentar als die
angemeldete Person:

```graphql
mutation {
  comment(input: {
    ref: "blog:ana/hello"
    title: "Hello"
    url: "/blog/ana/hello"
    body: "Nice post."
  }) {
    post { id }
  }
}
```

Der erste Kommentar zu einem `ref` eröffnet ein Thema in **Blog comments**;
spätere antworten darauf.

Auch eine abgelehnte Anfrage kann den HTTP-Status 200 haben, sieh also nach
`errors`. `extensions.status` ist 401, wenn niemand angemeldet ist, und 409,
solange Schreiben geschlossen ist. Das Format steht unter
[Die API der Box](../reference/api.md#errors).

## Backups

Das Forum, die Blogs, ihre Folgenden und die Signaturschlüssel der Blogs
sind eine Datei, `/var/lib/losos-forum/forum.sqlite`, die das Backup der Box
kopiert und eine Wiederherstellung zurücklegt.

Die Datei verwaltet die Datenbank-Engine Turso. Eine Box, die sie vorher mit
SQLite geführt hat, übernimmt beim ersten Start jedes Thema, jeden Beitrag
und jeden Follower und lässt die ältere Datei als
`forum.sqlite.before-turso` daneben liegen. Nichts löscht sie.
