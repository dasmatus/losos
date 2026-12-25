---
title: Anmeldung und der Ersatzschlüssel
sidebar_position: 2
slug: /manual/sign-in-and-spare-key
---

# Anmeldung und der Ersatzschlüssel

Jede Person meldet sich an den Admin-Seiten bei LosOS Login, der
Anmeldeseite der Box, mit ihrem eigenen Anmeldenamen und Passwort an. Die
Box hat außerdem einen Ersatz-Admin-Schlüssel, der bei der Einrichtung
einmal gezeigt wird.

## Dein Anmeldename und dein Passwort \{#your-sign-in-name-and-password}

Der Passwort-Schritt des Assistenten fragt nach einem Anmeldenamen und einem
Passwort. Wer ihn abschließt, wird der erste Administrator der Box. Dasselbe
Passwort wird auch das Passwort des Besitzers für LosOS Cloud, ein Passwort
gilt also für beides.

Ein Anmeldename ist kleingeschrieben. Er beginnt mit einem Buchstaben,
danach folgen Buchstaben, Ziffern, `.`, `_` oder `-`, höchstens 32 Zeichen.
Ein neues Passwort braucht mindestens 12 Zeichen, einen Kleinbuchstaben,
einen Großbuchstaben, eine Ziffer und ein Sonderzeichen.

Die Box behält jedes Passwort nur als Hash. Einen Link zum Zurücksetzen gibt
es nicht, weil die Box keine Mails verschickt. Verlierst du deins, sieh
unter [Passwort vergessen](../troubleshooting/forgot-password) nach.

## LosOS Login \{#losos-login}

LosOS Login ist die Anmeldeseite der Box unter `https://<box>/auth/`, in den
Farben von LosOS. Öffnest du die Admin-Seiten abgemeldet, hat ein Dialog mit
dem Titel **An dieser Box anmelden** eine Schaltfläche **Anmelden**. Sie
bringt dich zu LosOS Login und nach der Anmeldung zurück. Solange LosOS
Login noch startet, gleich nach einem Neustart, zeigen die Admin-Seiten
„LosOS Login startet“ mit einem Ladekreis und ein paar Fakten über LosOS und
gehen dann von selbst weiter.

![Der Dialog An dieser Box anmelden mit der Schaltfläche Anmelden und dem Link zum Ersatz-Admin-Schlüssel.](@site/docs/img/unlock-dialog-de.png)

LosOS Login funktioniert nur über HTTPS. Eine einfache
`http://`-Adresse dafür wird an `https://` weitergeleitet. Solange das
Zertifikat der Box nicht installiert ist, warnt der Browser zuerst; siehe
[Zertifikatswarnung](../troubleshooting/certificate-warning).

