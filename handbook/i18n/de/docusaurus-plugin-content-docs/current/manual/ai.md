---
title: KI auf dieser Box
sidebar_position: 3.2
slug: /manual/ai
---

# KI auf dieser Box

LosOS kann Sprachmodelle auf der Box selbst laufen lassen. Nichts, was du
ihnen tippst, verlässt die Box, und nichts wird berechnet. Ein
**Hauptschalter** unter **Einstellungen → KI** schaltet jede KI-Funktion
aus. Er ist **standardmäßig an**, deshalb holt eine neue Box kein Modell,
startet keines und verbirgt die Knöpfe „KI fragen“.

Schalte den Hauptschalter aus, damit jede Funktion ihrem eigenen Schalter
folgt.

## Was heute funktioniert \{#what-works-today}

**KI fragen in LosOS Office** ist die Funktion, die funktioniert. Ist der
Hauptschalter aus, ist sie standardmäßig an. Markierter Text in einem
Dokument oder einer Präsentation kann an das eigene Modell der Box gehen,
und die Antwort kann die Markierung ersetzen.

## Experimentell \{#experimental}

Jede andere KI-Funktion ist experimentell. Sie bleibt aus, bis du sie
einschaltest, und sie kann scheitern. Jede hat auf derselben Seite ihren
eigenen Schalter:

| Funktion | Option | Was sie ist |
|---|---|---|
| KI fragen in den anderen Apps | `losos.assistant.enable` | Cloud, Mail, Notizen, Diagramme, Chat und Git |
| Mit KI bauen | `losos.builder.enable` | Der Widget-Editor und deine Apps |
| LosOS Tag | `losos.tag.enable` | Der Assistent `@LosOS` im Chat |
| LosOS Reviewer | `losos.ai.review.enable` | Kommentare zu Pull Requests in LosOS Repos |
| Issue-Aufteilung | `losos.ai.issues.enable` | Issues in LosOS Repos aufteilen und zusammenfassen |
| Sprachagent in Anrufen | `losos.calls.agent.enable` | LosOS in einem Anruf im Browser hinzufügen; schaltet LosOS Tag mit ein |
| Gesichter in Fotos gruppieren | `losos.cloud.photos.faces` | Gesichter in den Fotos von LosOS Cloud gruppieren |

Das Verleihen des Speichers dieser Box an aufgeteilte Modelle liegt unter
**Einstellungen → Markt** (`losos.inference.lend.enable`). Auch das ist
experimentell und standardmäßig aus.

Die Box lädt und startet ein Modell nur, wenn eine Funktion, die eines
braucht, wirklich an ist. Ist der Hauptschalter an, wird nichts geholt.

Im Terminal dieselben Schalter:

```sh
losos options get ai.disable
losos options set ai.disable false
losos options set ai.office.enable true
losos options set builder.enable true   # experimentell
```

`losos options set ai.builder.enable` ist dasselbe wie `builder.enable`.

## Ein Modell für jede Funktion \{#one-model-for-every-feature}

Jede KI-Funktion der Box fragt dasselbe Modell: standardmäßig Qwen 3.5
0.8B (`qwen3.5:0.8b`, Apache License 2.0), eingestellt in
`losos.ai.model`. Es passt auf eine Box mit 4 GiB Speicher neben LosOS
Cloud und LosOS Repos, liest Bilder und ruft Werkzeuge auf. Die Box lädt
es einmal herunter, etwa 1,3 GB, und einmal geladen bleibt es im
Speicher, sodass keine Funktion darauf wartet, dass das Modell einer
anderen lädt. Hast du eine Box mit 8 GiB oder mehr, kannst du
`qwen3.5:2b` oder `qwen3.5:4b` nehmen. Auch das Kontextfenster,
`losos.ai.contextTokens`, ist gemeinsam.

```sh
losos options set ai.model qwen3.5:2b
```
