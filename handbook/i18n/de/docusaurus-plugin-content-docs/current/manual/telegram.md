---
title: LosOS in Telegram
sidebar_position: 10.2
slug: /manual/telegram
---

# LosOS in Telegram

Die LosOS-App läuft auch in Telegram, als Mini App: eine Webseite, die ein
Telegram-Bot öffnet. Sie hat dieselben Startbildschirme wie die App und zeigt
danach die Webseiten deiner Box, dieselben wie im Browser. Du meldest dich bei
LosOS Login auf der Box an.

Einen gemeinsamen LosOS-Bot gibt es nicht. Du legst deinen eigenen an, und er
braucht keinen Server.

## Den Bot anlegen \{#make-the-bot}

1. Öffne in Telegram [@BotFather](https://t.me/BotFather), sende `/newbot` und
   wähle einen Namen. Als Antwort kommt ein Token. Wer das Token hat, steuert
   den Bot, also gib es nicht weiter.
2. Speichere das Token in einer Datei auf einem Rechner, der
   [Bun](https://bun.sh) und eine Kopie des LosOS-Repositorys hat. Führe dann
   im Repository aus:

   ```sh
   bun packaging/telegram/set-up.ts < token.txt
   ```

   Der Bot bekommt damit seine Schaltfläche **Open** und seine Beschreibung auf
   Englisch, Slowakisch und Deutsch. Das Skript zeigt das Token nicht an und
   speichert es nicht. Lösche `token.txt` danach.
3. Öffne deinen Bot in Telegram und drücke **Open**.

Für einen Link, der die App sofort öffnet, sende @BotFather `/mybots`, wähle
den Bot und gib unter **Bot Settings** > **Configure Mini App** die Adresse
`https://losos.dasmat.us/telegram/` an. Danach öffnet
`https://t.me/<bot>?startapp` die App, und
`https://t.me/<bot>?startapp=switch` öffnet sie mit der Frage, welche Box du
möchtest.

## Deine Box öffnen \{#open-your-box}

Die App fragt einmal nach deiner Box und öffnet beim nächsten Mal dieselbe.
Eine andere öffnest du über **Box wechseln** im Menü unter deinem Bild oder
über die Einstellungen in Telegrams eigenem Menü für die App.

Telegram öffnet eine Box nur über https und nur mit einem Zertifikat, dem das
Gerät vertraut. Was du erreichst, hängt deshalb davon ab, wo du bist:

| Wo du bist | Was du eingibst | Was sich öffnet |
| --- | --- | --- |
| Im Netzwerk der Box | `<name>.local` oder die Adresse der Box, sobald das [Zertifikat der Box](../start/first-run#step-1-trust-this-box) auf dem Gerät installiert ist | Alle Seiten, wie im Browser |
| Überall sonst | Die öffentliche Adresse der Box, falls sie einen [Edge](../in-depth/master-proxy) hat | LosOS Cloud und LosOS Repos |

Die Admin-Seiten bleiben von außen geschlossen, in Telegram wie im Browser.

In Telegram kann die App das Netzwerk nicht durchsuchen, darum zeigt sie die
Boxen in deiner Nähe nicht an. Du gibst den Namen selbst ein.

In Telegram für das Web öffnet sich die Box in einem neuen Browser-Tab, weil
eine Box ihre Seiten nicht im Rahmen einer anderen Seite anzeigen lässt.

## Was Telegram sehen kann \{#what-telegram-can-see}

Die Seiten der Box laufen in der Webansicht der Telegram-App. Sie gehen nicht
über Telegrams Server: Dein Gerät spricht direkt mit der Box. Die Telegram-App
selbst steuert diese Webansicht aber und könnte lesen, was sie zeigt. Wenn das
für deine Dateien nicht in Frage kommt, nimm die
[LosOS-App](offline-and-installing) oder einen Browser.

Die Startseite liest nicht, wer du auf Telegram bist. Die Liste deiner Boxen
speichert sie nur auf dem Gerät, im Speicher der Webansicht.
