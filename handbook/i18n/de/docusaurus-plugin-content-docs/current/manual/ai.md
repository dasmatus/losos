---
title: KI auf dieser Box
sidebar_position: 3.2
slug: /manual/ai
---

# KI auf dieser Box

LosOS kann Sprachmodelle auf der Box selbst laufen lassen. Nichts, was du
ihnen tippst, verlässt die Box, und nichts wird berechnet. Die einzige
Ausnahme, die nicht auf der Box läuft und einen eigenen Schalter hat, sind
[Reparaturen mit OpenCode](repairs.md). Ein
**Hauptschalter** unter **Einstellungen → KI** schaltet jede KI-Funktion
aus. Er ist **standardmäßig an**, deshalb holt eine neue Box kein Modell,
startet keines und verbirgt die Knöpfe „KI fragen“.

Schalte den Hauptschalter aus, damit jede Funktion über ihren eigenen Schalter
gesteuert wird.

![Einstellungen, KI mit eingeschaltetem Hauptschalter Alle KI ausschalten sowie ausgegrauten Schaltern für KI fragen in LosOS Office und experimentelle Funktionen darunter.](@site/docs/img/settings-ai-de.png)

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
| [Reparaturen mit OpenCode](repairs.md) | `losos.repair.enable` | Herausfinden, warum eine App oder ein Dienst nicht startet; das Modell betreibt OpenCode |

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

Jede KI-Funktion der Box nutzt dasselbe Modell, eingestellt in
`losos.ai.model`. Standardmäßig (`auto`) wählt die Box es bei jedem Start
nach ihrem Speicher:

| Speicher | Modell | Im Speicher |
| --- | --- | --- |
| Unter 8 GiB | Qwen 3.5 0.8B (`qwen3.5:0.8b`) | etwa 0,9 GB |
| 8 GiB oder mehr | Qwen 3.5 2B in 4 Bit (`qwen3.5:2b-q4_K_M`) | etwa 2,1 GB |

Beide stehen unter der Apache License 2.0, lesen Bilder und rufen
Werkzeuge auf. Das kleine passt auf eine Box mit 4 GiB neben LosOS Cloud
und LosOS Repos, liegt aber öfter falsch; das 2B-Modell antwortet weit
öfter richtig. Die Box lädt ihr Modell einmal herunter, und einmal geladen
bleibt es im Speicher, sodass keine Funktion darauf wartet, dass das Modell
einer anderen lädt. Nennst du ein Modell, bleibt es auf jeder Box fest.
Auch das Kontextfenster, `losos.ai.contextTokens`, ist gemeinsam.

```sh
losos options set ai.model qwen3.5:4b
```

## Jede Antwort kommt von der Box \{#every-answer-comes-from-the-box}

„KI fragen“ in LosOS Office, „KI fragen“ in den anderen Apps und die
Helfer für Issues in LosOS Repos bekommen ihre Antwort alle vom eigenen
Modell der Box. Im Browser läuft nichts, und auf dein Gerät wird nichts
heruntergeladen. Ein Browser, in dem noch das kleine Modell einer älteren
Version liegt, löscht es beim nächsten Öffnen von LosOS. Unter jeder
Antwort steht im Dialog **Auf der Box beantwortet**.

## Fragen zu LosOS \{#questions-about-losos}

Wenn du etwas über LosOS oder deine Box fragst, suchen „KI fragen“ und LosOS
Tag die Frage zuerst in diesem Handbuch. Die Box hat eine eigene Kopie, also
geht das auch ohne Internet. Das Modell liest höchstens drei kurze passende
Teile, und die Antwort verlinkt sie unter **Aus dem Handbuch**. Im Chat
stehen die Links in der letzten Zeile der Antwort.

Die Box sucht zuerst in der Sprache der Seite, dann in den beiden anderen.
Passt nichts im Handbuch, bekommt das Modell nur deine Frage und das, was du
ihm gezeigt hast.

Das Modell kann sich bei einem Schritt trotzdem irren. Lies die verlinkte
Seite, bevor du etwas tust, das sich nicht rückgängig machen lässt, etwa die
Box löschen.

## Keine Schleifen, und Nachdenken, wenn du willst \{#no-loops-and-thinking-if-you-want-it}

Ein so kleines Modell wie Qwen 3.5 0.8B kann denselben Satz ohne Ende immer
wieder schreiben. Die Box prüft deshalb jede Antwort, während sie geschrieben
wird:

- Strafen für wiederholte Wörter und Stoppmarken verhindern, dass die
  Antwort nur die Frage wiederholt.
- Fängt die Antwort trotzdem an, einen Satz zu wiederholen, wird sie direkt
  davor abgeschnitten, und der Dialog sagt das.

**Vor der Antwort nachdenken** unter Einstellungen › KI lässt das Modell
zuerst nachdenken, mit den Sampling-Werten, die Qwen dafür empfiehlt. Es
ist standardmäßig an. Auf einer kleinen Box ist es langsam, deshalb ist das
Nachdenken auf 512 Token begrenzt, etwa anderthalb Minuten pro Antwort auf
zwei Kernen ohne Grafikkarte; schalte es aus, wenn du Antworten in wenigen
Sekunden willst. Solange es nachdenkt, zeigt der Dialog
**Denkt darüber nach…**. Wiederholt sich das Nachdenken oder läuft es über
die Grenze, hält die Box es an und stellt dieselbe Frage noch einmal ohne
Nachdenken, sodass du trotzdem eine Antwort bekommst.
