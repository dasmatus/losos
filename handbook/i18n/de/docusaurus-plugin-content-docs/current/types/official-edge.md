---
title: Eine Box mit dem LosOS-Edge-Gateway
sidebar_position: 2
---

# Eine Box mit dem LosOS-Edge-Gateway

Ein **Edge-Gateway** ist ein Server im Internet, zu dem eine Box einen
Tunnel offen hält. Über es bekommt die Box eine öffentliche Adresse, ohne zu
Hause einen Port zu öffnen, und tritt dem Mesh anderer Boxen bei. Die Box
kann auch auf dem Markt des Edge-Gateways handeln. Das Projekt betreibt das
**LosOS-Edge-Gateway**, und nur der Markt dieses Edge-Gateways zahlt aus.

## Was die Edge für eine Box tut \{#what-the-edge-does-for-a-box}

| Funktion               | Wie                                                                                                        |
| ---------------------- | ---------------------------------------------------------------------------------------------------------- |
| **Fernzugriff**        | `https://<your-name>.<edge domain>` erreicht LosOS Cloud und LosOS Repos über einen verschlüsselten Tunnel, den die Box nach außen öffnet. Die Admin-Seiten veröffentlicht die Box nie; sie bleiben nur im LAN erreichbar, auch über den Tunnel. |
| **Das Mesh**           | Die Box tritt einem Kubernetes-Cluster bei, den die Edge betreibt. Ihre freie Festplatte wird Teil eines gemeinsamen, replizierten Pools; ihre freie CPU führt innerhalb der Stunden, die du erlaubst, Arbeit anderer Leute aus, und nur, solange die Box untätig ist. |
| **Der Markt**          | Du wirst für die Festplatte und die CPU bezahlt, die du teilst, und du kannst welche von anderen kaufen. Käufer zahlen in USDC, Bitcoin oder Monero, oder per Karte über Stripe, wo die Edge Karten annimmt, und die Edge behält eine Gebühr von 4 %. Eine Edge kann auch nur Coins annehmen, ohne Kartenzahlungen; dann braucht es für den Betrieb des Markts kein Geschäftskonto bei einem Kartenzahlungsanbieter. Der Bereich Markt liegt in der Seitenleiste unter Mesh. |
| **Box finden**         | Die Edge stellt die Seite bereit, die eine Box in deinem LAN aus einem Browser heraus findet.              |

![Der Bereich Markt: was diese Box gekauft hat, Speicher und Rechenleistung zum Kauf von anderen Boxen und Auszahlungen über Stripe.](@site/docs/img/market-open-de.png)

## Wie eine Box ihre Edge findet \{#how-a-box-finds-its-edge}

Alle 20 Sekunden sucht die Box selbst nach einem Edge-Gateway. Standardmäßig
horcht sie im lokalen Netz; eine Adresse ist nur ein optionales Extra.

![Wie eine Box eine Edge findet: Sie sucht alle 20 Sekunden im LAN per mDNS, fordert jede antwortende Edge heraus, und vier Prüfungen entscheiden, ob die Edge offiziell ist; keine Antwort heißt, dass das Teilen verweigert bleibt.](@site/docs/img/edge-discovery-de.svg)

- **Im lokalen Netz**, per DNS-SD, ohne Adresse einzutippen. Eine Edge, die
  so eingerichtet ist, dass sie sich ankündigt, veröffentlicht
  `_losos-edge._tcp` per mDNS mit der Adresse ihrer API. Die Box findet sie
  auf dieselbe Weise, wie sie ihren eigenen `.local`-Namen findet. Das ist
  der Standard.
- **Unter einer Adresse, die du setzt**. `losos.edgeGateway.registrarUrl` ist leer,
  bis du sie unter Einstellungen → Erweitert setzt. Setze sie nur für eine
  Edge, die nicht im LAN ist. Die Box fragt dort nach, egal ob **Auch von
  außerhalb erreichbar** an ist oder nicht.

Eine Edge gilt als gefunden, sobald ihr `/health` antwortet. Es können
mehrere zugleich erreichbar sein, zum Beispiel die Edge einer Firma im LAN
und die LosOS-Edge über das Internet. Der Bereich Mesh zeigt sie wie eine
WLAN-Liste: das verbundene Edge-Gateway oben mit Häkchen, darunter
**Verfügbar in diesem Netzwerk**, markiert mit **In diesem Netzwerk** oder
**Über das Internet**, und mit einem Zeichen dafür, ob die Edge offiziell
ist. Der nächste Abschnitt erklärt dieses Zeichen. Antwortet nichts, zeigt
der Bereich **Suche nach Edge-Gateways…** und was die Box versucht hat:
„Diese Box hat ihr Netzwerk durchsucht und `<address>` gefragt; nichts hat
geantwortet.“

