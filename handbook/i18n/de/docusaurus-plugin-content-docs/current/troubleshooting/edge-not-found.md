---
title: Keine Edge gefunden
sidebar_position: 11
slug: /troubleshooting/edge-not-found
---

# Keine Edge gefunden

<div className="losos-symptom">

**Was du siehst:** Der Bereich Mesh sagt **Kein Edge-Gateway gefunden** und
**Teilen ist aus**; die Schalter für das Mesh und das Teilen der Festplatte
sind ausgegraut mit „Braucht ein erreichbares Edge-Gateway.“; ein Anwenden
wurde mit „no edge gateway is reachable from this box“ abgelehnt; der
öffentliche Name der Box antwortet nicht mehr.

</div>

## Wonach die Box sucht \{#what-the-box-looks-for}

![Was die Box alle 20 Sekunden versucht: das LAN per DNS-SD und die konfigurierte Adresse; keine Antwort von beiden bedeutet Kein Edge-Gateway gefunden.](@site/docs/img/edge-discovery-de.svg)

Alle 20 Sekunden sucht die Box selbst nach einem Edge-Gateway. Standardmäßig
horcht sie im lokalen Netzwerk auf eine Ankündigung (`_losos-edge._tcp`), so
findet sie eine [Firmen-Edge](../types/company-edge) im selben LAN, ohne
eine Adresse einzutippen. Wenn du `losos.edgeGateway.registrarUrl` setzt,
fragt sie auch diese Adresse, so erreicht sie die
[LosOS-Edge](../types/official-edge) oder eine Firmen-Edge woanders. Es gibt
keinen Standard-Host. Ein Edge-Gateway zählt, sobald sein `/health`
antwortet. Der Bereich Mesh listet jedes Edge-Gateway, das die Box gefunden
hat, jedes mit einem Zeichen, ob es sich als offiziell ausgewiesen hat. Hat
sie keines gefunden, sagt der Satz unter **Kein Edge-Gateway gefunden**, was
die Box versucht hat:

| Der Bereich sagt                                                           | Bedeutung                                                                     |
| -------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| „Diese Box hat ihr Netzwerk durchsucht und `<address>` gefragt; nichts hat geantwortet.“ | Die Box hat beides versucht. Die Adresse ist die konfigurierte.               |
| „Diese Box hat ihr Netzwerk durchsucht, und nichts hat geantwortet.“       | Es ist keine Adresse konfiguriert, also hat die Box nur das lokale Netzwerk durchsucht. |
| „Diese Box konnte ihr Netzwerk nicht durchsuchen, und anderswo hat nichts geantwortet.“ | Der mDNS-Dienst der Box lief nicht, also konnte sie keine Edge im LAN finden, selbst wenn eine da war. Ein Neustart bringt den Dienst zurück. |

## Aus dem LAN \{#from-the-lan}

![Der Bereich Mesh mit Kein Edge-Gateway gefunden, dazu was die Box durchsucht und gefragt hat.](@site/docs/img/mesh-none-de.png)

1. **Hat die Box Internet?** Eine Edge im Internet braucht es, eine
   Firmen-Edge im LAN nicht. Die Übersicht sagt, ob die Box antwortet, aber
   eine Anzeige für „Internet“ hat die Box nicht. Probier die Adresse der
   Edge in deinem eigenen Browser aus demselben Netzwerk. Wenn nur das
   lokale Netzwerk funktioniert, siehe
   [Nur das lokale Netzwerk funktioniert](only-the-lan-works).
2. **Ist eine Adresse gesetzt, wenn sie nötig ist?** Öffne Einstellungen →
   Erweitert und such `losos.edgeGateway.registrarUrl`. Ungesetzt sucht die
   Box nur im lokalen Netz. Setze sie nur für ein Edge-Gateway, das nicht in
   diesem Netz ist. Ein Firmen-Edge-Gateway im LAN kündigt sein eigenes an,
   meist `http://<edge>.local:8443`.
3. **Firmen-Edge-Gateway im LAN: dasselbe Netzwerksegment?** mDNS-Ankündigungen
   gehen nicht über Router oder VLANs hinweg. Trag die Adresse des
   Edge-Gateways als Überschreibung ein, statt dich auf die Suche zu
   verlassen.
4. **Kündigt sich die Edge an?** Boxen finden eine Firmen-Edge im LAN nur,
   wenn `losos.edgeGateway.lan.advertise` an ist. Ohne diese Option brauchen Boxen
   die Adresse der Edge. Wer die Edge betreibt, setzt diese Option.
5. **Ist diese Box angemeldet?** Eine Edge nimmt nur Boxen auf ihrer
   Zulassungsliste an, jede mit einem Token. Die Suche braucht keine
   Anmeldung, der Tunnel schon. Eine neu installierte Box hat eine neue
   Identität, und wer die Edge betreibt, muss sie neu anmelden.
6. **Wurde die Edge neu installiert?** Die Box merkt sich den
   Tunnelschlüssel der Edge beim ersten Kontakt und lehnt eine neu
   aufgesetzte Edge mit neuem Schlüssel ab, und zwar absichtlich. Der
   Betreiber löscht entweder den gemerkten Schlüssel auf der Box oder
   meldet die Box neu an. Der gemerkte Schlüssel ist eine Datei unter den
   Geheimnissen der Box, und nur ein Rebuild kommt an sie heran.

## Die Box verbindet sich von selbst wieder \{#the-box-reconnects-on-its-own}

Sobald die Edge wieder antwortet, findet die nächste Suche sie innerhalb
von 20 Sekunden, und der Bereich Mesh zeigt sie ein paar Sekunden später.
Der Tunnel kommt ohne Neustart zurück. Solange die Box keine Edge findet,
lehnt sie das *Einschalten* ab, und darum geht es unter
[Teilen wird abgelehnt](sharing-refused).

Nach zehn Minuten ohne Edge schaltet eine Box, die ihren Speicher teilt,
das Teilen selbst aus, und der Bereich Mesh zeigt **Teilen pausiert**. Eine
Minute nachdem eine Edge wieder antwortet, schaltet die Box das Teilen
wieder ein, ohne dass du etwas tun musst.
