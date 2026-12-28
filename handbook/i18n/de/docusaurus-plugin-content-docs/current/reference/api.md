---
title: Die API der Box
sidebar_position: 1.5
slug: /reference/api
---

# Die API der Box

Ein Skript kann lesen und ändern, was die Admin-Seiten zeigen. Die Box hat dafür
eine Adresse, `/api/graphql`, und benutzt dort
[GraphQL](https://graphql.org/learn/): Du nennst die Werte, die du willst, und
bekommst genau diese als JSON. Wie die Admin-Seiten antwortet sie nur im
lokalen Netzwerk.

## Anmelden \{#sign-in}

Schicke ein Token im Header `Authorization` mit. Zwei Arten funktionieren:

- **Deine eigene Anmeldung.** Melde dich einmal mit `losos login` an
  ([Der Terminal-Client](../manual/terminal.md)). Danach gibt `losos auth token`
  ein Token aus, das bis zu eine Stunde gilt. Das Skript darf, was du auf den
  Admin-Seiten darfst.
- **Der Ersatzschlüssel.** Er läuft nicht ab und kann alles auf der Box ändern.
  Schreibe ihn also in kein Skript, das andere lesen können.

Ein Token aus dem Bereich Zugriffstokens funktioniert hier nicht. Die Box nimmt
es nur in einem Aufruf an, der mit dem GPG-Schlüssel signiert ist, zu dem das
Token gehört.

Die Beispiele benutzen das Zertifikat der Box, damit `curl` prüfen kann, dass
es mit deiner Box verbunden ist. Lade es einmal herunter und prüf seinen
Fingerabdruck, wie es unter
[Zertifikatswarnung](../troubleshooting/certificate-warning.md) steht. Ersetz
`mattbox.local` durch die Adresse, die du `losos login` gegeben hast.

```sh
BOX=https://mattbox.local
curl -o losos-ca.crt http://mattbox.local/setup/losos-ca.crt
TOKEN=$(losos auth token)
```

## Etwas lesen \{#read-something}

Gelesen wird mit einer Abfrage (query). Diese fragt nach dem Speichermodus und
danach, wie voll die Festplatte ist:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ boxState { mode } storage { usedBytes totalBytes } }'
```

```json
{
  "data": {
    "boxState": { "mode": "local" },
    "storage": { "usedBytes": 48318382080, "totalBytes": 394927149056 }
  }
}
```

Eine Abfrage kannst du mit `GET` schicken, wie hier, oder mit `POST` wie im
nächsten Abschnitt. Ein `GET` ändert nie etwas: Eine Mutation, die so ankommt,
lehnt die Box ab.

## Etwas ändern \{#change-something}

Geändert wird mit einer Mutation. Du schickst sie als `POST` mit JSON im Body,
und die Werte stehen in `variables`. Diese startet einen [Job](../manual/jobs.md)
auf einer Box deines Docker Swarm, was nur Administratoren dürfen. Frage zuerst,
welche Boxen es gibt:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ jobs { boxes { node name ready } } }'
```

Trage dann den Wert `node` einer dieser Boxen in `job.json` ein:

```json
{
  "query": "mutation Run($input: JobStartInput!) { jobStart(input: $input) { id state } }",
  "variables": {
    "input": {
      "node": "node aus der Antwort oben",
      "image": "docker.io/library/alpine:3",
      "command": ["echo", "hello"],
      "vcpu": 1,
      "memoryMib": 128,
      "maxSeconds": 60
    }
  }
}
```

```sh
curl -s "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' \
  --data @job.json
```

In der Antwort steht die `id` des Jobs. `jobLogs(id: "…")` liest seinen Zustand
und seine Ausgabe.

Mehrere Mutationen in einer Anfrage laufen nacheinander, in der Reihenfolge, in
der du sie geschrieben hast. Schlägt eine fehl, führt die Box die folgenden
trotzdem aus. Schicke sie einzeln, wenn die zweite von der ersten abhängt.