![Der Bereich Mesh mit der offiziellen LosOS-Edge, gefunden über das Internet, markiert mit einem Häkchen.](@site/docs/img/mesh-official-de.png)

Solange nichts antwortet, weigert sich die Box, Teilen einzuschalten, das vom
Netz abhängt. Das Umschalten des Speichers in den Mesh-Modus, **Dem Mesh
beitreten** und **Die Festplatte dieser Box mit dem Mesh teilen** sind
ausgegraut mit „Braucht ein erreichbares Edge-Gateway.“, und die Box lehnt
jedes Anwenden, das eines davon trotzdem einschaltet, mit derselben
Begründung ab. Eine Box, deren Edge verschwunden ist, kann alles andere
weiterhin ändern und das Teilen immer *ausschalten*. Nach zehn Minuten ohne
Edge pausiert sie das Teilen selbst und schaltet es eine Minute nachdem eine
Edge antwortet wieder ein. Deine
eigenen Dateien und Apps hängen nie von der Edge ab. Auch der Schalter für
den Tunnel ist nicht gesperrt. Der Tunnel verbindet sich wieder, sobald die
Edge wieder antwortet.

## Offiziell oder nicht \{#official-or-not}

Jede Edge, die antwortet, öffnet das Teilen. Nur eine Edge, die die
Edge-Gateway-Prüfung besteht, darf den Markt betreiben, also muss eine Box sie von
jeder anderen Edge unterscheiden. Eine Edge zu finden und ihr Geld
anzuvertrauen sind zwei verschiedene Fragen. Eine solche Edge darf jeder
betreiben. Sie weist sich bei jedem Suchlauf aus: Ein Pass, den ihr Betreiber
signiert hat, nennt sie, ihr TPM zeigt, dass ein veröffentlichtes
LosOS-Edge-Gateway-Image unverändert gestartet ist, und ihre Einstellungen zahlen
den Anteil von LosOS an die Adressen, die jede Box mitbringt. Die Box prüft
all das, und die Edge gilt nur dann als offiziell, wenn alles besteht.

Der Bereich Mesh zeigt das Ergebnis als Zeichen neben dem Namen jeder Edge.
Ein geprüftes Edge-Gateway bekommt ein Häkchen, mit Betreiber und Image im
Tooltip. Jede andere Edge bekommt eine Warnung, mit einem Tooltip, der
auflistet, was diese Edge für diese Box nicht tun kann: auf dem Markt kaufen
oder den freien Speicher und die freie Rechenleistung dieser Box verkaufen.
Eine Edge, die die Box bei einer Manipulation ertappt hat, bekommt ein
Stoppzeichen, und die Box nutzt sie für nichts mehr. Eine Edge ohne Pass
behandelt die Box als [Firmen-Edge](company-edge). Erkennung, Fernzugriff und
Teilen funktionieren, Handel nicht, und der Bereich Markt sagt: „Der
Edge-Gateway, den diese Box gefunden hat, hat die Edge-Gateway-Prüfung nicht
bestanden.“

![Das Warnzeichen neben einer Edge, die nicht offiziell ist, mit seinem Tooltip, der auflistet, was diese Edge für diese Box nicht tun kann.](@site/docs/img/mesh-warning-tooltip-de.png)

:::note[Bis Image und Adressen veröffentlicht sind]
Jede Box wird mit einer leeren Liste von Gateway-Images und einer leeren
Liste der Auszahlungsadressen von LosOS ausgeliefert, bis das Projekt sie
veröffentlicht. Bis dahin besteht keine Edge, jede Edge trägt das
Warnzeichen, und der Markt ist auf jeder Box aus. Das ist die sichere
Richtung, in die es scheitern kann.
:::

Kein LosOS-Schlüssel macht eine Edge offiziell. Die Box vertraut dem
Image, auf dem die Edge läuft und für das ihr TPM bürgt, und dem Pass, den
ihr Betreiber signiert hat.

Die Aufnahme bei der Edge, die entscheidet, welche Box durch sie tunneln
darf, ist eine eigene Sache. Die Edge führt eine Zulassungsliste von Boxen,
jede mit einem Token, und wer die Edge betreibt, trägt eine Box dort ein.

## Deine eigene Domain \{#your-own-domain}

Eine Box hinter der LosOS-Edge kann auch unter einer Domain antworten, die
ihr Besitzer schon hat, etwa `cloud.novak-family.eu`. Die Edge erledigt die
Arbeit, die das Internet braucht. Sie betreibt einen kleinen DNS-Server für
ihre eigene Zone, gibt der Box dort einen Namen, prüft die Einträge des
Besitzers und besorgt das Zertifikat.

