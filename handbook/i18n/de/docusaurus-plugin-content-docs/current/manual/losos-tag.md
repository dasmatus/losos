---
title: LosOS Tag
sidebar_position: 4.7
slug: /manual/losos-tag
---

# LosOS Tag

LosOS Tag ist der Assistent, den du im LosOS Chat ansprichst. Schreibe
`@LosOS` in eine Nachricht — oder nimm den Vorschlag an, den der
Composer zeigt, wenn Fragen im Raum unbeantwortet blieben — und die Box
antwortet im Thread mit dem, was ihre eigene Suche fand: deine Dateien
in LosOS Cloud, der Code in LosOS Repos, deine Mail, die Räume des Chats.
Nichts verlässt die Box; die Antwort läuft auf dem eigenen Modell der
Box.

Du stellst den Tag unter **Einstellungen › LosOS Tag** ein, wo du deine Bots
verwaltest, deine eigene Lesefreigabe setzt und die Fähigkeiten einer
Anfrage schreibst.

## Sichtbarkeit

Ein Bot liest mit einer der drei Einstellungen, die auch LosOS Repos einem
Repository gibt, in derselben Reihenfolge — privat, intern, öffentlich:

- **Privat**: deine eigenen Daten, deine Bots und die Leute, die du
  hinzufügst. Das ist der Standard.
- **Diese Box** (intern): alle mit einem Konto auf der Box, sobald sie
  angemeldet sind. Ein Bot mit dieser Sichtbarkeit darf alles auf der Box
  lesen.
- **Öffentlich**: alles, was die Box über die Edge zeigen darf,
  für alle, die die Box ohne Anmeldung erreichen.

Die Regel ist eine Zeile: **Ein Bot liest nur, was seine Sichtbarkeit
erlaubt.** Privat ist am stärksten eingeschränkt, öffentlich am wenigsten. Deine
eigene Freigabe (was der Tag und der Begleiter in deinen KI-Werkzeugen in
deinem Namen lesen) benutzt dieselben drei Wörter und steht auf
derselben Seite. Der Tag liest nur: Er
pusht, klont und publiziert nichts.

Egal welche Sichtbarkeit, ein Bot liest nie mehr, als du selbst öffnen
könntest: die Dateien in LosOS Cloud nur für den Eigentümer der Box, dem
sie gehören; deine eigenen Repositorys, oder als Administrator alle; deine
eigene Mail; und nur die Räume, denen du beigetreten bist. Einen privaten
Bereich, den jemand anderes eingestuft hat, behält diese Person. Auf eine
Erwähnung von einem anderen Server antwortet die Box nicht mit ihren Daten.

## Bots

Jeder Bot ist ein echter Chat-Beteiligter — `@LosOS` ist der eingebaute
— mit Name, Farbe und Maskottchen, Sichtbarkeit und Urheber. **Neuer Assistent**
öffnet einen einzigen, kompakten Dialog zum Anlegen und Bearbeiten.
Schreib dort in ein, zwei Sätzen, was der Assistent macht; das
gewählte Maskottchen zeigt der Chat. Sprich ihn in einer Nachricht an
und er antwortet; sprich zwei an und sie antworten, und eine Antwort,
die einen anderen Bot anspricht, übergibt an diesen, höchstens drei Übergaben,
sodass zwei Bots einander in einem Thread antworten können, ohne eine
Endlosschleife zu bilden. Ein Bot liest nur bis zu seiner eigenen Sichtbarkeit,
was seine Persona auch sagt: die Box setzt diese Einstellung durch, egal was das
Modell schreibt.

Du kannst einen Bot auch direkt im Chat anlegen: **Jemandem schreiben > Neuer Assistent**
öffnet denselben Dialog, und der neue Assistent steht danach in dieser Auswahl
als Beteiligter, dem du schreiben kannst.

Du siehst den Fortschritt einer Anfrage, während sie läuft. Der Assistent
schreibt sofort eine Zeile (`LosOS Tag is thinking…`), schreibt dieselbe
Zeile weiter, während er vorankommt (`is reading what it found`,
`is writing`), und setzt am Ende die Antwort an ihre Stelle — bei einer
langsamen Anfrage siehst du so, dass sie noch läuft. Die Zeile
ist englisch, in welcher Sprache die Seite auch ist.

![Ein Raum in LosOS Chat, in dem Matus @LosOS gefragt hat, welche Fähre sie gebucht haben: unter seiner Nachricht steht die eine Zeile von LosOS Tag, LosOS Tag is reading what it found…](@site/docs/img/losos-tag-status-de.png)

