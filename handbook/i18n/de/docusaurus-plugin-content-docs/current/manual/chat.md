---
title: Chat
sidebar_position: 4.6
slug: /manual/chat
---

# Chat

![Der Raum eines Repositorys in LosOS Chat, mit dem, was LosOS Repos dort geschrieben hat.](@site/docs/img/chat-room.png)

LosOS Chat ist ein Messenger auf dem Gerät für alle, die ein Konto bei
LosOS Login haben. Ihr schreibt euch Direktnachrichten und in Räumen, teilt
Bilder und Dateien, antwortet in Threads und reagiert auf Nachrichten.
Direktnachrichten und neue Räume sind Ende-zu-Ende-verschlüsselt, also
speichert das Gerät nur, was es selbst nicht lesen kann.

Chat verwendet Matrix, einen offenen Standard für Nachrichten, und läuft auf
dem Gerät selbst. Nichts geht an einen fremden Dienst. Der Matrix-Server auf
dem Gerät ist Synapse. Ein Gerät, das Chat schon vor dem Wechsel zu Synapse
hatte, beginnt mit einem leeren Chat: Die alten Unterhaltungen bleiben im
geteilten Speicher, aber Chat liest sie nicht mehr.

## Wann Chat da ist

Chat ist standardmäßig auf jeder Box an. Er braucht kein Mesh, keinen Edge
und keinen geteilten Speicher: Auch eine Box, die für sich allein genutzt wird,
hat ihn. **Chat** steht in der Seitenleiste der Verwaltungsseiten,
sobald die Box übernommen ist.

Chat gehört zum Konto des Besitzers auf der Box und speichert alles in dessen
Datenordner, auf der verschlüsselten Platte der Box und in ihren Backups. Ein
Mesh beizutreten, Speicher zu teilen oder das Teilen wieder zu beenden ändert
daran nichts: Räume, Nachrichten und Dateien bleiben, wo sie sind. Eine Box,
die Chat früher auf der geteilten Seite hatte, verschiebt ihre Nachrichten
einmal in den Ordner des Besitzers, beim ersten Start nach dem Update.

Mit Leuten auf anderen Boxen zu sprechen ist eine eigene Einstellung,
**Föderation** (`losos.chat.federation.enable`). Mit dem Standardnamen
`.local` erreicht sie die Boxen in deinem eigenen Netzwerk und sonst nichts.

Um Chat auszuschalten, schalte `losos.chat.enable` unter **Einstellungen** >
**Erweitert** aus. Der Eintrag in der Seitenleiste verschwindet, und die
Adresse des Chats führt zurück zu den Verwaltungsseiten.

## Anmelden

Öffne **Chat** in der Seitenleiste oder geh zu
`https://<name>.local/chat/`. Chat ist eine der [Admin-Seiten](admin-pages), neben
derselben Seitenleiste. Deine Unterhaltungen klappen dort unter **Chat** auf, und
die geöffnete nimmt den Rest des Fensters ein. Auf jeder anderen Seite zeigt sie
der Pfeil neben **Chat** mit Namen. Auf dem Telefon öffnet sich Chat mit der
Liste. Er verwendet deine Anmeldung bei LosOS Login.
Ein eigenes Chat-Passwort gibt es nicht.

Wenn du dich bei LosOS Login abmeldest, meldet sich auch Chat ab. Wenn eine
Administratorin oder ein Administrator jemanden unter **Einstellungen** >
**Benutzer** entfernt, werden die Chat-Geräte dieser Person sofort
abgemeldet.

Die Chat-Adresse aller ist `@<Anmeldename>:<name>.local`, zum Beispiel
`@eva:mattbox.local`.

## Nachrichtenschlüssel

Deine verschlüsselten Nachrichten brauchen Schlüssel, und Chat erstellt und
speichert sie für dich. Der Passkey, mit dem du dich bei LosOS Login
anmeldest, öffnet sie. Du musst keinen Schlüssel aufschreiben.