Nur eine offizielle Edge vergibt Domains, und nur an eine Box, deren
Stripe-Konto Stripe vollständig geprüft hat. Das ist das Konto, an das der
Markt auszahlt. Es bindet die Box an eine Person, die Stripe verifiziert
hat, und ohne ein solches Konto kann sich kein Fremder die Zertifikate der
Edge ausleihen. Solange die Box kein solches Konto hat, sagt der Abschnitt
im Bereich Netzwerk, was fehlt, und bietet nichts zum Ausfüllen an.

![Der Abschnitt Eigene Domain im Bereich Netzwerk: der Name der Box auf der Edge, eine Domain aktiv, eine, die auf ihren CNAME wartet, mit den zwei zu veröffentlichenden Einträgen, und das Feld, um eine weitere hinzuzufügen.](@site/docs/img/custom-domain-de.png)

Sobald das Konto bereit ist, zeigt der Bereich Netzwerk **Name dieser Box
auf dem Edge**, etwa `3f9a1c0e7b2d4a55.boxes.losos.dasmat.us`. Der Name wird
aus der Identität der Box gebildet, verrät sie aber nicht. So fügst du eine
Domain hinzu:

1. Gib die Domain unter **Eine eigene Domain hinzufügen** ein und drück
   **Hinzufügen**.
2. Trag bei der Firma, bei der du die Domain gekauft hast, die beiden
   Einträge ein, die der Bereich darunter zeigt. Der eine ist ein **CNAME**
   von deiner Domain auf den Namen der Box auf der Edge. Der andere ist ein
   **TXT**-Eintrag unter `_losos-challenge.<your domain>` mit dem angezeigten
   Wert. Dieser Wert beweist, dass die Domain dir gehört. Er wird aus der
   Domain, der Identität der Box und ihrem Stripe-Konto gebildet und verrät
   nichts davon.
3. Warte. Die Edge schlägt die Einträge jede halbe Minute selbst nach und
   markiert jeden mit **✓ gefunden**, sobald sie ihn findet. Wenn beide
   stimmen, wird die Domain **Aktiv**, die Edge holt ein Zertifikat für sie,
   und LosOS Cloud antwortet unter `https://<your domain>/cloud/`.

:::note[Eine Domain, vor der nichts steht]
Eine Domain, vor der nichts steht, etwa `novak-family.eu` selbst, kann keinen
CNAME tragen. Verwende stattdessen die A- und AAAA-Adressen, die der Bereich
auflistet.
:::

Eine Box kann bis zu fünf Domains haben, und eine Domain gehört immer nur zu
einer Box. Entfernst du sie im Bereich, hört die Edge beim nächsten Durchlauf
auf, sie auszuliefern. Die Edge prüft eine aktive Domain jede Stunde erneut.
Verschwinden die Einträge, liefert sie die Domain nach drei fehlgeschlagenen
Prüfungen in Folge nicht mehr aus, damit ein einzelner DNS-Aussetzer keine
Website lahmlegt. Ist das Stripe-Konto nicht mehr bereit, hört sie sofort
auf. In beiden Fällen sagt der Bereich, warum.

Steht deine Box zu Hause hinter deiner eigenen Edge, funktionieren deine
Domains trotzdem, solange die Box dem Mesh beigetreten ist. Die LosOS-Edge
schickt den Verkehr an deine Edge, und deine Edge reicht ihn an die Box
weiter. Deine Box teilt der LosOS-Edge mit, hinter welcher Heim-Edge sie
steht, sodass keine fremde Edge deine Domain beanspruchen kann. Dafür musst
du nichts einrichten.

## Per Name bezahlt \{#paid-by-name}

Eine Box mit einem Namen auf der LosOS-Edge kann unter diesem Namen Zahlungen
annehmen. Wer MetaMask, Rainbow oder eine andere Wallet nutzt, die an
ENS-Namen sendet, tippt `mattbox.boxes.losos.dasmat.us` dort ein, wo eine
Adresse hingehört, und das Geld landet in der Wallet der Box. Der Name ergibt
eine Adresse, die Wallet der Box, und die ist auf Ethereum, Base, Arbitrum und
OP dieselbe.