Hast du deinem Konto eine Authenticator-App oder einen Passkey hinzugefügt,
fragt LosOS Login nach dem Passwort danach. Siehe [Dein Konto](#your-account).

Eine Anmeldung gilt 12 Stunden und endet früher, wenn zwei Stunden lang
nichts passiert. Setzt du bei LosOS Login den Haken, damit es dich behält,
bleibst du an diesem Rechner einen Monat angemeldet. **Abmelden** in den
Admin-Seiten beendet sie sofort.

:::note[Falsche Versuche]
Nach drei falschen Passwörtern hintereinander weist LosOS Login diesen
Computer fünf Minuten lang ab. Warte und versuch es dann noch einmal. Falsche
Versuche anderer sperren dich nicht aus einem Browser aus, in dem du dich
schon einmal angemeldet hast.
:::

## LosOS Cloud und LosOS Repos \{#losos-cloud-and-losos-repos}

LosOS Cloud und LosOS Repos melden dich ebenfalls über LosOS Login an, im
eigenen Netz der Box und über das Internet gleichermaßen. Öffnest du eine der
beiden abgemeldet, öffnet sich LosOS Login; meldest du dich dort einmal an,
bist du in beiden Apps angemeldet, ohne zweites Passwort. Keine der beiden
Apps zeigt eine eigene Anmeldeseite.

Wer die Box eingerichtet hat, ist in beiden Apps mit dem Konto des Eigentümers
angemeldet, das die Dateien und Repositorys von vorher hält. Alle anderen
bekommen in jeder App beim ersten Öffnen ein eigenes Konto, benannt nach ihrem
Anmeldenamen. Beide Apps zeigen den vollständigen Namen aus LosOS Login und
zeigen den neuen, wenn du ihn unter [Dein Konto](#your-account) änderst.

Eine E-Mail-Adresse tippt niemand ein, auch nicht, wer die Box einrichtet.
Jede ist der Anmeldename in der [Mail-Domain](mail#your-address) der Box, zum
Beispiel `eva@mattbox.home.arpa`.

Über das Internet antwortet LosOS Login unter der öffentlichen Adresse der
Box: ihrem Namen am Edge oder einer eigenen Domain, sobald sie zur Box
führt. Gleich nach einem Neustart, solange LosOS Login noch startet, zeigen
die Apps eine Seite, die das sagt, und versuchen es alle paar Sekunden von
selbst erneut.

Desktop- und Handy-Apps und `git` nutzen weiter App-Passwörter und Tokens.
Der Netzwerkordner von LosOS Cloud nimmt im Netz der Box deinen Namen und
dein Passwort von LosOS Login, über das Internet ein App-Passwort; siehe
[Dateien auf deinem Computer](files-on-your-computer).

**Abmelden** in LosOS Cloud meldet dich auch bei LosOS Login ab. LosOS Repos
führt keine eigene Anmeldung: Es fragt auf jeder Seite LosOS Login, also
meldet dich das Abmelden bei LosOS Login (in den Admin-Seiten oder in LosOS
Cloud) auch dort ab. Ein schon offener Tab von LosOS Cloud bleibt angemeldet,
bis du dich auch in LosOS Cloud abmeldest.

## Wer was sieht \{#who-sees-what}

Die Admin-Seiten sind in Bereiche aufgeteilt: Speicher, Sicherung, Apps,
Markt (mit virtuellen Maschinen), Netzwerk (eigene Domains), Aussehen,
Diagramme und Zugriffstokens. Ein Administrator kann alle benutzen. Nur ein
Administrator kann Einstellungen anwenden, Mesh, Hardware, Sicherheit,
Benutzer, Erweitert, Historie, Über und Zurücksetzen öffnen, die Box löschen oder
wiederherstellen und den Wiederherstellungscode sehen. Moderatoren öffnen
außerdem Moderation. Wer kein
Administrator ist, bekommt die Bereiche, die ihm gegeben wurden, oder liest
alle Bereiche, ohne etwas ändern zu können. Die Übersicht sieht jeder, der
angemeldet ist. Die Admin-Seiten blenden die Bereiche aus, die eine Person
nicht benutzen kann.

Ein weiterer Teil, **Eigenes Konto**, öffnet den Bereich **Dein Konto**, in
dem eine Person ihren eigenen Namen, ihr Passwort und
ihre zweiten Faktoren pflegt. Neue Personen bekommen ihn von Anfang an.
Ohne ihn kann eine Person weder eine Authenticator-App noch einen Passkey
hinzufügen, und ein Administrator ändert ihr Passwort.

## Personen hinzufügen \{#adding-people}

Die erste Person auf einer Box ist immer Administrator. Alle weiteren fügt
ein Administrator unter **Einstellungen > Benutzer** hinzu. Den Bereich gibt
es, wenn die Box Personen selbst mit LosOS Login anmeldet. Eine Box, deren
Anmeldung woanders läuft, hat keinen Bereich Benutzer.

Um jemanden hinzuzufügen, füll **Person hinzufügen** aus: einen Anmeldenamen,
den vollständigen Namen, ein Passwort nach denselben Regeln wie deins und die
Rolle.

- **Mitglied**: sieht und ändert nur die eingeschalteten Teile, zum Beispiel
  Speicher und Sicherung. Mit **Sieht alle Teile** sieht es auch jeden
  Bereich.
- **Moderator**: ein Mitglied, das außerdem Meldungen bearbeitet und
  Mitglieder und Gäste stummschaltet oder sperrt.
- **Gast**: eigenes Konto, Mail und Profil, kein Teil der Box.
- **Administrator**: darf alles ändern, auch wer sich anmelden kann.

Eine eigene Rolle der Box aus **Eigene Rollen** steht in derselben Liste.
Was jede Rolle darf, zeigt die Tabelle unter
[Rollen und Moderation](moderation).

![Der Bereich Benutzer: alle mit ihrer Rolle und die Tabelle, was jede Rolle darf.](@site/docs/img/settings-users-de.png)

Bei einer neuen Person ist **Eigenes Konto** eingeschaltet. Gib Namen und Passwort selbst weiter. Die Anmeldung läuft über LosOS Login.
LosOS Cloud und LosOS Repos legen beim ersten Öffnen jeweils ein eigenes Konto
an.

Jede Person trägt ein Abzeichen mit ihrer Rolle. Wer eine Authenticator-App
oder einen Passkey hat, trägt das Abzeichen **Zwei-Faktor**. Wen eine
Anmelderegel anhält, trägt das Abzeichen **Angehalten**, mit dem Grund unter
dem Namen. Wer stummgeschaltet oder gesperrt ist, trägt **Stumm** oder
**Gesperrt**.

Jede Person in der Liste hat diese Knöpfe:

- **Zugriff** ändert ihre Rolle und ihre Teile. Das gilt ab dem nächsten
  Klick, ohne neue Anmeldung.
- **Neues Passwort** ist für jemanden, der seins verloren hat. Das alte gilt
  sofort nicht mehr.
- **Zwei-Faktor zurücksetzen** entfernt Authenticator-App und Passkeys,
  für jemanden, der Handy oder Schlüssel verloren hat. Die Person meldet
  sich dann nur mit dem Passwort an, bis sie neue hinzufügt. Den Knopf gibt
  es nur bei jemandem, der welche hat.
- **Bild entfernen** und **Banner entfernen** entfernen ein Bild, das andere
  nicht sehen sollen. Die Knöpfe gibt es nur bei jemandem, der eins hat.
- **Entfernen** beendet sofort die Anmeldung an den Admin-Seiten und an
  beiden Apps und löscht das Profil. Konten und Dateien in LosOS Cloud und
  LosOS Repos bleiben auf der Box.

Deine eigene Zeile hat keine Knöpfe. Die Zeile des Besitzers hat nur
**Zwei-Faktor zurücksetzen**, für einen anderen Administrator. Den Besitzer
kann hier niemand entfernen, seinen Zugriff ändern oder sein Passwort
setzen; bei einem verlorenen Besitzer-Passwort siehe
[Passwort vergessen](../troubleshooting/forgot-password). Die Box behält
immer mindestens einen Administrator.

## Dein Konto \{#your-account}

**Einstellungen > Dein Konto** ist die eigene Seite jeder Person. Es gibt
sie für alle mit dem Teil Eigenes Konto, auch für Administratoren, und nie
für den Ersatzschlüssel, der kein Konto hat.

![Dein Konto: oben das Profil; Passwort und Zwei-Faktor-Anmeldung stehen weiter unten.](@site/docs/img/settings-account-de.png)

- **Profil**: ein Bild, ein Banner, eine Farbe, deine Pronomen und eine
  Zeile über dich. Alle, die an der Box angemeldet sind, sehen sie neben
  deinem Namen: in der oberen Leiste, im Bereich Benutzer und in den Apps
  der Box. Wähl ein Bild oder Banner, zieh und zoome auf den Teil, den du
  willst, und wähl **Übernehmen**. Die Box schneidet das Bild erneut zu und
  speichert es als neue Datei, sodass Ort und Kamera eines Fotos auf deinem
  Gerät bleiben. Neben dem Profil steht immer dein Anmeldename, damit sich
  niemand mit einem Bild als du ausgeben kann. Die Farbe, die du wählst, ist
  auch die Akzentfarbe deiner eigenen Seiten. Sie färbt Knöpfe, Links und
  den gewählten Platz in der Seitenleiste, in den Verwaltungsseiten, in
  LosOS Cloud und in LosOS Repos, mit oder ohne JavaScript. Solange du keine
  wählst, bleiben deine Seiten petrolfarben.
- **Deine Angaben**: dein vollständiger Name. LosOS Cloud und
  LosOS Repos zeigen denselben. Nur ein Administrator kann deinen
  Anmeldenamen ändern.
- **Passwort**: wann du es zuletzt geändert hast und wann es abläuft, wenn die
  Box diese Regel hat. Die Liste unter dem neuen Passwort hakt beim Tippen
  jede Regel ab. Das neue Passwort gilt auch für LosOS Cloud und LosOS Repos.
- **Zwei-Faktor-Anmeldung**: deine Authenticator-App und deine Passkeys.
  Du fügst sie direkt hier hinzu oder entfernst sie. Vor einer Änderung
  fragt die Box nach deinem Passwort, außer du hast es in den letzten fünf
  Minuten eingegeben. Mit einem davon fragt LosOS Login bei jeder Anmeldung
  nach dem Passwort danach.

## Anmelderegeln \{#sign-in-rules}

Ein Administrator setzt zwei Regeln für alle unter **Einstellungen >
Benutzer > Anmelderegeln**:

- **Zwei-Faktor-Anmeldung verlangen**: Alle fügen eine Authenticator-App
  oder einen Passkey hinzu.
- **Passwörter laufen ab**: Ein Passwort gilt die eingestellte Zahl von
  Tagen, von 1 bis 1200, gezählt ab dem Zeitpunkt, an dem die Person es
  zuletzt gesetzt hat.

Wer eine Regel nicht erfüllt, ist angehalten. Die Person meldet sich weiter
an, aber die Admin-Seiten zeigen ihr nur **Dein Konto**, mit einem Hinweis,
was zu tun ist, und LosOS Login hält sie aus LosOS Cloud und LosOS Repos
heraus. Sobald sie ein neues Passwort wählt oder einen zweiten Faktor
hinzufügt, öffnet sich der Rest wieder. Nach einem neuen zweiten Faktor fragt
LosOS Login einmal danach, bevor die nächste Seite kommt. Wer angehalten ist
und LosOS Cloud oder LosOS Repos öffnet, sieht eine Seite, die zum eigenen
Konto schickt; das öffnet sich im eigenen Netz der Box.

Bevor du die Zwei-Faktor-Anmeldung verlangst, füge deinem eigenen Konto eine
Authenticator-App oder einen Passkey hinzu. Die Box lehnt die Regel ab,
solange du keinen hast, damit sie nicht auch dich anhält. Der
Ersatz-Admin-Schlüssel wird nie angehalten.

## Passwortregeln \{#password-rules}

Jedes Passwort auf der Box hat mindestens 12 Zeichen, einen Groß- und einen
Kleinbuchstaben, eine Ziffer und ein Sonderzeichen. Ein Administrator kann
unter **Einstellungen > Benutzer > Passwortregeln** eigene Regeln hinzufügen:

- **Fertige Regeln wählen** hat für jede einen Schalter. Drei machen ein
  Passwort schwerer zu erraten: 16 Zeichen, kein Anmeldename, keine häufigen
  Wörter. Die übrigen stammen aus
  [The Password Game](https://neal.fun/password-game/) von Neal Agarwal.
- **Regel schreiben** macht eine aus einer Länge, einer Art von Zeichen,
  Wörtern, die vorkommen oder fehlen sollen, einer Summe oder einem regulären
  Ausdruck. Du kannst sie in eigenen Worten formulieren.

![Der Abschnitt Passwortregeln: einige Regeln aus dem Spiel und ein Beispielpasswort, das alle erfüllt.](@site/docs/img/password-rules-de.png)

Zum Speichern gibst du ein Beispielpasswort ein, das jede Regel erfüllt. Es
beweist, dass sich noch eines wählen lässt. Die Box prüft das Beispiel und
speichert es nicht, also denk dir eines aus, statt dein eigenes einzugeben.

Die Regeln gelten für jedes Passwort, das von da an gesetzt wird, auch für das
des Eigentümers, und jedes Formular für ein neues Passwort zeigt sie. Bereits
gesetzte Passwörter funktionieren weiter. Sollen alle ein neues wählen,
schalte **Passwörter laufen ab** ein.

Die Regeln des Spiels und wie die Box sie liest:

| Regel | Was zählt |
| --- | --- |
| Die Ziffern ergeben 25 | Jede Ziffer von 0 bis 9, einzeln |
| Ein Monatsname | Auf Englisch, Slowakisch oder Deutsch |
| Eine römische Zahl | Die Großbuchstaben I, V, X, L, C, D und M |
| Römische Zahlen ergeben multipliziert 35 | Jede ununterbrochene Folge dieser Buchstaben ist eine Zahl, `V-VII` ist also 35 |
| Ein Sponsor | Pepsi, Starbucks oder Shell |
| Ein Element mit zwei Buchstaben | Geschrieben wie im Periodensystem, etwa `He` |
| Ordnungszahlen ergeben 200 | Jedes Element von links nach rechts; zwei Buchstaben gehen vor einem, `Co` ist also Cobalt |
| Der heutige Mond | Das Emoji der heutigen Mondphase, einen Tag hin oder her |
| Ein Schaltjahr | Vier Ziffern hintereinander, ab 1000 |
| 🥚, 🏋️ und drei 🐛 | Das Emoji selbst |
| Eine Affirmation | I am loved, I am worthy oder I am enough |
| Die eigene Länge | Die Zahl der Zeichen, in Ziffern |
| Eine Primzahl als Länge | Die Zahl der Zeichen ist eine Primzahl |

:::warning[Schwerer ist nicht immer sicherer]
Ein Passwort, das sich niemand merkt, wird auf einen Zettel neben dem
Bildschirm geschrieben, und ein Emoji ist auf manchen Geräten schwer zu
tippen. Eine hohe Mindestlänge bringt mehr Sicherheit als die Regeln des
Spiels.
:::

## Der Ersatz-Admin-Schlüssel \{#the-spare-admin-key}

Die Box hat bei ihrem ersten Start einen Schlüssel mit 64 Zeichen erzeugt.
Der Assistent hat ihn dir einmal gezeigt, nachdem du das Passwort gesetzt
hattest, mit den Schaltflächen **Schlüssel kopieren** und **Drucken**. Der
Schlüssel öffnet jeden Bereich als Administrator, ohne LosOS Login. Er
funktioniert also auch an einem Tag, an dem LosOS Login nicht funktioniert.

Wähle im Dialog **An dieser Box anmelden** die Option **Stattdessen den
Ersatz-Admin-Schlüssel verwenden** und füge den Schlüssel ein. Der Tab
bleibt entsperrt, bis du ihn schließt.

![Der Dialog fragt nach dem Ersatz-Admin-Schlüssel mit 64 Zeichen.](@site/docs/img/unlock-spare-key-de.png)

![Ein falscher Ersatzschlüssel: Der Dialog sagt, dass der Schlüssel nicht akzeptiert wurde, und bleibt offen.](@site/docs/img/unlock-refused-de.png)

Nach zehn falschen Schlüsseln von einem Rechner sperrt die Box diesen
Rechner aus. Die Sperre beginnt bei einer Sekunde und verdoppelt sich bis zu
fünf Minuten.

:::warning[Ersatzschlüssel nicht bei der Box aufbewahren]
Bewahre das gedruckte Blatt nicht bei der Box auf. Wer den Schlüssel hat,
kann jede Einstellung ändern, und das kommt root gleich. Die Box kann den
Schlüssel weder noch einmal anzeigen noch austauschen, weil sie keine Shell
hat. Verlierst du das Passwort *und* den Ersatzschlüssel, musst du vom Stick
neu installieren, und das löscht die Festplatte.
:::

## Eine früher eingerichtete Box \{#a-box-set-up-earlier}

Eine Box, die eingerichtet wurde, bevor Personen eigene Anmeldenamen hatten,
hat niemanden, als den man sich anmelden könnte. Ihr Dialog sagt **Lege
deine Anmeldung an** und fragt nach einem Anmeldenamen, einem Passwort und
dem Ersatz-Admin-Schlüssel. Der Schlüssel beweist, dass die Box dir gehört,
und du wirst ihr erster Administrator. Ab dann meldest du dich mit diesem
Namen und Passwort an.

## Passkeys \{#passkeys}

LosOS Login nimmt Passkeys an. Du fügst einen auf der Seite von LosOS Login
hinzu, die du aus [Dein Konto](#your-account) öffnest, über HTTPS, sobald
das Zertifikat der Box installiert ist. Auf der Anmeldeseite meldet dich ein
Handy oder Laptop dann mit seiner eigenen Entsperrung an statt mit Name und
Passwort, für die Admin-Seiten, LosOS Cloud und LosOS Repos gleichermaßen. Ein
Passkey ist kein zweiter Ersatzschlüssel: Er öffnet nur dein eigenes Konto.

## Das Zeitfenster zum Beanspruchen \{#the-claim-window}

Eine neue Box hat keinen Besitzer. Der erste Browser im LAN, der den
Assistenten abschließt, wird der Besitzer und ihr erster Administrator, und
danach kann niemand anderes die Box beanspruchen. Führe den Assistenten also
bald nach der Installation aus, in einem Netz, dem du vertraust. Nichts
außerhalb des LAN kann eine Box beanspruchen, und erst eine Neuinstallation
erlaubt es wieder.