Beim ersten Öffnen von Chat fragt dein Browser nach diesem Passkey. Bestätige
ihn so, wie du diesen Computer oder dein Telefon entsperrst (Fingerabdruck,
Gesicht, PIN oder Sicherheitsschlüssel). Chat erstellt dann deine Schlüssel,
versiegelt sie mit dem Passkey und bewahrt die versiegelte Kopie auf der Box
auf. Nur dein Passkey öffnet sie: weder die Box noch ihre Administration noch
die anderen Personen darauf.

Meldest du dich nur mit einem Passwort an, öffne **Nachrichtenschlüssel**
unter der Liste der Unterhaltungen und klick auf **Passkey hinzufügen**. LosOS
Login fragt noch einmal nach deinem Passwort und fügt den Passkey zu [deinem
Konto](sign-in-and-spare-key#your-account) hinzu. Ab dann fragt es bei jeder
Anmeldung mit Passwort auch nach dem Passkey, oder nach einer
Authenticator-App, wenn du eine hast.

Wenn du Chat in einem anderen Browser oder auf einem anderen Computer
öffnest, fragt dein Browser einmal nach dem Passkey, und deine früheren
Nachrichten öffnen sich. Dein Passkey muss dieses Gerät erreichen: ein
Passkey, den dein Telefon oder dein Passwortmanager synchronisiert,
funktioniert überall, wo du dort angemeldet bist. Ein
Sicherheitsschlüssel funktioniert dort, wo du ihn ansteckst.

Fragt dein Browser nicht von selbst oder hast du seine Abfrage
geschlossen, öffne **Nachrichtenschlüssel**, klick auf **Deinen Passkey
verwenden** und bestätige ihn. Eine Nachricht, die dieses Gerät noch nicht
lesen kann, hat daneben eine Schaltfläche **Nachrichtenschlüssel**, die
dieselbe Stelle öffnet.

Manche Passkeys melden dich an, können aber keine Nachrichten öffnen, und
**Nachrichtenschlüssel** sagt dir das. Oft sind es Passkeys, die du angelegt
hast, bevor LosOS das verlangt hat. Entferne einen solchen Passkey unter
**Einstellungen** > **Dein Konto** und füge ihn neu hinzu.

Ein Passkey gehört zu einer Adresse der Box. Öffnest du Chat unter einer
anderen Adresse, etwa einem anderen Namen der Box, öffnet dort noch kein
Passkey deine Nachrichten. **Nachrichtenschlüssel** bietet dann **Von einem
anderen Gerät bestätigen** an: Vergleiche die Emoji, die beide Geräte zeigen,
und klick danach auf **Deinen Passkey verwenden**. So machst du das für jede
Adresse nur einmal. Eine IP-Adresse kann keinen Passkey haben, dort bestätigst
du jedes neue Gerät auf diesem Weg.

Auf einem Gerät, das deine Nachrichten lesen kann, zeigt
**Nachrichtenschlüssel** deine Geräte, und du kannst jedes einzelne
verifizieren.

Verlierst du deinen Passkey, entferne ihn unter **Einstellungen** > **Dein Konto**
und füge dort einen neuen hinzu. Öffne dann auf einem Gerät, das deine
Nachrichten noch lesen kann, **Nachrichtenschlüssel** und klick auf **Deinen
Passkey verwenden**. Ohne den Passkey und ohne ein solches Gerät kann
niemand die früheren Nachrichten öffnen, auch die Administration der Box
nicht. Ein Passkey, den dein Passwortmanager synchronisiert, ist sicherer als
einer, den es nur auf einem Gerät gibt.


## Super-duper-sicherer Nachrichtenmodus

Super-duper-sicherer Nachrichtenmodus fügt eigene SimpleX-Unterhaltungen
hinzu, zwischen zwei Personen und in Gruppen, neben normalem Matrix-Chat:
keine Benutzerkennungen, einmalige Einladungen,
Double-Ratchet-Ende-zu-Ende-Verschlüsselung mit Post-Quantum-Schutz, Tor;
nur Text. Er ist standardmäßig an; ausschalten unter **Einstellungen** >
**Funktionen**. Mehr unter [Super-duper-sicherer
Nachrichtenmodus](super-duper-secure-messaging).

## Jemandem schreiben

- **Eine Direktnachricht:** Klick auf **Jemandem schreiben**, das Symbol neben **Personen**, und wähle eine
  Person. In der Liste stehen alle mit einem Konto bei LosOS Login auf dem
  Gerät und alle deine [Kontakte](contacts) mit einer Chat-Adresse. Der Knopf
  **Chat** auf der Seite eines Kontakts öffnet dieselbe Unterhaltung. Der
  Tag-Knopf neben einer Person in dieser Auswahl vergibt einen
  [Tag](contacts#tags) in deinen Kontakten; ist sie noch nicht dort, wird sie
  damit hinzugefügt.
- **Ein Assistent:** Klick auf **Neuer Assistent** in der Auswahl **Jemandem schreiben**.
  Der gleiche kompakte Dialog wie unter **Einstellungen > Assistenten** stellt
  Name, Farbe, Maskottchen und Sichtbarkeit ein; nach dem Speichern steht der
  Assistent in dieser Auswahl als Beteiligter, dem du schreiben kannst. Sein Modell
  wählst du danach in den Einstellungen.
- **Ein Raum:** Klick auf **Neuer Raum**, das Plus neben **Räume**, gib ihm einen Namen und wähle, ob
  er auf dem Gerät öffentlich ist oder nur auf Einladung. Personen lädst du
  über die Kopfzeile des Raums ein.
- **Räume zum Beitreten finden**, das Personensymbol neben **Räume**, listet die öffentlichen Räume auf dem Gerät.
- **Eine Unterhaltung findest du** über die Suche oben in der Seitenleiste
  (Strg+K). Sie findet Unterhaltungen nach Namen von jeder Seite aus.

## In einer Unterhaltung

Fahr mit dem Zeiger über eine Nachricht, um darauf zu antworten, im Thread
zu antworten, sie zu bearbeiten oder zu löschen. Die schnellen Reaktionen
erscheinen in einer Leiste darunter: Drück eine, um sie hinzuzufügen, und noch
einmal, um sie zu entfernen. Ein
Rechtsklick auf die Nachricht bietet dasselbe und dazu das Kopieren ihres
Texts. Die
Threads eines Raums stehen unter ihm in der Seitenleiste, der neueste
zuerst; ein Klick öffnet einen, der Pfeil oben führt zurück.

Während jemand schreibt, steht **Eva schreibt…** über den Nachrichten,
und neben dem Namen der Unterhaltung in der Seitenleiste stehen drei Punkte.
Beides verschwindet, sobald die Person sendet oder aufhört zu schreiben. In
einem Raum stehen daneben die Gesichter der Personen, die schreiben, und eine
Zahl für alle, die nicht mehr hinpassen. Zeig
in der Seitenleiste auf eine Unterhaltung, um ihre letzte Nachricht zu lesen.

Bilder, Videos und Dateien hängst du mit der Büroklammer an, durch Einfügen
oder durch Hineinziehen. In einem verschlüsselten Raum werden sie
verschlüsselt, bevor sie deinen Browser verlassen. Das Mikrofon nimmt eine
Sprachnachricht auf. Ein Video oder Ton über 4 MB lädt erst, wenn du auf
Wiedergabe drückst.

Hat das Gerät LosOS Cloud, schickt die Wolken-Schaltfläche neben der
Büroklammer Dateien direkt aus deiner Cloud. Eine Datei, die dir jemand
schickt, hat auf ihrer Karte eine Wolken-Schaltfläche und im Rechtsklickmenü
**In LosOS Cloud speichern**: Sie wird entschlüsselt im Ordner **Chat** deiner
Cloud gespeichert, und die Schaltfläche öffnet sie danach dort. Schickst du in
LosOS Cloud eine Datei in den Chat, fragt der Chat, in welche Unterhaltung
sie geht.

## Eine Nachricht formatieren

Das Eingabefeld unterstützt Markdown, dieselbe Schreibweise wie Notes. Du
siehst es schon beim Tippen: `**bold**`, `*italic*`, `~~strike~~`,
`==highlight==`, `` `code` ``, abgegrenzte Codeblöcke, Listen,
Aufgabenlisten `- [ ]`, Zitate `>`, Überschriften, Links, Tabellen, Mathe
`$x^2$` und Callouts `> [!tip]`. Die Markierungen bleiben im Text; sie
sind gedimmt, solange der Cursor darin ist, und blenden aus, wenn du
weitergehst. Es gibt keine Symbolleiste.

Enter sendet, Shift+Enter beginnt eine neue Zeile (und setzt eine Liste
fort).

Nachrichten kommen genauso gezeichnet an: fett, Listen, Tabellen,
Aufgabenlisten (nur zum Lesen), Mathe, Callouts und farbiger Code in den
Sprachen, die Notes einfärbt.

Was Chat absichtlich aus Notes weglässt und wie getippt zeigt:
`[[wikilinks]]` und `![[embeds]]` (Chat hat kein Vault; mit @ verlinkst du
eine Person, eine Datei oder ein Issue), Eigenschaften oben,
`%%comments%%` (sie würden Wörter vor dem Leser verstecken), `#tags`,
Fußnoten, MDX-Komponenten und Bilder aus dem Web (als Link gezeigt).

Gesendet wird der Markdown-Text selbst, andere Matrix-Apps zeigen ihn als
einfachen Text.

Eine kleine Reihe von Profilbildern unter einer Nachricht zeigt, wer bis dorthin
gelesen hat.

![Jurajs Unterhaltung mit Eva Lipková in LosOS Chat: Ihr Thread ist eine Zeile unter Evas Namen in der Seitenleiste, daneben seine bearbeitete Nachricht zu den Bootzeiten, ihre Frage mit zwei Reaktionen und einer Antwort in einem Thread, seine Antwort mit einem Bild, und die Büroklammer, die Cloud-Taste und das Mikrofon.](@site/docs/img/chat-de.png)

## GIFs

Eine Administratorin oder ein Administrator kann erlauben, GIFs zu senden,
von GIPHY, von Tenor oder von beiden. Bis dahin ist beides aus, denn ein GIF
ist ein Bild einer Firma außerhalb der Box, und diese Firma sieht, wer es
anschaut.

**GIPHY.** Hol dir einen API-Schlüssel im Entwickler-Dashboard von GIPHY,
setz dann unter Einstellungen › Erweitert `chat.gifs.giphy.key` darauf und
wähl mit `chat.gifs.giphy.rating` die stärkste Altersfreigabe, die eine Suche
zeigen darf (ohne Änderung `g`). Schalte GIPHY danach unter Einstellungen ›
Funktionen ein; der Schalter wartet auf den Schlüssel, und ohne ihn bleibt
GIPHY aus.
Die GIF-Taste neben der Emoji-Taste im Eingabefeld sucht dann auf GIPHY
oder zeigt, was gerade beliebt ist, und ein Klick sendet das GIF. Die
Bedingungen von GIPHY verlangen, dass die Suche und jedes Bild direkt vom
Browser zu GIPHY gehen, nie über die Box, also sieht GIPHY, wonach gesucht
wird und welche GIFs angeschaut werden. Die Box behält keine Kopie: Die
Nachricht enthält die ID des GIFs und einen Link darauf bei GIPHY, und
andere Matrix-Apps zeigen diesen Link. Das Zeichen von GIPHY bleibt unten im
Auswahlfenster; fahr mit dem Zeiger über das Zeichen daneben, um zu lesen,
was zu GIPHY geht, und klick darauf für die Bedingungen und die
Datenschutzerklärung von GIPHY. Einen neuen Schlüssel begrenzt GIPHY auf
100 Suchen pro Stunde für die ganze Box; GIPHY hebt das auf, sobald es die
App freigibt.

**Tenor.** Google hat die Suche von Tenor im Juni 2026 für andere Apps
geschlossen, daher öffnet der Tenor-Tab im Auswahlfenster die Seite von
Tenor in einem neuen Tab. Kopier dort den Link eines GIFs und füg ihn als
Nachricht ein. Mit `chat.gifs.tenor.enable` zeigt LosOS Chat so einen Link
als Tenors eigene Einbettung des GIFs. Diese Einbettung lädt die Tracker von
Google und Facebook für alle, die sie sehen, und funktioniert nur in
Chromium-basierten Browsern (Chrome, Edge, Brave und die LosOS-App unter
Windows); andere Browser zeigen den Link.

Im Super-duper-sicheren Nachrichtenmodus werden GIFs nie angeboten.

## Andere Matrix-Apps

Andere Matrix-Apps wie Element auf dem Handy oder dem Computer melden sich
über LosOS Login beim Chat des Geräts an:

1. Wähle in der App die Anmeldung bei einem anderen Server und gib die
   Adresse des Geräts ein, zum Beispiel `https://mattbox.local`.
2. Wähle **Continue with LosOS Login**. Die App öffnet LosOS Login in einem
   Browser; melde dich dort an wie auf den Verwaltungsseiten.
3. Zurück in der App bist du im Chat als du selbst, mit deinen Räumen und
   Leuten.

Die App muss dem Zertifikat des Geräts vertrauen: Installiere zuerst das
Zertifikat des Geräts auf diesem Gerät (der Einrichtungsassistent bietet es
an), oder erreiche das Gerät über einen Edge, dessen Namen Zertifikate
haben, denen jedes Gerät vertraut. Wie die Chat-Seite erreichen auch andere
Apps das Gerät aus seinem Netzwerk oder über einen Edge.

So eine App bleibt angemeldet, bis du dich in der App abmeldest oder dich
jemand vom Gerät entfernt, was alle deine Chat-Geräte abmeldet. Das Abmelden
bei LosOS Login im Browser meldet die App nicht ab. Wer auf das eigene Konto
beschränkt oder stummgeschaltet ist, ist es auch in der App.

In LosOS Chat gestartete Anrufe klingeln nur in LosOS Chat.

Fragt eine angemeldete App plötzlich erneut nach der
Anmeldung, melde dich noch einmal über LosOS Login an. Die Box führt eine
Liste, welche Chat-Geräte zur Chat-Seite gehören; lässt sich diese Liste
nicht lesen, legt die Box sie neu an, und eine vorher angemeldete App zählt
dann als Chat-Seite und muss sich neu anmelden. LosOS Chat selbst ist davon
nicht betroffen.

## Andere LosOS-Boxen \{#other-losos-boxes}

Der Chat erreicht die LosOS-Boxen in deinem Netz. Schreib von
`mattbox.local` an `@eva:kitchenbox.local`, und die Nachricht geht von einer
Box zur anderen, ohne das Netz zu verlassen. Eine Box mit einem
`.local`-Namen antwortet anderen Chat-Servern nur aus dem Netz, in dem sie
steht.

![Derselbe Raum im Chat einer zweiten Box, von kitchenbox.local aus beigetreten.](@site/docs/img/chat-other-box.png)

Um auch Leuten auf Matrix-Servern im Internet zu schreiben, braucht das Gerät
eine eigene Domain, die sie erreichen. `losos.chat.federation.enable` unter
**Einstellungen** > **Erweitert** schaltet die Verbindung zu anderen
Servern ganz aus.

Ein Repository in [LosOS Repos](losos-repos#a-chat-room-for-a-repository) kann
hier einen Raum haben, in den LosOS Repos schreibt, was darin passiert. Leute
von anderen Boxen melden sich bei LosOS Repos auch mit ihrer Chat-Adresse an.