## Fehler \{#errors}

Ein Feld, das fehlschlägt, fehlt in `data` und steht unter `errors`. Die anderen
Felder antworten trotzdem. `message` sagt, warum, `path` nennt das Feld, und
`extensions.status` ist eine Zahl mit der Bedeutung eines HTTP-Status:

```json
{
  "data": { "boxState": { "mode": "local" } },
  "errors": [
    {
      "message": "…",
      "path": ["jobs"],
      "extensions": { "status": 403 }
    }
  ]
}
```

| `extensions.status` | Was es heißt |
| --- | --- |
| 400 | Die Box hat einen Wert nicht angenommen |
| 403 | Das darfst du nicht |
| 404 | So etwas gibt es nicht |
| 409 | So, wie die Box gerade eingerichtet ist, geht das nicht |
| 502, 503 | Etwas, das das Feld braucht, hat nicht geantwortet |

Ein Fehler in der Abfrage selbst, etwa ein falsch geschriebenes Feld, hat kein
`extensions.status`.

Die Antwort hat auch dann den HTTP-Status 200, wenn ein Feld fehlschlug. Ein
Skript muss also prüfen, ob es `errors` gibt. Einen anderen HTTP-Status schickt
die Box, wenn sie die Anfrage gar nicht ausführt:

| HTTP-Status | Warum |
| --- | --- |
| 400 | Der Body oder die Parameter in der Adresse sind keine GraphQL-Anfrage |
| 401 | Das Token fehlt, ist falsch oder abgelaufen |
| 403 | Du bist nicht im lokalen Netzwerk |
| 405 | Eine Mutation kam mit `GET` |
| 413 | Der Body ist größer als etwa 28 MiB |
| 415 | Der `POST` kam nicht als `application/json` |
| 429 | Zu viele falsche Tokens. `Retry-After` sagt, wie viele Sekunden du warten sollst |

Eine Anfrage darf auf der obersten Ebene bis zu 32 Felder haben, insgesamt
4.000, und bis zu 16 Ebenen tief verschachtelt. Teile größere auf.

## Nachsehen, was es gibt \{#see-what-there-is}

Die Box beschreibt ihre API selbst. So listest du alles auf, was sich lesen
lässt:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ __schema { queryType { fields { name description } } } }'
```

Mit `mutationType` statt `queryType` bekommst du, was sich ändern lässt. Nach den
Werten eines Typs fragst du mit seinem Namen:

```graphql
{ __type(name: "Job") { fields { name description type { name kind ofType { name } } } } }
```

Bei einem Eingabetyp wie `JobStartInput` schreibst du `inputFields` statt
`fields`.

Ein GraphQL-Programm wie Insomnia oder Altair liest die ganze Beschreibung
selbst. Gib ihm die Adresse und den Header `Authorization`, dann ergänzt es
Feldnamen beim Tippen.

Die Beschreibung gehört zu der Version, die auf der Box läuft. Ein Update kann
Felder hinzufügen oder ändern.

## Was nicht dazugehört \{#what-is-not-in-it}

Dateien und Bilder haben eigene Adressen, ebenso laufende Meldungen über
Änderungen und [die Protokolle](../manual/logs.md). Die Dateien, Kalender,
Kontakte und Fotos in LosOS Cloud haben eine eigene GraphQL-Adresse,
`/cloud/api/graphql`. Das Token von oben gilt dort nicht. Melde dich mit deinem
LosOS-Login-Namen und einem App-Passwort an: `curl -u 'name:app-passwort'`.
LosOS Cloud antwortet über WebDAV und CalDAV, LosOS Repos über Git. Siehe
[Adressen und Ports](addresses-and-ports.md).

LosOS Forum und die Blogs haben eine eigene GraphQL-Adresse: siehe
[Andere Apps](../manual/forum.md#andere-apps).