Der Abschnitt **Bezahlt per Name** im Bereich Netzwerk listet die Namen der
Box auf der Edge. **Wallet verknüpfen** bittet die Wallet, eine kurze
Nachricht zu signieren: Die auf dieser Box angelegte Wallet fragt nach ihrem
Passwort, sonst meldet sich die Wallet-Erweiterung des Browsers. Die Edge
prüft die Signatur und veröffentlicht dann die Adresse der Wallet unter jedem
Namen. Sie veröffentlicht nur eine Adresse, deren Wallet für diese Box
signiert hat, und darum bitten kann nur die Box, für jemanden, der dort als
Administrator angemeldet ist. Die Zone liegt bei der Edge, also ist der Name
so vertrauenswürdig wie die Edge selbst. **Trennen** nimmt die Adresse wieder
weg.

Ist sie verknüpft, ist die Adresse öffentlich wie jede Adresse, die du
herausgibst. Die Zone der Edge ist mit DNSSEC signiert, und deshalb vertraut
ENS dem Eintrag.

Neben jedem Namen sagt der Bereich, ob Wallets ihn schon finden. Eine Wallet
fragt ENS, und ENS fragt das öffentliche DNS, das der Zone der Edge erst
vertraut, wenn die Domain darüber auf die Edge zeigt und für ihre Signaturen
bürgt. Bis dahin steht beim Namen **Wallets finden diesen Namen noch nicht**
oder **Wallets vertrauen diesem Namen noch nicht**. Das richtet der Betreiber
der Edge ein, die Box kann daran nichts ändern. Steht dort **Wallets finden
diesen Namen**, kommen Zahlungen an.

Die Wallet im Bereich Markt zahlt an Namen genauso: Tipp unter **USDC
senden** in das Feld **Adresse oder ENS-Name** den Namen einer Box oder jeden
Namen, den eine Wallet annehmen würde.

Auch eine eigene Domain kann denselben Eintrag tragen. Unter jeder Domain
zeigt der Bereich einen **TXT**-Eintrag, der mit `ENS1` beginnt; trag ihn
direkt bei der Domain ein. Zwei Bedingungen gelten. Dein DNS-Anbieter muss
die Domain mit DNSSEC signieren, und der Name darf kein CNAME sein, weil ein
CNAME keinen anderen Eintrag trägt. Eine Domain mit A- und AAAA-Einträgen,
etwa `novak-family.eu` selbst, funktioniert. Der Bereich zeigt, was davon die
Edge gefunden hat.

## Einstellungen, auf die es ankommt \{#settings-that-matter}

| Bereich   | Einstellung                            | Was sie bewirkt                                                         |
| --------- | -------------------------------------- | ----------------------------------------------------------------------- |
| Netzwerk  | Auch von außerhalb erreichbar          | öffnet den Tunnel zur Edge                                              |
| Netzwerk  | Eigene Domain                          | fügt eine Domain hinzu, die dir gehört; braucht eine offizielle Edge und ein Stripe-Konto, das Stripe geprüft hat |
| Erweitert | `losos.edgeGateway.registrarUrl`             | freiwillige Edge-Adresse neben mDNS im lokalen Netz; standardmäßig leer |
| Mesh      | Dem Mesh beitreten                     | nimmt diese Box in den Cluster der Edge auf; braucht eine erreichbare Edge, den Tunnel an und einen eigenen Namen |
| Mesh      | Diese Box verleihen, während ich schlafe | verleiht CPU innerhalb der Stunden darunter, bei Leerlauf; braucht den Beitritt zum Mesh |
| Mesh      | Stunden                                | das tägliche Zeitfenster, in der eigenen Zeitzone dieser Box            |
| Markt     | Die Festplatte dieser Box mit dem Mesh teilen | leiht dem Pool freien Platz; braucht eine erreichbare Edge       |

## Was die Edge sieht \{#what-the-edge-sees}

Die Edge sieht den Namen der Box, ihren Heartbeat, welche Funktionen sie
eingeschaltet hat, und den Verkehr, den sie durch den Tunnel leitet. Dieser
Verkehr ist durchgehend verschlüsselt, mit einem Schlüssel, den sich die Box
beim ersten Kontakt merkt. Die Edge sieht weder die Admin-Seiten noch das
Passwort des Besitzers noch den Festplattenschlüssel. Das
[Sicherheitsmodell](../reference/security-model) listet die
Vertrauensgrenzen auf.

:::note[Die Demo-Edge]
Für Präsentationen läuft die Control Plane der Edge auch auf Vercel unter
`losos-edge.dasmat.us`, mit ihrem Verzeichnis in einer kleinen Datenbank.
Dieser Host kann Boxen registrieren und auf einer Statusseite zeigen, aber
keinen Tunnel tragen, kein Mesh betreiben und keine Zahlungen annehmen;
dafür braucht es den echten Edge-Server.
:::
