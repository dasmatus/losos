---
title: Aussehen und Widgets
sidebar_position: 5
slug: /manual/look-and-widgets
---

# Aussehen und Widgets

## Dein Board \{#your-board}

Das Board der Übersicht fasst bis zu 12 Widgets. **Widget hinzufügen**
öffnet die Galerie mit den drei [Widget-Typen](../types/widget-types). Du
kannst jede Kachel nach vorn oder nach hinten schieben oder sie entfernen.
Ein Widget, das scheitert, zeigt den Fehler in seiner Kachel, mit **Erneut
versuchen**. Das Board gehört zu dem Browser, in dem du es angeordnet hast.
Ein anderer Rechner zeigt sein eigenes Board. Ein eingebautes Widget oder
eines aus Messwerten hinzuzufügen ändert nichts auf der Box und startet
nichts.

![Die Übersicht mit dem Hintergrund Gezeiten und einem von Hand geschriebenen Widget Begrüßung oben auf dem Board.](@site/docs/img/overview-tide-de.png)

## Einstellungen → Aussehen \{#settings--look}

Diesen Bereich haben alle, die angemeldet sind. Der Hintergrund darauf
gehört nur dir: Alle auf der Box wählen ihren eigenen, und deiner erscheint in
jedem Browser, in dem du dich anmeldest, LosOS Cloud und LosOS Repos
eingeschlossen. Eine Änderung wirkt, sobald du sie speicherst, ohne
Neuaufbau.

![Einstellungen, Aussehen: die Hintergründe Schlicht, Gezeiten, Raster, Abenddämmerung, Pixel und dein eigenes Bild oder GIF, der Schieberegler für den Schleier und die von Hand geschriebenen Widgets auf dieser Box.](@site/docs/img/settings-look-de.png)

- **Dein Hintergrund**: Alle beginnen mit Pixel, einem Feld aus langsam
  wandernden Quadraten in deiner Farbe. Du kannst eines von drei
  mitgelieferten Bildern wählen (Gezeiten, Raster, Abenddämmerung), ein
  eigenes GIF, PNG, JPEG oder WebP bis 24 MiB hochladen oder Schlicht nehmen.
  Ein GIF läuft hinter deinen Seiten. Wünscht dein Gerät weniger Bewegung,
  stehen Pixel und GIF still.
- **Schleier**: legt die Seitenfarbe über das Bild, von 20 % bis 90 %, damit
  Text im hellen und im dunklen Design lesbar bleibt.
- **Von Hand geschriebene Widgets**: die von Hand geschriebenen Widgets, die
  auf dieser Box gespeichert sind, für die Leute, die das Aussehen der Box
  ändern dürfen. Du kannst jedes bearbeiten oder löschen.

## Die rote Linie unter Floskeln \{#the-red-line-under-stock-phrases}

Die Weboberfläche verwendet die Schrift Slop Sans. Sie erkennt abgedroschene
englische Wendungen wie „let that sink in“ und unterstreicht sie rot, wo immer
sie stehen: in dem, was du schreibst, in Nachrichten und Mails von anderen und
auf den Wiki- und Forumseiten, die du veröffentlichst. Das macht die Schrift
selbst, kein Text wird irgendwohin gesendet. Die Linie ist ein Hinweis zum
Stil, kein Rechtschreibfehler und kein Beweis dafür, wer den Text geschrieben
hat. Auf gedruckten Seiten fehlt sie.

## Ein Widget schreiben \{#writing-a-widget}

**Eins schreiben**, in der Galerie oder im Bereich Aussehen, öffnet einen
Editor mit den Dateien des Widgets, einer Live-Vorschau und einem Tab mit
Hilfe. Die Vorschau ist der echte Rahmen in der Sandbox. Das Widget bekommt
die Messwerte und Farben der Box über das Objekt `losos`, das auf der Seite
[Widget-Typen](../types/widget-types#written-by-hand) beschrieben ist, und
sonst nichts. Es hat keinen Admin-Schlüssel, keine API und keinen Zugriff
auf die Seite um es herum. Es darf Daten aus dem Internet laden.

Ein neues Widget beginnt mit drei Dateien: `index.html`, das `style.css` und
`app.js` einbindet. **Datei hinzufügen** fügt eine weitere hinzu, etwa
`data.json`, die das Skript per `fetch` lädt, oder `dot.svg` für ein
`<img>`. Der Editor macht beim Tippen Vorschläge: das Objekt `losos`, die
Namen der Messwerte, die Farbvariablen der Box nach `var(--` und die eigenen
Dateinamen des Widgets. Strg+Leertaste fragt überall nach Vorschlägen,
und ein Fehler im Skript bekommt eine rote Linie
([Hilfe beim Schreiben von Code](../reference/code-editors.md)).

![Der Widget-Editor: links die Dateien und ihr Code, rechts die Live-Vorschau im echten Sandbox-Rahmen, und der Tab mit Hilfe.](@site/docs/img/widget-write-one-de.png)

:::warning[Lies eingefügten Code zuerst]
Ein von Hand geschriebenes Widget läuft in jedem Browser, der die Box
öffnet. Lies alles, was du aus dem Internet einfügst, bevor du es behältst,
wie es auch der Hinweis über dem Editor sagt.
:::
