---
title: KI-Werkzeuge auf deinem Computer
sidebar_position: 10.5
slug: /manual/ai-agents
---

# KI-Werkzeuge auf deinem Computer

Der Terminal-Client findet die KI-Werkzeuge auf deinem Computer und kann
den **LosOS-Begleiter** in sie einbauen. Mit dem Begleiter kann ein
Werkzeug deine Dateien in LosOS Cloud und deine Repositories in LosOS Repos
durchsehen, sodass du es nach deinen eigenen Notizen und deinem Code fragen
kannst, und auf der Box mehr tun, wenn du es erlaubst. Standardmäßig liest er
nur.

Das läuft auf deinem Computer, im Terminal-Client, weil die Admin-Seiten keinen
Zugriff auf deinen Computer haben. Der Begleiter meldet sich mit LosOS Login
an, der Anmeldung der Box selbst, in deinem Browser.

## Welche Werkzeuge

| Werkzeug | Wie der Begleiter hineinkommt |
|---|---|
| Claude Code | als Plugin, über `claude plugin` |
| GitHub Copilot CLI | als Plugin, über `copilot plugin` |
| Codex | als Plugin, über `codex plugin` |
| Gemini CLI | als Erweiterung, über `gemini extensions` |
| Qwen Code | als Erweiterung, über `qwen extensions` |
| opencode | ein Eintrag in `~/.config/opencode/opencode.json` |
| Claude Desktop | ein Eintrag in `~/.config/Claude/claude_desktop_config.json` |
| Cursor | ein Eintrag in `~/.cursor/mcp.json` |
| VS Code und VSCodium | ein Eintrag in `mcp.json` in den Benutzereinstellungen des Editors |
| Cline | ein Eintrag in seinen MCP-Einstellungen in VS Code |
| T3 Code | ein Eintrag in `~/.config/t3/t3.json` |
| Windsurf | ein Eintrag in `~/.codeium/windsurf/mcp_config.json` |
| Zed | ein Eintrag unter `context_servers` in Zeds `settings.json` |
| LM Studio | ein Eintrag in `~/.lmstudio/mcp.json` |
| derisk Agent, auf LosOS Desktop | ein Eintrag in `~/.config/derisk-agent/mcp.json` |

Ein Werkzeug wird an seinem Programm im `PATH` oder an seinem
Einstellungsordner erkannt. `losos agents` listet, was gefunden wurde:

```sh
losos agents
```

## Den Begleiter einbauen

```sh
losos agents install --host https://mattbox.local
```

Nimm die Adresse deiner Box. Ist der Terminal-Client schon mit der Box
verbunden (siehe [Der Terminal-Client](terminal)), kannst du `--host`
weglassen.

Es fragt nacheinander nach jedem gefundenen Werkzeug. In einem Werkzeug,
zu dem du nein sagst, ändert sich nichts. Nenn die Werkzeuge, um nur diese
zu nehmen, und lass mit `--yes` die Fragen weg:

```sh
losos agents install claude-code zed --yes
```

War dieser Computer noch nie mit der Box verbunden, zeigt der Client den
Fingerabdruck des Zertifikats der Box. Vergleiche ihn mit dem, den dein
Browser für die Box zeigt, und sag ja, wenn sie übereinstimmen. Von da an
verbindet sich der Begleiter nur mit einer Box mit diesem Zertifikat.

Dann meldet sich der Begleiter an. Der Client zeigt einen Link und einen
Code:

```text
Der Begleiter meldet sich bei https://mattbox.local mit LosOS Login an. Öffne diesen Link im Browser, melde dich an und erlaube den LosOS-Begleiter:
  https://mattbox.local/auth/consent/openid/device-authorization?user_code=WDJBMJHT
Die Seite zeigt den Code WDJBMJHT. Warte auf die Freigabe…
```

Öffne den Link, melde dich bei LosOS Login an wie immer, mit deinem
zweiten Schritt, wenn du einen hast, prüfe, dass die Seite denselben Code
zeigt, und wähle **Accept**. Das Terminal macht danach von selbst weiter.

Bevor der Client eine Einstellungsdatei ändert, kopiert er sie nach
`~/.local/share/losos/companion/backups/`. Er ändert nur seinen eigenen
Eintrag und lässt deine Kommentare und deine anderen Server, wie sie waren.
Starte ein Werkzeug, das offen war, neu, damit es den Begleiter lädt.