![Derselbe Raum, wenn die Runde fertig ist: Die Antwort steht dort, wo die Zeile war, als bearbeitet markiert.](@site/docs/img/losos-tag-answer-de.png)

## Im Gruppenchat

Ein Assistent ist Mitglied eines Raums wie alle anderen. Wähle ihn beim
Erstellen eines Raums unter **Wer dabei ist** aus oder lade ihn später ein.
Er beantwortet dann die Nachrichten, die ihn mit `@` ansprechen, ihn
erwähnen oder auf ihn antworten, und schreibt sonst nichts. In einem Raum nur
mit dir und dem Assistenten beantwortet er alles. In den Einstellungen des
Raums kannst du ihn wieder entfernen.

Eine Frage zu LosOS oder zur Box [sucht er zuerst in diesem
Handbuch](./ai.md#questions-about-losos), und die letzte Zeile der Antwort
verlinkt die Seiten.

Ein Assistent liest nur die Räume, in denen er Mitglied ist. Vor der Antwort
liest er die letzten Nachrichten des Raums, auch das, was die anderen
Assistenten dort gesagt haben, du musst dich also nicht wiederholen. Bis auf
die Fragen an ihn bleibt das Gelesene im Arbeitsspeicher und wird nie auf die
Platte geschrieben. Übergeben wird nur an einen Assistenten im selben Raum.

Assistenten können Ende-zu-Ende-verschlüsselte Räume nicht lesen. Ein Raum,
den du mit einem Assistenten erstellst, ist deshalb nicht verschlüsselt, und
der Dialog sagt dir das. Eine Einladung in einen verschlüsselten Raum lehnt
der Assistent ab, und schaltet jemand die Verschlüsselung in einem Raum ein,
in dem er schon ist, verlässt er ihn.

Räume mit Assistenten sind normale Matrix-Räume und funktionieren genauso in
Element oder jeder anderen Matrix-App, die an deiner Box angemeldet ist.

## Fähigkeiten

Eine Fähigkeit ist eine Anweisung, die einer Anfrage beigefügt wird — die
mitgelieferten kommen mit der Box (*Finde, wo ich es schrieb*, *Fasse
diesen Thread zusammen*, *Was habe ich verpasst*, *Plane es*), und
eigene kannst du schreiben. Eine Fähigkeit hebt nie eine Sichtbarkeit
und vergibt nie ein Werkzeug; sie sagt nur, wie die Antwort anzugehen
ist.

## Was die Tag niemals tut

Bei jeder Sichtbarkeit ruft eine Tag niemals `sudo` oder eine Shell auf,
kauft, verkauft, vermietet oder verleiht niemals Speicher oder Rechenzeit
und öffnet niemals etwas auf der Festplatte in den Verzeichnissen des
Eigentümers — dessen Dateien werden über die eigene Anwendung von
LosOS Cloud gelesen und geschrieben, nicht über einen Assistenten.
Websuche und Browser-Aktionen laufen über natives Tool-Calling auf dem
selbstgehosteten Unsloth-Endpunkt der Box; Anfragen bleiben auf der
Box, keine Namen, Dateien oder Mails verlassen die Box, nichts geht an
einen gehosteten Dienst.

## Größere Modelle, über das Mesh

Assistenten nutzen das eine Modell der Box, dasselbe wie jede andere
KI-Funktion: (`ai.model`, Qwen 3.5 0.8B oder 2B nach dem Speicher der
Box; siehe [KI](./ai.md)). Ein Assistent mit
eigenem Modell behält es, und eine Box mit mehr Speicher kann `ai.model`
auf ein größeres setzen.
Eine Box, die selbst dafür zu wenig Speicher hat, nutzt stattdessen ein Modell
über das Netzwerk: In einem Mesh betreibt die Edge einen Kopf pro Modellgruppe
und die Boxen leihen ihr ihren Speicher ([das Mesh](../in-depth/mesh),
[KI-Modelle](../in-depth/ai-models)), sodass eine 4-GiB-Box Qwen 3.8 Max oder
DeepSeek R1 fragen kann — der Kopf antwortet, die verleihenden Boxen haben die
Gewichte im Speicher. Die Warteschlange pausiert, worauf niemand wartet, solange
die Box wenig Speicher hat, und nimmt es von selbst wieder auf; nichts wird
verworfen.
