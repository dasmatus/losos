---
title: Ohne JavaScript
sidebar_position: 1.5
slug: /manual/without-javascript
---

# Ohne JavaScript

Die Admin-Seiten funktionieren auch in einem Browser mit abgeschaltetem
JavaScript. Öffne die Box unter ihrer gewohnten Adresse, und der Browser wird
auf dieselbe Seite unter `/basic/` geschickt: aus
`https://<adresse>/settings/network` wird
`https://<adresse>/basic/settings/network`. Die Box erzeugt diese Seiten
selbst und schickt sie als fertiges HTML, mit derselben Seitenleiste,
derselben oberen Leiste, denselben Farben und Schriften wie die gewohnten
Seiten.

Das hilft, wenn ein Browser Skripte blockiert, etwa mit NoScript oder durch
eine Firmenrichtlinie, oder wenn die gewohnten Seiten nicht laden.

![Die Übersicht mit abgeschaltetem JavaScript: die Seitenleiste, der Name der Box und die Kacheln, so wie die gewohnte Seite sie zeigt.](@site/docs/img/without-javascript-de.png)

## Eine neue Box einrichten \{#setting-up-a-new-box}

Auch der [erste Start](../start/first-run) läuft ohne JavaScript, mit
denselben fünf Schritten, Texten und demselben Aussehen. Solange die Box
niemandem gehört, führt jede Adresse dorthin. Zum nächsten Schritt kommst du
mit dem Knopf. Ein paar Dinge sind anders:

- **Die Passwortregeln** werden zusammen abgehakt, sobald das Passwort alle
  vier erfüllt, nicht einzeln.
- **Den Ersatzschlüssel** markierst du mit einem Klick. Kopiere ihn mit
  Strg+C oder drucke die Seite mit Strg+P, gedruckt wird nur der Schlüssel.
- **Ein Passkey** braucht JavaScript. Füge ihn später in den Einstellungen
  hinzu.

Öffne die Box wenn möglich über `https://`: Der letzte Schritt meldet dich
dann an. Bleibst du bei `http://`, macht der Browser mit dem Ersatzschlüssel
weiter und löscht ihn, sobald du den Browser schließt.

## Anmelden \{#signing-in}

Melde dich mit deinem Namen und Passwort an, wie bei LosOS Login. Fragt dein
Konto nach einem Code aus einer Authenticator-App, fragt die nächste Seite
danach. Ein Passkey braucht JavaScript, ein Konto, das sich damit anmeldet,
kann sich hier also nicht anmelden. Nimm stattdessen den
Ersatz-Admin-Schlüssel. Der Browser behält ihn, bis du ihn schließt.

Anmelden geht nur über https, wie bei LosOS Login, eine `http://`-Adresse
wird also auf `https://` umgeleitet. Über `http://` laufen nur der erste
Start und ein Browser, der den Ersatzschlüssel daraus noch hat.

## Was funktioniert \{#what-works}

- **Übersicht.** Die Begrüßung, ob die Box antwortet, Links zu deinen zuletzt
  geänderten Dateien, Repositorys und Aufgaben, und die schnelle Nachricht,
  die LosOS Chat öffnet.
- **Speicher.** Wie viel Platz belegt und frei ist, und das Nutzen der
  Reserve, das vorher nachfragt.
- **Netzwerk.** Der Name der Box, die Erreichbarkeit von außerhalb deines
  Zuhauses und deine eigenen Domains: eine hinzufügen, ihre zwei Einträge
  sehen und sie entfernen.
- **Hardware** und **Sicherheit.** Jeder Schalter auf diesen Bereichen.
- **Suche.** Findet eine Seite der Box über ihren Namen.
- **Aussehen.** Dein eigener Hintergrund, schlicht oder ein Bild, das die
  Box mitbringt, und der Schleier darüber. Ein eigenes Bild lädst du mit
  eingeschaltetem JavaScript hoch.
- **Design, Sprache und die Seitenleiste.** Hell, dunkel oder wie der Browser
  und die Sprache, in deinem Menü oben rechts, und die auf Symbole
  eingeklappte Seitenleiste. Der Browser speichert das.

Eine Änderung zeigt sich in der Anwenden-Leiste unten im Bereich, die die
Änderungen zählt. **Anwenden** baut die Box neu wie auf den gewohnten Seiten,
und die Seite lädt sich alle paar Sekunden selbst neu, bis der Neubau fertig
ist, und sagt dann, ob er geklappt hat. **Verwerfen** macht die Änderungen im
Bereich rückgängig.

Seiten, die es hier noch nicht gibt, etwa Store, Mesh oder LosOS Cloud,
sagen, dass sie JavaScript brauchen, und ändern nichts.

## Was nicht funktioniert \{#what-does-not-work}

- Die Widget-Tafel auf der Übersicht. Ihre Widgets laufen im Browser und
  brauchen ein Skript.
- Alles, was sich bei geöffneter Seite aktualisiert, außer dem Neubau. Lade
  die Seite neu, um zu sehen, was sich geändert hat.

## Warum die Seite gleich aussieht \{#why-the-page-looks-the-same}

Die Seiten ohne JavaScript nutzen das Stylesheet und die Texte der gewohnten
Seiten. Menüs, das Einklappen der Seitenleiste und der Dialog, der vor dem
Nutzen der Reserve nachfragt, öffnen und schließen sich allein mit CSS.
Hinweise gleiten herein und verschwinden von selbst, ebenfalls mit CSS, und
bleiben auf der Seite, wenn dein System auf weniger Bewegung eingestellt ist.

## Dieses Handbuch \{#this-handbook}

Das Handbuch lässt sich auch ohne JavaScript lesen, auf der Box und im Web.
Auf dem Handy öffnet **Mehr** in der Leiste unten die Kapitel als
Seitenblatt. Ein Kapitel in der Seitenleiste klappt an Ort und Stelle auf,
und **Auf dieser Seite**, das Sprachmenü und Hell, Dunkel oder die Wahl des
Browsers funktionieren. Das gilt auch für den Knopf, der die Seitenleiste
einklappt. Ein gewähltes Aussehen und eine eingeklappte Leiste gelten nur
für die Seite, auf der du sie gewählt hast. Die
Suche braucht JavaScript, darum öffnet die Suchtaste stattdessen eine Liste
aller Seiten, die die Suchfunktion deines Browsers durchsucht.