Gemini CLI fragt, ob du dem Ordner vertraust, aus dem es installiert. Dein
Ja zu Gemini CLI beantwortet auch diese Frage: Der Client setzt nur den
eigenen Ordner des Begleiters auf die Liste der vertrauenswürdigen Ordner
von Gemini und streicht ihn wieder, wenn du den Begleiter entfernst. Gemini
CLI startet MCP-Server, auch den Begleiter, nur in Ordnern, denen du
vertraust.

## Was der Begleiter kann

Sobald er drin ist, bekommt das Werkzeug vom Begleiter ein Werkzeug für
jede Sache, die die Box kann: Dateien, Fotos, Kalender und Kontakte in
LosOS Cloud, LosOS Repos, LosOS Mail, LosOS Chat, Office, die Apps, die
Einstellungen der Box und den Rest. Jedes sagt, was es tut und was es
braucht, also kannst du einfach fragen.

Auf einer Box, deren Edge T3 Code hostet, können alle angemeldeten Mitglieder
mit passendem Zugriff auch die Werkzeuge der virtuellen T3-Code-Umgebung
benutzen (`t3code_exec`, `t3code_file_read`, `t3code_file_write`,
`t3code_files`), um Befehle auszuführen und Dateien in der ausbalancierten
virtuellen Maschine zu lesen, zu schreiben oder aufzulisten. Diese Werkzeuge
richten sich nach der Einstellung, ob deine KI-Werkzeuge nur lesen oder auch
ändern dürfen.
Die Route `GET /api/t3code/edge` bleibt nur für Administratoren und wird
KI-Werkzeugen nie zur Verfügung gestellt.

Lesen geht immer. Ein Werkzeug, das etwas ändert, geht erst, wenn du
deinen KI-Werkzeugen Änderungen erlaubst; bis dahin antwortet die Box,
dass deine KI-Werkzeuge nur lesen. Ein Werkzeug, das sich nicht rückgängig
machen lässt, etwa eine Datei löschen oder eine Mail senden, braucht
zusätzlich jedes Mal dein Ja: Das KI-Werkzeug muss dich fragen und das
Werkzeug beim Aufruf nennen. Auf supersichere Nachrichten haben KI-Werkzeuge
keinen Zugriff, bis du auch das erlaubst.

Manches ist nie ein Werkzeug: Zugangstokens und App-Passwörter erstellen,
Passwörter und Anmeldung, der Wiederherstellungscode und das, was deine
KI-Werkzeuge dürfen.

LosOS Mail gibt es nur auf einer Box, die ihren Speicher in einem Mesh
teilt. Notizen sind Dateien in LosOS Cloud, also findet und durchsucht der
Begleiter sie mit den Cloud-Werkzeugen.

Der Begleiter handelt als du. Jemand mit eigenem Konto auf der Box bekommt
seine eigenen Dateien, nicht deine, und die Administratorseiten nur, wenn
diese Person es erlaubt.

## Warum das sicher ist

Der Begleiter bekommt dein Passwort nie. Du gibst es in deinem Browser bei
LosOS Login ein, und LosOS Login gibt dem Begleiter zwei Tokens: eines gibt für
eine Stunde Zugriff auf die Box, das andere holt danach ein neues Paar. Wird
der Begleiter 30 Tage lang nicht benutzt, muss er sich neu anmelden.

Die Box prüft jeden Aufruf mit diesen Tokens gegen das, was du erlaubt
hast, also erreicht der Begleiter nichts, was du ihm nicht freigegeben
hast. Wer bei seinem Konto noch einen zweiten Schritt oder ein neues
Passwort einrichten muss, kann den Begleiter erst danach anmelden.

Die Tokens liegen im Schlüsselbund deiner Arbeitsumgebung, dort, wo der
Terminal-Client auch alles andere aufbewahrt. In die Einstellungen eines
KI-Werkzeugs werden sie nie geschrieben: Jedes Werkzeug startet den
Begleiter, und der Begleiter liest den Schlüsselbund.

## Wieder entfernen

```sh
losos agents remove
```

Es fragt nach jedem Werkzeug, in dem der Begleiter ist, entfernt ihn und
setzt jede Einstellungsdatei zurück, wie sie war. Ist der Begleiter in
keinem Werkzeug mehr, meldet der Client ihn ab: Er widerruft beide Tokens bei
LosOS Login und löscht sie aus dem Schlüsselbund. Die Box nimmt sie spätestens
nach einer Minute nicht mehr an.
