---
title: Offline und die Web-App installieren
sidebar_position: 1.6
slug: /manual/offline-and-installing
---

# Offline und die Web-App installieren

Die Web-App der Box lässt sich wie eine App auf Ihrem Computer oder Telefon
installieren, und sie speichert ihre Seiten im Browser, sodass sie sich
auch öffnen lassen, wenn die Box nicht erreichbar ist.

## Installieren \{#installing-it}

- **Chrome, Edge und andere Chromium-Browser.** Wenn der Browser die
  Web-App installieren kann, bietet ein Banner oben auf der Seite **LosOS
  installieren** an. Wählen Sie **Installieren**, oder nutzen Sie die
  Installationsschaltfläche des Browsers in der Adressleiste.
- **Safari auf iPhone und iPad.** Tippen Sie auf **Teilen** und dann auf
  **Zum Home-Bildschirm**. Das Banner auf der Seite sagt dasselbe.
- **Firefox** installiert Web-Apps auf dem Desktop nicht. Die Web-App
  funktioniert in einem Tab wie bisher.

Das Schließen des Banners merkt sich dieser Browser.

## Was offline funktioniert \{#what-works-offline}

Wenn Sie die Web-App zum ersten Mal öffnen, während die Box erreichbar
ist, speichert der Browser ihre Seiten. Danach öffnen sich die Seiten
weiterhin, wenn die Box nicht erreichbar ist, und ein Banner oben zeigt
**Offline**. Der Browser prüft, ob die Box wieder erreichbar ist, und das
Banner verschwindet von selbst, sobald sie es ist.

Offline öffnet sich die Web-App für die Person, die sich zuletzt an dieser
Box angemeldet hat. Sie merkt sich nur, wer das war, nie ein Passwort oder
einen Schlüssel, und vergisst es bei der Abmeldung. Wer sich in diesem
Browser nicht angemeldet hat, sieht die Anmeldeseite, die die Box braucht.

Offline zeigen die Seiten, was der Browser gespeichert hat. Alles, was
neue Daten von der Box anfordert, wartet, bis sie wieder erreichbar ist.

## Die installierte Web-App und die Tauri-App \{#the-installed-web-app-and-the-tauri-app}

Die installierte Web-App und ein Browser-Tab sind dieselbe Web-App mit
denselben Offline-Seiten. Die Tauri-App ist für alle, die beim Arbeiten
auch synchronisieren möchten: Sie hält Dateien über `losos` mit der Box
im Gleichschritt.
