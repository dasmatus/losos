---
title: Die Box erreichen
sidebar_position: 4
---

# Die Box erreichen

Alles auf einer LosOS-Box ist eine Webseite unter einer Adresse. Diese
Adresse lässt sich auf zwei Arten schreiben, und die beiden sind nicht gleich
zuverlässig.

## Über die IP-Adresse (funktioniert immer) \{#by-ip-address-always-works}

Das Banner auf dem Bildschirm der Box zeigt `http://192.168.x.y`, die
Adresse, die dein Router der Box gegeben hat. Jede Seite antwortet darunter:
die Admin-Seiten unter `/`, LosOS Cloud unter `/cloud/`, LosOS Repos unter
`/repos/`, dieses Handbuch unter `/handbook/`. Die Box zeichnet das Banner
neu, wenn sich die Adresse ändert.

![Das Banner unter dem Lachs auf dem Bildschirm der Box, mit der Adresse zum Eintippen in einen Browser und dem .local-Namen der Box.](@site/docs/img/tty1-banner.png)

Der eigene Browser eines Fernsehers öffnet unter derselben Adresse die
[TV-Ansicht](../manual/television): den ganzen Bildschirm, für eine
Fernbedienung. Das Banner auf der Box selbst ändert sich nicht.

:::tip[Eine Box ohne Bildschirm]
Wenn an der Box kein Bildschirm angeschlossen ist, zeigt die Geräteliste
deines Routers die Box unter dem Namen, den du ihr gegeben hast, oder vor der
Einrichtung als `losos`.
:::

## Über den Namen (funktioniert auf den meisten Rechnern) \{#by-name-works-on-most-computers}

Die Box kündigt `<name>.local` über mDNS an. Windows, macOS, iPhones,
Android-Handys und die meisten Linux-Desktops lösen den Namen auf, also
öffnet `http://<name>.local` dieselben Seiten. Zwei Arten von Rechnern tun
das nicht:

- Der Host einer virtuellen Maschine in einem NAT-Netzwerk, etwa bei libvirt
  oder VirtualBox. Der Host empfängt die Ankündigungen des Gasts nie.
- Ein Rechner in einem anderen Netzwerk oder hinter einem Router, der
  Multicast filtert.

Der Bereich **Über** der Admin-Seiten zeigt die Adresse, die dein Browser
gerade benutzt, und den `.local`-Namen in einer eigenen Zeile, sodass du
siehst, welche du hast. Links, die die Apps erstellen, etwa Freigabelinks und
Clone-URLs, verwenden den Namen. Der Name bleibt gleich, wenn der Router eine
neue Adresse vergibt.

![Der Bereich Über: die Adresse, die dieser Browser benutzt hat, der .local-Name, der Speichermodus, der Zustand des Mesh und der Link zu diesem Handbuch.](@site/docs/img/settings-about-de.png)

## Über HTTPS \{#over-https}

Die Box liefert `https://` auf Port 443 mit einem eigenen Zertifikat für
`<name>.local` aus, das zwei Jahre gültig ist. Nachdem du dieses Zertifikat
installiert hast, wie unter
[Erster Start, Schritt 1](first-run#step-1-trust-this-box) beschrieben,
zeigt `https://<name>.local` keine Warnung. Das Zertifikat enthält die
IP-Adresse nicht, also warnt `https://<address>` immer. Nimm stattdessen
einfaches `http://<address>` oder den Namen.

## In der LosOS-App \{#in-the-losos-app}

Die LosOS-App braucht das installierte Zertifikat nicht. Wenn du eine Box zum
ersten Mal öffnest, zeigt sie den Fingerabdruck des Zertifikats, damit du ihn
mit dem unter Zugriff in der Weboberfläche der Box vergleichst, und speichert
ihn dann. Danach geht jede Verbindung, die das Fenster der App zur Box
aufbaut, über einen kleinen Proxy in der App, der sie nur durchlässt, wenn die
Box genau dieses Zertifikat zeigt. Ein anderes Zertifikat wird abgelehnt, auch
eines, dem dein Rechner vertrauen würde, etwa das eines prüfenden
Firmen-Proxys. Unter macOS (ab Version 14) fragt die App einmal pro Box nach
deinem Passwort, damit der Schlüsselbund dem eigenen Zertifikat der App für
diese Box vertraut. Die Apps auf dem Telefon können ihr Fenster noch nicht
über so einen Proxy leiten, deshalb öffnen sie nur Boxen, deren Zertifikat
eine öffentliche Stelle signiert hat. Nimm sonst auf dem Telefon den Browser.

Die App läuft auch in Telegram, wo das Zertifikat installiert sein muss; siehe
[LosOS in Telegram](../manual/telegram).

## „Find my box“ \{#find-my-box}

Wenn du lieber keinen Bildschirm ablesen und keine Adresse tippen willst,
öffne [losos-edge.dasmat.us/find](https://losos-edge.dasmat.us/find) in Chrome
142 oder neuer und drück **Find my box**. Chrome fragt einmal, ob die Seite in
deinem lokalen Netzwerk nach Geräten suchen darf. Erlaube es, dann findet die
Seite die Box an ihrem Namen und verlinkt dich dorthin. Die Suche läuft in
deinem Browser, und nichts über dein Netzwerk verlässt deinen Rechner. Firefox
und Safari haben keine solche Berechtigung, dort zeigt die Seite stattdessen,
wie du die Adresse eintippst.

<img src={require("@site/docs/img/find-my-box.png").default} alt="Die Seite Find my box, nachdem Chrome im lokalen Netzwerk suchen durfte: die Box an ihrem Namen gefunden, mit einem Link zum Öffnen." width="440" />

## Von außerhalb deines Netzwerks \{#from-outside-your-network}

Standardmäßig gar nicht. Eine Box ist nur aus dem lokalen Netzwerk
erreichbar. Die Einrichtung mit [offizieller Edge](../types/official-edge)
gibt ihr über einen Tunnel eine öffentliche Adresse. Selbst dann bleiben die
Admin-Seiten nur im LAN erreichbar, und nur LosOS Cloud und LosOS Repos gehen
durch den Tunnel nach außen.

![Einstellungen, Netzwerk: der Name, Auch von außerhalb erreichbar, Unter Netzwerk auf Computern in der Nähe zeigen, sowie Tor und I2P.](@site/docs/img/settings-network-de.png)
