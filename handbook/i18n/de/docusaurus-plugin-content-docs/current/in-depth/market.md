---
title: Marktplatz
sidebar_position: 4
mdx:
  format: md
---

# Marktplatz

![Der Bereich Markt, wenn eine offizielle Edge erreichbar ist.](@site/docs/img/market-open-de.png)

Ein optionaler Marktplatz, auf dem eine Box freien Speicher oder Rechenleistung
verkauft und eine andere sie kauft. Käufer zahlen in USDC auf Solana, Base,
Arbitrum oder OP. Die Edge hält jede Zahlung zurück, bis der Zeitraum endet, für den der
Käufer bezahlt hat, erstattet dem Käufer, wenn die Box des Verkäufers nicht
mehr liefert, und behält 4 % ein, um ihre Betriebskosten zu decken. Eine Edge
lässt sich auch so einstellen, dass sie Bitcoin, Monero und Zcash annimmt;
diese erreichen den Verkäufer sofort und lassen sich deshalb nicht
erstatten.

Die Zeile **Markt** unter Mesh in der Seitenleiste öffnet den Bereich, unter
`/settings/market`. Eine Box zeigt den Marktplatz nur, wenn eine offizielle
LosOS-Edge erreichbar ist; sonst sagt der Bereich, dass der Markt auf dieser
Box nicht verfügbar ist. Der Schalter für die Festplattenfreigabe
(`losos.sharingMyStorage`) liegt in diesem Bereich und lässt sich in beiden
Fällen einschalten, sodass die Seite Maschinen funktioniert, sobald die
Freigabe an ist. Der Marktplatz ist standardmäßig aus, und zwar auf drei
Ebenen.

|                                  | Standard     | Schalter                                         |
| -------------------------------- | ------------ | ------------------------------------------------ |
| Die Edge bietet ihn an           | aus          | `losos.edgeGateway.market.enable`                       |
| Eine Box darf handeln            | aus          | `losos.edgeGateway.tenants.<id>.market`                 |
| Ein Verkäufer darf anbieten      | geschlossen  | der Verkäufer hat eine USDC-Auszahlungsadresse oder einen Coin-Schlüssel hinterlegt |

Eine Box, die nie handelt, ist nicht betroffen. Der Marktplatz ist eine
Funktion des `losos-registrar` der Edge.

**Der Marktplatz verkauft, was du bereits teilst, und sonst nichts.** Er
bezahlt eine Box für den Speicher und die Rechenleistung, die sie zum Mesh
beiträgt. Er ist kein eigenständiges Produkt. Eine Box kann Speicher nur
anbieten, solange ihr Node im Mesh eingetragen ist, und Rechenleistung nur,
solange sie zusätzlich Rechenleistung teilt (`losos.cluster.shareCompute`).
Hörst du auf zu teilen, bietet die Edge deine Angebote sofort nicht mehr an.
Sie bietet sie wieder an, wenn du wieder teilst, und bereits bezahlte
Bestellungen sind nicht betroffen.

## Wie gezahlt wird {#how-the-money-moves}

Zahlungen laufen nie über eine LosOS-Box. Käufer zahlen auf eine dieser Arten,
je nachdem, was die Edge erlaubt:

- **USDC auf Solana, Base, Arbitrum One oder OP Mainnet.** Die Zahlung geht
  in einen Escrow: das Programm `losos-escrow` auf Solana, den Vertrag
  `LososEscrow` auf den anderen. Die Edge prüft sie (die Adresse des Verkäufers, den
  Betrag, die Bestätigungen) und hält sie dort, bis der Zeitraum des Käufers
  endet. Dann gibt sie sie an den Verkäufer und an die Kasse der Plattform
  frei, die die Gebühr von 4 % erhält. Oder sie zahlt die ganze Zahlung an
  den Käufer zurück: wenn die Adresse des Verkäufers falsch oder ein Vertrag
  ist, wenn die Bestellung schon bezahlt war, wenn ihre Einheiten verfallen
  sind oder wenn sich das Gekaufte nicht rechtzeitig einrichten ließ. War die
  Box des Verkäufers zu lange offline, teilt sie die Zahlung auf: Der Käufer
  bekommt den Anteil zurück, der nicht geliefert wurde, und der Verkäufer
  behält den Rest. Handelt die Edge nicht, kann der Käufer die Einzahlung 33
  Tage nach der Bestellung selbst aus dem Escrow zurückholen. Siehe
  [Mit USDC zahlen](#paying-with-usdc).
Das ist der einzige Zahlungsweg auf einer Edge, die nicht zusätzlich auf
direkte Zahlungen eingestellt ist. Mit direkten Zahlungen sehen Käufer
außerdem:

- **USDC auf Solana, auf einer Edge ohne das Escrow-Programm.** Eine direkte
  Überweisung, in der eigenen Transaktion des Käufers zwischen Verkäufer und
  Kasse aufgeteilt.
- **Bitcoin, Monero und Zcash.** Direkt in die eigene Wallet des Verkäufers,
  an eine neue Adresse für jede Bestellung, abgeleitet aus dem öffentlichen
  Schlüssel des Verkäufers: einem erweiterten öffentlichen Schlüssel oder
  Deskriptor für Bitcoin, der Hauptadresse und dem privaten View-Key für
  Monero, dem Unified Viewing Key für Zcash. Die Edge schaut nur zu und hält
  nie Coins. Die Gebühr von 4 % auf diese Verkäufe ist eine Schuld, die der
  Verkäufer in USDC begleicht, siehe
  [Plattformgebühren aus Coin-Verkäufen](#platform-fees-on-coin-sales).

Was direkt gezahlt wird, lässt sich nicht zurückhalten. Ein Käufer, der so
zahlt, kann daher kein Geld zurückbekommen, wenn die Box des Verkäufers
offline geht.

Die Gebühr beträgt `feeBps` Basispunkte des Bruttobetrags, kaufmännisch
gerundet. Beim Standardwert 400 bringt ein Verkauf über 20.00 USD der
Plattform 0.80 und dem Verkäufer 19.20. Der konfigurierte Wert ist auf 2000
(20 %) begrenzt.

## Bezahlte Zeiträume und Erstattungen {#paid-periods-and-refunds}

Eine bezahlte Bestellung kauft einen Zeitraum: einen Monat Speicher,
Rechenleistung oder eine Maschine. Die Edge hält das Geld des Käufers für
diesen Zeitraum zurück und beobachtet die Box des Verkäufers, solange er
läuft, sodass keine Seite den Anteil der anderen behalten kann.

- **Der Verkäufer kann das Angebot nicht zurückziehen.** Solange auf einem
  Angebot der Zeitraum eines Käufers läuft, ist Nicht mehr verkaufen
  ausgegraut und sagt, bis wann. Die Edge lehnt es ab, das Angebot vorher zu
  schließen.
- **Die Edge prüft, ob die Box da ist.** Sie fragt das Mesh bei jedem
  Reconcile-Durchlauf, ob der Node des Verkäufers `Ready` ist, und nimmt den
  Heartbeat der Box, wo sie kein Mesh fragen kann. Zeit, in der die Edge
  selbst ausgefallen oder zu beschäftigt zum Prüfen war, zählt nie gegen
  den Verkäufer.
- **Ist die Box offline, bekommt der Käufer Geld zurück.** Ist die Box des
  Verkäufers während des Zeitraums 24 Stunden am Stück oder insgesamt 48
  Stunden offline, endet der Zeitraum dort. Der Käufer bekommt den Anteil des
  Zeitraums zurück, der nicht geliefert wurde, auf den Cent aufgerundet, und
  der Verkäufer wird für den Rest bezahlt, abzüglich der Gebühr auf diesen
  Teil. Ist die Box von Anfang an offline, wird die ganze Zahlung erstattet.
- **Ein Volume, das nicht antwortet, erstattet dem Käufer ebenfalls.** Eine
  Box kann im Mesh sein und trotzdem nicht liefern, was sie verkauft hat.
  Deshalb fragt die Edge den Server vor dem Volume bei jedem
  Reconcile-Durchlauf, mit einer signierten Anfrage durch den Tunnel der Box,
  und zwar ab dem ersten Mal, dass dieser Server geantwortet hat. Antwortet er
  24 Stunden am Stück oder insgesamt 48 Stunden nicht, endet der Zeitraum dort,
  und der Käufer bekommt den nicht gelieferten Anteil zurück, genau wie bei
  einer Box, die offline ist. Zeit, in der die Edge nicht prüfen konnte,
  weil sie oder ihr eigener Tunnel ausgefallen war, zählt gegen niemanden.
- **Nichts eingerichtet, nichts bezahlt.** Ist das Gekaufte nicht innerhalb
  von 23 Stunden nach der Zahlung eingerichtet, bekommt der Käufer alles
  zurück.
- **Der Verkäufer wird bezahlt, wenn der Zeitraum endet.** Die Gruppe
  Einnahmen im Markt-Bereich zeigt, was gehalten wird, was bereit ist und was
  gerade gesendet wird. Auszahlen schickt sofort, was bereit ist, und ist
  ausgegraut, bis ein Zeitraum endet. Die Edge zahlt auch von selbst aus, einen
  Tag nach dem Ende jedes Zeitraums, und immer früh genug, dass ein USDC-Käufer
  keine Einzahlung für einen gelieferten Zeitraum zurückholen kann.
- **Der Käufer kann einen Zeitraum, der geliefert wird, nicht kündigen** und
  keine Erstattung anstoßen. Das tun nur die Prüfungen der Edge.

## Was verkauft wird {#what-is-for-sale}

| Art       | Einheit      | Bedeutung                                              |
| --------- | ------------ | ------------------------------------------------------ |
| `storage` | GiB-Monat    | Ein Volume auf der Box des Verkäufers, für Backups     |
| `compute` | vCPU-Stunde  | Scheduling auf dem Node des Verkäufers, in seinem Fenster |
| `vm`      | Replikat-Monat | Ein Replikat einer virtuellen Maschine auf der Box des Verkäufers, 50/50 geteilt |

Maschinen haben eine eigene Seite, [Virtuelle Maschinen](/in-depth/virtual-machines.md),
und einen eigenen Bereich in der Admin-Oberfläche.

Preise sind in der kleinsten Einheit (Cent) einer Währung pro Edge angegeben
(`losos.edgeGateway.market.currency`, `usd`). Eine einzelne Bestellung muss
insgesamt mindestens 50 kleinste Einheiten betragen.

## Erfüllung {#fulfilment}

Eine bezahlte Bestellung ist ein **Anspruch für 30 Tage** (`expires_at`).
Recheneinheiten gehen nach Ablauf an das Angebot zurück. Speichereinheiten
kehren erst zurück, wenn der Betreiber der Edge den Dienst der Bestellung
entfernt hat, denn das Volume belegt nach Monatsende weiterhin Platz auf der
Platte des Verkäufers.

- **Speicher.** Die Edge legt pro Bestellung einen Docker-Swarm-Dienst an
  (`rest-ord-...`), der nur auf der Box des Verkäufers laufen darf: restics
  eigenen `rest-server` auf einem neuen Volume (`ord-...`) des [Treibers
  `losos`](/in-depth/docker-volumes.md), so groß wie gekauft, in einer Kopie.
  Das läuft nach jedem Reconcile-Durchlauf und direkt nachdem die Zahlung
  bestätigt ist. Eine Box hält bis zu 16 Speicherbestellungen gleichzeitig,
  jede mit höchstens 4096 GiB. Eine abgelaufene Bestellung zählt mit, bis der
  Betreiber ihren Dienst entfernt. Die Edge verkauft Speicher nur auf einer
  Box, deren Besitzer Speicher teilt.

  Der Dienst läuft als Benutzer `nobody`, mit einem nur lesbaren System und
  ohne besondere Rechte. Sein Image gehört zu LosOS, es wird also nichts
  heruntergeladen. Die Edge erreicht ihn durch den Tunnel des Verkäufers, und
  die Box öffnet dafür keinen Port. Das einzige Konto, das der Dienst annimmt,
  ist das der Edge, mit einem Passwort nur für diese Bestellung, das als
  Swarm-Secret übergeben wird. Andere Boxen im Netz des Verkäufers öffnen ihn
  also nicht.

  Swarm nimmt auch einen Dienst an, der nie starten kann. Deshalb gilt die
  Bestellung erst als erfüllt, wenn der Server der Edge durch den Tunnel
  geantwortet hat. Die Kontoansicht meldet das als bereites Volume, und
  `volume_ok` sagt, ob er auf die letzte Prüfung geantwortet hat. Die Edge
  notiert den Platz der Bestellung, bevor sie etwas von Swarm anfordert, und
  findet ihn wieder, wenn sie mittendrin angehalten wurde. Einen Server, der
  bis zur Rückzahlung an den Käufer nicht geantwortet hat, entfernt sie, und
  der Platz des Verkäufers ist wieder frei.
- **Backups auf gekauftem Speicher.** Die Box des Käufers kann ihre Backups
  auf einer Speicherbestellung ablegen (Einstellungen, Backup). Sie
  verschlüsselt mit restic bei sich und sendet Anfragen an
  `/market/storage/<order>/` auf der Edge über restics REST-Protokoll. Die Edge
  öffnet diesen Pfad nur für einen Schlüssel, den sie als SHA-256-Hash
  speichert. Die Box des Käufers setzt ihn mit `POST /market/storage-door` und
  leitet ihn aus ihrem Wiederherstellungscode und der Bestell-ID ab. Eine neue
  Box mit demselben Wiederherstellungscode erreicht also dasselbe Volume, und
  die Edge und die Box des Verkäufers bekommen nur restics Chiffretext.
- **Rechenleistung.** Ein Guthaben in vCPU-Stunden, aufgeführt unter
  `entitlements`. Ein bezahlter [Job](../manual/jobs)
  (`POST /market/compute/rent` mit `paid`) nimmt vor dem Start seinen
  ungünstigsten Fall, vCPUs mal Zeitgrenze, aufgerundet auf ganze Stunden, von
  einer laufenden Bestellung und gibt am Ende zurück, was er nicht genutzt
  hat. Er läuft nur auf der Box dieses Verkäufers, als einmaliger Dienst des
  Docker Swarm, solange ihr Rechenfenster offen ist. Ein unbezahlter Job läuft
  nur auf der eigenen Box des Aufrufers, und nur, solange diese Rechenleistung
  teilt.

:::note[Grenzen von gekauftem Speicher]
Grenzen, die du kennen solltest:

- Es gibt eine Kopie, auf der Box des Verkäufers. Geht deren Platte kaputt,
  sind die Backups darauf verloren, und der Käufer bekommt den Anteil des
  Monats zurück, der nicht geliefert wurde.
- Der einzige Weg zum Volume ist der Backup-Pfad oben. Nichts anderes hängt
  es ein.
- Wenn ein Monat endet, wird der Server gestoppt, sein Passwort gelöscht, und
  die Edge lehnt Anfragen an den Backup-Pfad ab. Das Volume bleibt auf der
  Platte des Verkäufers, denn es enthält die Daten des Käufers, und seine GiB
  bleiben verkauft, sodass derselbe Platz nie zweimal verkauft wird. Der
  Betreiber der Edge beendet das, indem er auf der Edge als root
  `DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker service rm rest-ord-...`
  ausführt. Der nächste Reconcile-Durchlauf gibt die Einheiten
  dann wieder in den Verkauf. Das Volume selbst liegt auf der Box des
  Verkäufers, und kein Befehl auf der Edge löscht es: Es belegt dort weiter
  Platz.
:::

## Admin-UI {#admin-ui}

Die Zeile **Markt** liegt unter Mesh in der Seitenleiste, und
`/settings/market` öffnet sie. Der Bereich beginnt mit dem Schalter für die
Festplattenfreigabe. Er wurde aus dem Bereich Speicher hierher verschoben, weil
das Verleihen von Festplattenplatz an andere Boxen und die Bezahlung dafür eine
einzige Entscheidung sind. Darunter folgt, was der Besitzer gekauft hat, mit
Ablauf und Volume, und die Angebote zum Einkaufen. Für den Verkauf gibt es die
Einrichtung der Auszahlungen (eine USDC-Adresse und ein Bitcoin-, Monero- oder
Zcash-Schlüssel), die offenen Plattformgebühren aus Coin-Verkäufen, ein
Angebotsformular und die eigenen Angebote und Verkäufe des Besitzers. Der
Schalter wird angezeigt, ob die Edge dieser Box den Marktplatz anbietet oder
nicht, denn er ist eine Einstellung der Box, nicht der Edge.

- Das Angebotsformular bietet nur an, was bereits geteilt wird: Speicher,
  sobald die Box dem Mesh beigetreten ist, Rechenleistung, sobald sie
  zusätzlich Rechenleistung teilt. Alles andere ist ausgegraut, mit Angabe
  des Grundes. Die Edge setzt dieselbe Regel durch, der Bereich erklärt sie
  nur.
- Ein Angebot, für das jemand bezahlt hat, zeigt „bezahlt bis“ mit dem
  Datum, und seine Schaltfläche Nicht mehr verkaufen bleibt bis dahin
  ausgegraut. Jede Bestellung zeigt den Stand ihrer Zahlung: gehalten, wird an
  den Verkäufer gesendet, erstattet oder aufgeteilt, mit dem erstatteten Betrag
  und dem Grund.
- Die Gruppe Einnahmen erscheint, sobald ein Verkauf gehalten wird: was für
  laufende Zeiträume gehalten wird, was bereit ist und was gerade gesendet
  wird, mit einer Schaltfläche Auszahlen, die ausgegraut ist, bis ein Zeitraum
  endet.
- Eine Zahlung öffnet nie eine andere Seite. Die Wallet im Bereich bezahlt
  die USDC-Rechnung, und lososd lehnt eine Antwort der Edge ab, die den Browser
  auf eine Seite umleiten würde.
- Die Seiten können die Edge nicht selbst aufrufen, da die CSP der Admin-UI
  `connect-src 'self'` ist. Stattdessen leitet `lososd` weiter:
  `GET /api/market` und
  `POST /api/market/{payout,coins/key,listings,listings/close,orders,release}`.
  Einer Auszahlungsadresse oder einem Coin-Schlüssel fügt lososd die UUID der
  Box selbst hinzu. Das Relay verwendet die URL des Registrars, die
  Appliance-ID und das Proxy-Token, die `losos.edgeGateway.tunnel.enable`
  bereits bereitstellt. Es verlangt https und übergibt das Token an `curl`
  über stdin statt auf der Kommandozeile.
- Wo der Marktplatz aus ist (kein Proxy, die Edge hat ihn deaktiviert oder
  dieser Tenant ist nicht freigeschaltet), antwortet `GET /api/market` mit
  `{"available": false}` und Status 200, und der Bereich sagt das auch. Das
  ist absichtlich kein 404. Die Admin-UI behandelt ein 404 für den Rest der
  Sitzung als „diese Box bedient die Route nicht“.

## API {#api}

Alle Routen liegen auf der öffentlichen API des Registrars
(`register.<publicDomain>`). Authentifizierte Routen nehmen dieselben
`appliance_id` und `token` wie `/register`. Bodies sind JSON.

| Route                          | Auth       | Zweck                                                |
| ------------------------------ | ---------- | ---------------------------------------------------- |
| `GET /market/listings`         | keine      | Was jetzt gekauft werden kann. Nennt keinen Verkäufer |
| `POST /market/account`         | Token      | Deine Angebote, Käufe, Verkäufe, Ansprüche           |
| `POST /market/payout`          | Token      | `address`, `signature`, `box_uuid`; wohin USDC ausgezahlt wird |
| `POST /market/listings`        | Token      | `kind`, `unit_price`, `capacity`                     |
| `POST /market/listings/close`  | Token      | `listing_id`; bezahlte Bestellungen behalten ihre Einheiten; 409, solange ein bezahlter Zeitraum läuft |
| `POST /market/orders`          | Token      | `listing_id`, `quantity`; liefert die USDC-Rechnung  |
| `POST /market/sales/release`   | Token      | Zahlt die Verkäufe aus, deren Zeiträume vorbei sind; 409, solange es keine gibt |
| `POST /market/fees/pay`        | Token      | `tx`, `network`; rechnet eine USDC-Überweisung auf offene Coin-Gebühren an |

Jede Route antwortet mit 503, wenn der Marktplatz aus ist. Auf den
Token-Routen erhält ein Tenant ohne das `market`-Bit 403. Die öffentliche
Angebotsansicht gehört keinem Tenant, also passiert ihr das nie.
`POST /market/account` liefert die 100 jüngsten Käufe und Verkäufe auf jeder
Seite, laufende zuerst. Ein geschlossenes Angebot, bei dem niemand bestellt
hat, wird gelöscht; eines mit Bestellungen bleibt, solange diese bestehen.
Keine Partei erfährt die Appliance-ID der anderen, und die öffentliche
Angebotsansicht zeigt nie eine.

## Einrichtung für Betreiber {#operator-setup}

1. Versiegle einen RPC-Endpunkt pro USDC-Netz und den Releaser-Schlüssel, wie
   es die Betreiberhinweise beim Quellcode (`docs/ci-and-releases.md`)
   beschreiben, mit `losos edge secret set` aus dem Terminal-Client.
2. Setze `losos.edgeGateway.market.enable = true` und
   `losos.edgeGateway.market.usdc.enable = true` mit den Netzen.
3. Setze `losos.edgeGateway.tenants.<id>.market = true` für jede Box, die
   handeln darf.

:::tip[Auf Testnetzen beginnen]
Beginne auf den Testnetzen (Base Sepolia, Solana Devnet). Die Tests der Edge
laufen gegen einen Ersatz für jede Chain; der erste Lauf auf einem Testnetz
zeigt, was die echte annimmt.
:::

### Testmodus und Live-Modus {#test-mode-and-live-mode}

Die Edge liest den Modus an ihren USDC-Netzen ab: Testnetze betreiben den
Marktplatz im Testmodus, Live-Netze im Live-Modus, und eine Mischung lehnt
der Registrar ab. Jede Antwort des Marktplatzes enthält `"mode": "test"` oder
`"mode": "live"`.

Jeder Modus führt sein eigenes Buch: `market.json` für live und daneben
`market-test.json` für test. Um in den Live-Modus zu wechseln, trägst du die
Live-Netze ein. Die Testverkäufer, -angebote und -bestellungen bleiben im
Testbuch, der Live-Marktplatz beginnt ohne Angebote, und jeder Verkäufer
hinterlegt seine Auszahlungsadresse erneut. Trägst du wieder die Testnetze ein,
nutzt die Edge wieder das unveränderte Testbuch. Die Dienste von
Testbestellungen bleiben auf den Boxen der Verkäufer, bis der Betreiber sie
entfernt. Entferne sie, bevor du in den Live-Modus wechselst: Sie belegen dort
Plätze, die das Live-Buch nicht aufführt.

## Sicherheitseigenschaften {#safety-properties}

- Eine Zahlung zählt nur, wenn die Chain sie zeigt: die ID der Bestellung,
  den Betrag, den Escrow und die Adresse des Verkäufers, mit genügend
  Bestätigungen.
- **Der Registrar hält keinen Schlüssel, der allein Geld bewegen kann.** Eine
  Zahlung wartet im Escrow und bewegt sich nur mit zwei von drei Schlüsseln:
  der Box des Käufers, der Box des Verkäufers und dem Releaser der Edge. Ein
  kompromittierter Registrar kann die Unterschrift verweigern, aber niemanden
  bezahlen.
- Die Edge speichert ihre RPC-Endpunkte und den Releaser-Schlüssel nie im
  Klartext. Sie liegen als `systemd-creds`-Blobs vor, mit TPM2 versiegelt, wo
  die Edge eines hat, sonst mit dem Host-Schlüssel, und erreichen den
  Registrar über `LoadCredentialEncrypted=`. Eine Kopie von `/var` enthält nur
  Chiffretext. Ein fehlender Blob lässt dieses Netz mit 503 antworten.
- **Der Marktplatz identifiziert die Box über ihre UUID, nicht über ihren
  Wiederherstellungscode.** Der Wiederherstellungscode ist ein Zugangsnachweis
  und bleibt auf der Box. Die Box sendet einen daraus abgeleiteten
  Einwegwert, die ersten 16 Bytes von
  `SHA-256("losos-box-id-v1:" + code)` als UUID formatiert. Er bleibt über die
  Lebensdauer der Installation gleich und verrät nichts, woraus sich der Code
  zurückgewinnen ließe. Der Registrar prüft, dass es eine kanonische UUID ist.
  Der Browser kann sie nicht wählen, denn lososd fügt sie selbst hinzu.
- `market.json` hat die Rechte 0600 und wird atomar geschrieben. Eine Datei,
  die sich nicht parsen lässt, hindert die Edge am Start. Würde sie als leer
  behandelt, ginge die Aufzeichnung verloren, wer wofür bezahlt hat.
- Fehler von Chain und RPC bleiben im Journal; Aufrufer erhalten eine feste
  Meldung.

## Mit USDC zahlen {#paying-with-usdc}

Die Edge rechnet Bestellungen von Speicher, Rechenleistung und Maschinen in
USDC ab. Welche Netze sie annimmt, wählt sie selbst:

| Netz         | Für eine Test-Edge |
| ------------ | ------------------ |
| Base         | Base Sepolia       |
| Arbitrum One | Arbitrum Sepolia   |
| OP Mainnet   | OP Sepolia         |
| Solana       | Solana Devnet      |

Auf Solana hält das Programm `losos-escrow` die Zahlung, wo die Edge eines
nennt. Solana rechnet in Sekunden und für einen Bruchteil eines Cents ab,
deshalb bietet der Bereich es zuerst an. Eine Edge ohne das Programm bietet
Solana nur an, wenn sie auch direkte Zahlungen annimmt, da sich dort nichts
zurückhalten ließe.

Eine Edge läuft auf Live-Netzen oder auf Testnetzen, nie auf beiden, und im
Modus ihrer Netze. Eine Mischung lehnt der Registrar ab, damit keine
Testzahlung ins Live-Buch eingetragen wird. Jedes Netz hat einen eigenen
RPC-Endpunkt, mit systemd-creds versiegelt und nur vom Registrar gelesen. Die
Einrichtung beschreiben die Betreiberhinweise beim Quellcode
(`docs/ci-and-releases.md`).

### So zahlst du {#how-you-pay}

1. Im Markt eine Wallet anlegen, eine 12- oder 24-Wort-Phrase importieren
   oder eine Wallet im Browser verbinden: MetaMask, Rabby, Rainbow oder
   Coinbase Wallet für die Ethereum-Netze, Phantom, Solflare oder Backpack
   für Solana. Eine Phrase ergibt eine Adresse auf jedem Netz, das der Edge
   annimmt, abgeleitet wie in diesen Wallets (`m/44'/60'/0'/0/0` für
   Ethereum, `m/44'/501'/0'/0'` für Solana), also lässt sich eine hier
   erzeugte Phrase dort importieren und umgekehrt. Die Phrase wird im
   Browser verschlüsselt. Das Gerät bekommt sie nie.
2. Der Bereich zeigt das USDC der Wallet auf jedem Netz, daneben die Münze,
   mit der dort Gebühren bezahlt werden: ETH, auf Solana SOL.
3. Aus dem Angebot bestellen. Der Bereich zeigt
   den Betrag in USDC und fragt, auf welchem Netz gezahlt wird. Zuerst bietet
   er den Escrow auf Solana an, außer die Wallet hat das USDC nur auf einem
   anderen Netz; dann das Netz, auf dem die Wallet genug hat, mit der
   niedrigsten Gebühr.
4. Zahlen. Auf einem Ethereum-Netz genehmigt die Wallet USDC für
   `LososEscrow` und ruft `pay` auf. Der Vertrag hält die Zahlung und
   vermerkt Verkäufer, Gebühr und eine Rückgabefrist; beim Verkäufer kommt
   noch nichts an. Auf Solana ruft eine Transaktion `pay` des
   Escrow-Programms auf, das für die Bestellung eine Einlage eröffnet, das
   USDC hineinlegt und dieselben drei Angaben vermerkt. Die Einlage hält etwa
   0,0043 SOL Miete aus der Wallet, die zu ihr zurückgehen, wenn die Einlage
   geschlossen wird. Ohne das Escrow-Programm schickt eine Transaktion die
   Plattformgebühr an die Treasury und den Rest an den Verkäufer und nennt
   die Bestellung in einem Memo; die erste Zahlung an einen Verkäufer oder
   die Treasury eröffnet auch deren USDC-Konto, was etwas SOL kostet.
5. Der Edge liest die Transaktion über seinen Endpunkt für dieses Netz und
   markiert die Bestellung als bezahlt. Eine Transaktion bezahlt nur eine
   Bestellung. Die Bestellung nennt dann ihr Netz und verlinkt die
   Transaktion im Block-Explorer dieses Netzes, für Käufer und Verkäufer.
6. Auf einem Ethereum-Netz prüft der Edge danach die Adresse des Verkäufers
   in diesem Netz. Kann sie dort kein USDC empfangen, zahlt der Edge die
   ganze Zahlung an den Käufer zurück, und die Bestellung wird nicht
   ausgeführt. Sonst, und auf Solana immer, bleibt die Einzahlung im Escrow,
   solange der Zeitraum läuft, und der Edge rechnet sie ab, wie
   [Bezahlte Zeiträume und Erstattungen](#paid-periods-and-refunds)
   beschreibt: die Gebühr an die Treasury und den Rest an den Verkäufer,
   alles zurück an den Käufer oder eine Aufteilung. Die Bestellung zeigt,
   was davon geschah.

Bevor er eine Zahlung auf einem Ethereum-Netz zählt, prüft der Edge, dass der
RPC-Endpunkt für die Chain dieses Netzes antwortet, dass `LososEscrow`
Circles USDC dieser Chain einzieht, an die eingestellte Treasury zahlt und
Anweisungen vom eigenen Schlüssel des Edge annimmt, und dass die Chain nach dem
Block der Zahlung mindestens einen weiteren Block hat. `LososEscrow` nimmt
höchstens die Hälfte einer Zahlung, die feste Teilung bei Maschinen; die genaue
Gebühr und Rückgabefrist jeder Bestellung prüft der Edge.

Eine Verkäuferadresse kann USDC empfangen, wenn sie in diesem Netz keinen
Vertragscode hat oder nur eine Delegation nach EIP-7702, sodass sie ein Konto
bleibt, zu dem jemand den Schlüssel hat. Dass jemand ihn hat, hat schon die
Signatur der Auszahlungsadresse gezeigt. Die Treasury, der USDC-Vertrag, das
Escrow und die Nulladresse zählen nie. Eine Einzahlung kann nur an
Verkäufer und Treasury freigegeben werden, die bei der Zahlung vermerkt
wurden, an den Käufer zurückgehen oder zwischen beiden aufgeteilt werden
(`settle`); anderswohin schicken kann sie nichts. Wird eine Einzahlung 33
Tage nach der Bestellung noch gehalten, holt der Käufer sie direkt aus dem
Vertrag zurück. Der Edge zahlt mindestens zwei Tage vorher aus.

### Zwei von drei Schlüsseln

Eine gehaltene Zahlung bewegt sich nur, wenn zwei von drei Schlüsseln
signieren: der des Edge, der der Box des Käufers und der der Box des
Verkäufers. Die Wallet nennt beim Bezahlen die Schlüssel beider Boxen aus der
Rechnung, und der Edge zählt die Zahlung nur, wenn es die Schlüssel sind, die
ihm die beiden Boxen gegeben haben. Wann eine Zahlung freigegeben, erstattet
oder aufgeteilt wird, entscheidet wie bisher der Edge, und dann wartet er, bis
eine Box signiert:

- eine Freigabe braucht die Box des Verkäufers, die nur die Freigabe eines
  eigenen Verkaufs signiert;
- eine Erstattung oder Aufteilung braucht die Box des Käufers, die nur die
  Erstattung oder Aufteilung eines eigenen Kaufs signiert, oder die
  vollständige Rückgabe einer Zahlung, die für keine Bestellung gezählt wurde.

Jede Box prüft die Entscheidung vor dem Signieren gegen ihr eigenes Konto,
und der zweite Schlüssel ist die Transaktion des Edge selbst. Ein
gestohlener oder erzwungener Edge-Schlüssel allein bewegt also nichts, und
der Edge kann eine Zahlung auch nicht für immer festhalten, weil der Käufer
sie nach der Frist weiterhin zurückholt.

Der Schlüssel der Box ist das Credential `market-escrow-key`, beim ersten
Start erzeugt und versiegelt wie die anderen Geheimnisse der Box. Er
verlässt die Box nie: lososd leitet daraus einen Schlüssel für die
Ethereum-Netze und einen für Solana ab, meldet beide beim Edge an und
prüft bei jeder neuen Rechnung, dass sie seinen eigenen als den des Käufers
nennt. Eine Box fragt den Edge etwa einmal pro Minute nach Entscheidungen,
die auf sie warten, sodass eine Freigabe ein bis zwei Minuten nach der
Entscheidung des Edge abgeschlossen ist.

Was das nicht abdeckt:

- Edge und Verkäufer zusammen können weiterhin eine Zahlung für einen
  Zeitraum freigeben, der nie geliefert wurde, und Edge und Käufer zusammen
  eine für einen gelieferten erstatten. Die Höhe einer Aufteilung bestimmt
  allein der Edge, und die Box des Käufers nimmt sie an.
- Die Box des Käufers kann den Schlüssel des Verkäufers nicht prüfen, der
  über den Edge zu ihr kommt. Ein Edge, der dort seinen eigenen Schlüssel
  einsetzt, könnte eine Zahlung ohne die Box des Verkäufers an den
  vermerkten Verkäufer freigeben; das Geld geht trotzdem nur an diesen
  Verkäufer.
- Die übrigen Zahlungsdaten einer neuen Bestellung, die Adresse des
  Verkäufers und die Beträge, kommen ebenfalls über den Edge. Zwei von drei
  schützt bereits gehaltene Zahlungen, nicht die erste, die ein von jemand
  anderem kontrollierter Edge verlangt.

Auf Solana prüft der Edge, dass der Endpunkt den Genesis-Hash des Netzes
meldet und dass die Konfiguration des Escrow-Programms für die Treasury
Circles USDC und den eigenen Schlüssel des Edge nennt. Dann liest er die
Einlage, die die bestätigte Transaktion angelegt hat, und zählt sie nur, wenn
sie zu dieser Konfiguration gehört und die Bestellung, den Verkäufer und den
genauen Betrag, die Gebühr und die Rückgabefrist nennt. Das Programm hält
dieselben Regeln wie `LososEscrow`: höchstens die Hälfte als Gebühr, eine
Freigabe nur an den vermerkten Verkäufer und die Treasury, eine Erstattung
nur an den Käufer und die eigene Erstattung des Käufers erst nach der Frist.
Eine Einlage wird bei der Auszahlung geschlossen, und ihre Miete geht an den
Käufer zurück. Die kleine Gebühr seiner eigenen Transaktionen zahlt der Edge
in SOL, und er eröffnet die USDC-Konten von Verkäufer und Treasury, wenn sie
keine haben. Ohne das Escrow-Programm prüft er, dass die Transaktion
gelungen und bestätigt ist, dass ihr Memo die Bestellung nennt und dass das
USDC von Verkäufer und Treasury um genau ihre Anteile gewachsen ist.

Eine Bestellung hält ihre Einheiten eine Viertelstunde. In den letzten zwei
Minuten startet der Bereich keine Zahlung mehr, und er behält die Transaktion
einer gesendeten Zahlung, bis der Edge sie gezählt hat, sodass erneutes
Prüfen nie doppelt zahlt. Eine Zahlung nach Ablauf dieser Zeit gilt noch,
solange die Einheiten frei sind. Wurden sie inzwischen verkauft oder hat eine
andere Zahlung die Bestellung schon bezahlt, zahlt der Edge die Zahlung aus
dem Escrow zurück, und der Bereich sagt es. Eine direkte Zahlung auf Solana,
ohne das Escrow-Programm, bleibt beim Verkäufer, und die Rückzahlung muss
außerhalb des Markts geregelt werden.

:::tip[Testmünzen kommen aus Faucets]
Für einen Test-Edge kommt Test-USDC aus
[Circles Faucet](https://faucet.circle.com), der alle vier bedient. Test-ETH
gibt der Faucet jedes Netzes, Test-SOL der Solana-Faucet. Nichts davon hat
einen Wert.
:::

### USDC mit Euro kaufen {#buying-usdc-with-euros}

Eine Wallet mit einer Adresse auf Base kann dort bei
[Binance](https://www.binance.com) USDC mit Euro kaufen, mit deinem eigenen
Binance-Konto. Der Markt-Bereich zeigt die Zeile nur, wenn der Edge
Binance-Connect-Partner ist und auf dem Base-Mainnet abrechnet. Binance
verkauft nur USDC auf Base, Bitcoin und Monero zahlst du also weiter aus
einer eigenen Wallet.

1. Wähle Kaufen. Der Bereich sagt, dass Binance die USDC verkauft, nicht
   LosOS, und listet die Nutzungsbedingungen, Produktbedingungen, den
   Datenschutzhinweis und die Risikowarnung von Binance. Jedes Dokument
   öffnet sich in einem neuen Tab, und das Kästchen zum Akzeptieren bleibt
   gesperrt, bis du alle vier geöffnet hast. Dann gib einen Betrag von 1 bis
   100.000 Euro ein. Der Browser merkt sich, welche Fassung der Bedingungen
   du wann akzeptiert hast.
2. Leg die Bestellung an. Die Box schickt dem Edge nur den Betrag und die
   Adresse der Wallet. Der Edge signiert die Bestellung mit seinem
   Partnerschlüssel, und Binance antwortet mit einem Link zu seiner
   Bezahlseite.
3. Öffne Binance. Dort meldest du dich an, Binance prüft deine Identität,
   zeigt Kurs und Gebühr und nimmt die Zahlung. LosOS erhält deine Identität
   und Zahlungsdaten nie.
4. Solange er offen ist, fragt der Bereich den Edge alle 15 Sekunden nach
   der Bestellung, und nach einem Neuladen verfolgt er sie bis zu sieben Tage
   weiter. Er meldet, wenn Binance die Zahlung entgegennimmt, wenn es die
   USDC schickt und wenn sie geschickt sind, mit einem Link zur Transaktion
   auf Basescan. Behält Binance die USDC stattdessen in deinem Binance-Konto
   oder klappt der Kauf nicht, sagt der Bereich auch das.

Binance entscheidet, in welche Länder es verkauft. Zum Zeitpunkt dieses
Textes (Oktober 2026) hat Binance keine Lizenz nach der EU-Verordnung MiCA
und nimmt keine neuen Käufe von Einwohnern der EU an, ein Käufer in der EU
wird also auf der Seite von Binance abgelehnt.

Der Kauf ist eine Sache zwischen dir und Binance: Erstattungen und
Streitfälle gehen an Binance, nicht an den Edge.

### ENS-Namen und USDC senden {#ens-names-and-sending-usdc}

Der Bereich kann USDC aus der Wallet an eine Adresse auf jedem Netz des Edge
senden. Hat der Edge einen ENS-Endpunkt, zeigt der Bereich neben einer
Ethereum-Adresse auch ihren primären Namen und nimmt beim Senden auf einem
Ethereum-Netz einen Namen statt einer Adresse an. Namen werden im Ethereum
Mainnet nachgeschlagen, für einen Test-Edge auf Sepolia. Gefunden werden nur Namen mit Einträgen auf
der Chain: die Verwaltungsseite erreicht nichts außer dem Gerät, also werden
Namen über ein Gateway außerhalb der Chain nicht nachgeschlagen.

### So bekommst du Geld {#how-you-get-paid}

Mit der Wallet signieren, die USDC empfangen soll. Die Ethereum-Adresse nimmt
Verkäufe auf Base, Arbitrum und OP; sie kommen an, sobald der Zeitraum des
Käufers endet und der Edge die Zahlung aus dem Escrow freigibt. Derselbe
Klick signiert eine Solana-Adresse, die Verkäufe auf Solana auf dieselbe Weise
nimmt, oder direkt auf einem Edge ohne das Escrow-Programm. Der Edge prüft jede
Signatur, speichert nur die Adressen. Ein Verkäufer mit nur einer der beiden
wird nur Käufern auf dieser Art von Netz angeboten.
Dieselbe Phrase lässt sich in MetaMask, Rabby, Rainbow, Trust Wallet oder
Phantom importieren, wenn du das Geld ausgeben willst.

:::warning[Eine hier angelegte Wallet bleibt in einem Browser]
Eine im Markt angelegte Wallet ist nur in diesem Browser gespeichert, deshalb
fragt der Bereich vor dem Anbieten, wohin ihre Verkäufe gehen sollen. Mit ihr
wie oben signieren, oder „Adresse einer anderen Wallet nehmen“ wählen: die
Adresse einer Wallet einfügen, die du anderswo hältst, mit dieser Wallet die
Nachricht signieren, die der Bereich zeigt, und die Signatur einfügen. Der Edge
prüft sie genauso.
:::

## Mit Bitcoin zahlen {#paying-with-bitcoin}

Ein Edge, der in USDC abrechnet und direkte Zahlungen annimmt, kann für
Speicher-, Rechen- und Maschinenbestellungen auch Bitcoin annehmen. Er betreibt dafür einen eigenen
geprunten Bitcoin-Knoten: auf Mainnet für einen Live-Edge, auf testnet4,
Signet oder Regtest für einen Test-Edge. Der Registrar lehnt jede andere
Paarung ab, sodass ein Live-Edge nie Testmünzen zählt. Der Knoten hält eine
reine Beobachtungs-Wallet und keinen privaten Schlüssel.

### Für Bitcoin verkaufen {#selling-for-bitcoin}

Im Markt den erweiterten öffentlichen Schlüssel deiner Wallet in die
Bitcoin-Zeile einfügen: den zpub, xpub oder ypub, den Sparrow, Electrum oder
BlueWallet exportieren (auf einem Test-Edge einen vpub, tpub oder upub),
oder einen Output-Deskriptor mit Bereich. Der Schlüssel kann Adressen
erzeugen, aber nichts ausgeben, und einen privaten Schlüssel lehnt der Edge
ab. Jede Bestellung bekommt dann aus diesem Schlüssel eine Empfangsadresse,
die keine andere Bestellung benutzt hat, sodass die Münzen direkt in deine
Wallet gehen und dort wie jede andere Zahlung erscheinen. Nimm ein Konto nur
für diese Verkäufe: alles, was an eine Adresse geht, nachdem eine Bestellung
sie bekommen hat, zählt für diese Bestellung. Wallets prüfen nur etwa die
nächsten 20 unbenutzten Adressen; bleiben mehr als 20 Bestellungen
hintereinander unbezahlt, das Gap-Limit in der Wallet erhöhen, um die Zahlungen
danach zu sehen.

Die Plattformgebühr wird nicht von einer Bitcoin-Zahlung abgezogen. Der
ganze Betrag geht an den Verkäufer, und der Edge führt eine laufende Summe
der Gebühr auf diese Verkäufe, die der Verkäufer der Plattform schuldet und
im Bereich sieht (wie sie beglichen wird, steht unter
[Plattformgebühren aus Coin-Verkäufen](#platform-fees-on-coin-sales)). Ein
Verkäufer mit Bitcoin-Schlüssel und ohne USDC-Adresse kann
trotzdem anbieten; Käufer zahlen dann nur in Bitcoin.

### In Bitcoin bezahlen {#paying-in-bitcoin}

Bei der Bestellung unter „Zahlen mit“ Bitcoin wählen. Der Bereich zeigt den
Betrag in BTC, die Adresse, einen QR-Code und einen Link, der eine Wallet
auf dem Computer öffnet. Mit einer beliebigen Wallet zahlen; zurückmelden
muss man nichts. Der Knoten des Edge erkennt die Zahlung, und der Bereich zeigt
ihren Stand von gesehen bis bestätigt.

Der BTC-Betrag ist ein Angebot aus Preisquellen, die übereinstimmen, gültig
für eine Viertelstunde. Eine Bestätigung zählt eine Bestellung bis 50 $,
zwei bis 500 $, drei bis 5.000 $ und sechs darüber. Ist eine Zahlung zu klein,
sagt der Bereich, wie viel noch fehlt, und was über den Betrag hinausgeht,
bleibt beim Verkäufer. Eine Zahlung nach Ablauf des Angebots wird am Preis in
diesem Moment gemessen: innerhalb von 1 % wird die Bestellung abgeschlossen,
sonst fragt der Bereich nach der Differenz. Die Bestellung nennt dann Bitcoin
als Netz und verlinkt die Transaktion auf mempool.space.

## Mit Monero zahlen {#paying-with-monero}

Ein Edge, der in USDC abrechnet und direkte Zahlungen annimmt, kann für
dieselben Bestellungen auch Monero annehmen. Er betreibt dafür einen eigenen geprunten Monero-Knoten und daneben
einen Wallet-Dienst: auf Mainnet für einen Live-Edge, auf Stagenet oder
Testnet für einen Test-Edge. Der Registrar lehnt jede andere Paarung ab und
ebenso eine Adresse, die für ein anderes Netz gemacht ist als das des Knotens.

### Für Monero verkaufen {#selling-for-monero}

Im Markt zwei Dinge in die Monero-Zeile einfügen: die Hauptadresse deiner
Wallet, die mit 4 beginnt (für einen Test-Edge mit 5 oder 9), und ihren
privaten View-Key. Feather, Cake Wallet und die offiziellen Wallets zeigen
ihn neben dem Seed, bei den Schlüsseln der Wallet. Mit dem View-Key kann der
Edge lesen, was an deine Adressen geht, und sonst nichts: ausgeben kann er
damit nicht. Das Gerät prüft das Paar vor dem Senden und lehnt einen Spend-Key
mit einer Meldung ab, die ihn als solchen nennt, sodass ein versehentlich
eingefügter Spend-Key das Gerät nie verlässt. Den Seed nie einfügen.

Der Edge hält für dich eine reine View-Wallet und gibt jeder Bestellung die
nächste Subadresse des ersten Kontos deiner Wallet, sodass die Münzen direkt
in deine Wallet gehen. Deine Wallet findet sie auch: Sie prüft auch
Subadressen, die sie noch nicht angezeigt hat. Bleiben mehr als etwa 200
Bestellungen hintereinander unbezahlt, die Subadress-Vorschau (subaddress
lookahead) in der Wallet erhöhen, um die Zahlungen danach zu sehen.

Wie bei Bitcoin schuldet der Verkäufer die Plattformgebühr separat,
und die ganze Zahlung geht an den Verkäufer.

### In Monero bezahlen {#paying-in-monero}

Bei der Bestellung unter „Zahlen mit“ Monero wählen. Der Bereich zeigt den
Betrag in XMR, die Subadresse, einen QR-Code und einen Link, der eine Wallet
öffnet. Mit einer beliebigen Wallet zahlen. Zehn Bestätigungen zählen eine
Bestellung bis 5.000 $, zwanzig darüber; eine zu kleine, eine zu große und
eine verspätete Zahlung werden wie bei Bitcoin behandelt. Eine Zahlung, die
für spätere Blöcke gesperrt ist, zählt nicht. Monero verbirgt, wer wem was
gezahlt hat, daher nennt eine bezahlte Bestellung Monero als Netz ohne Link
zu einem Block-Explorer.

## Mit Zcash zahlen {#paying-with-zcash}

Ein Edge, der in USDC abrechnet und direkte Zahlungen annimmt, kann für
dieselben Bestellungen auch abgeschirmtes Zcash annehmen. Er betreibt keinen Zcash-Knoten. Er fragt
öffentliche lightwalletd-Server nach kompakten Blöcken, standardmäßig vier
Mainnet-Server verschiedener Betreiber, und entschlüsselt sie selbst, sodass
dein Viewing Key den Edge nie verlässt. Eine Zahlung zählt erst, wenn Server
zweier verschiedener Betreiber sie in einem Block mit demselben Hash zeigen;
was nur ein einziger Server zeigt, zählt nicht. Ein Live-Edge rechnet nur auf
Mainnet ab und fragt keinen Server, der ein anderes Netz meldet; Testnet und
Regtest sind für einen Test-Edge.

### Für Zcash verkaufen {#selling-for-zcash}

Im Markt den Unified Viewing Key deiner Wallet in die Zcash-Zeile einfügen:
den vollen, der mit `uview1` beginnt, oder besser den eingehenden, der mit
`uivk1` beginnt und nur zeigt, was ankommt, nichts von dem, was du sendest.
Der Schlüssel braucht einen Orchard-Teil, den jede seit 2022 angelegte Wallet
hat. Der Edge behält nur den Incoming Viewing Key dieses Teils, mit dem sich
lesen lässt, was ankommt, aber nichts ausgeben. Gerät und Edge lehnen einen
Spending Key und eine Seed-Phrase mit einer Meldung ab, die sagt, was es ist,
sodass ein versehentlich eingefügter Schlüssel das Gerät nie verlässt. Der
Bereich zeigt die erste Adresse deiner Wallet an, damit du siehst, an welche
Wallet Bestellungen gehen; den Schlüssel selbst zeigt er nie wieder.

Jede Bestellung bekommt eine neue abgeschirmte Adresse deiner Wallet: eine
reine Orchard-Unified-Adresse mit einem Diversifier-Index weit über denen,
die deine Wallet selbst vergibt. Deine Wallet findet Zahlungen daran von
selbst, weil sie alles entschlüsselt, was an eine Adresse ihres Schlüssels
geht. Seit NU6.3 geht eine Zahlung an eine Orchard-Adresse in den
Ironwood-Pool, der dieselben Schlüssel nutzt; der Edge liest beide.

Wie bei Bitcoin schuldet der Verkäufer die Plattformgebühr separat,
und die ganze Zahlung geht an den Verkäufer.

### In Zcash bezahlen {#paying-in-zcash}

Bei der Bestellung unter „Zahlen mit“ Zcash wählen. Der Bereich zeigt den
Betrag in ZEC, die Adresse, einen QR-Code und einen `zcash:`-Zahlungslink
(ZIP 321), der eine Wallet öffnet. Mit einer Wallet zahlen, die an eine
Unified-Adresse senden kann. Es zählen nur Zahlungen in Blöcken nach dem
Zeitpunkt, an dem die Bestellung die Adresse bekam, und eine Zahlung im
Mempool gilt als gesehen, sobald zwei Betreiber sie zeigen. Drei
Bestätigungen zählen eine Bestellung bis 50 $, sechs bis 500 $, zehn bis
5.000 $ und 24 darüber; eine zu kleine, eine zu große und eine verspätete
Zahlung werden wie bei Bitcoin behandelt. Die Zahlung ist abgeschirmt, daher
nennt eine bezahlte Bestellung Zcash als Netz ohne Link zu einem
Block-Explorer.

## Hardware aus Diagramme {#hardware-from-diagrams}

Mit `losos.lab.ordering.enable` hat LosOS Diagramme eine Schaltfläche
„Bestellen“, die die Teile eines Diagramms aus dem Hardwarekatalog des
offiziellen Edge kauft. Der Edge berechnet den Warenkorb selbst aus seinem
Katalog (`losos.edgeGateway.market.hardware.items`) und lehnt ein Land
außerhalb von `hardware.countries` ab. Die Bestellung
(`POST /market/hardware/orders`) speichert die Lieferadresse und die
Wallet, die zahlen wird, und antwortet mit dem Betrag und den EVM-Netzen,
die er annimmt. Die Seite sendet dann eine USDC-Überweisung über diesen
Betrag von dieser Wallet an die Kasse des Edge, aus der eigenen Wallet der
Box (ihr Passwort entsperrt sie) oder aus einer Wallet im Browser, und
`POST /market/hardware/pay` prüft sie auf der Chain so wie Coin-Gebühren.
Eine Überweisung zählt einmal, für eine Bestellung. Eine unbezahlte
Bestellung verfällt nach sieben Tagen. Der Betreiber versendet nach den
bezahlten Bestellungen im Buch des Edge (`hardware_orders` in
`market.json`).

## Plattformgebühren aus Coin-Verkäufen {#platform-fees-on-coin-sales}

Eine Zahlung in Bitcoin, Monero oder Zcash erreicht die Wallet des
Verkäufers vollständig, daher sind die 4 % der Plattform an diesen
Verkäufen eine Schuld, die die Edge für den Verkäufer führt. Der Bereich
Marktplatz zeigt sie in einer eigenen Zeile unter den Coin-Schlüsseln, mit
den Grenzen weiter unten. Beglichen wird sie in USDC, auf zwei Wegen.

**Aus USDC-Verkäufen.** Solange ein Verkäufer Coin-Gebühren schuldet, erhöht
die Edge die Gebühr seiner nächsten USDC-Bestellungen um den offenen Betrag,
auf den Ethereum-Netzen wie auf Solana. Der Käufer zahlt weiterhin den
angegebenen Preis. Nur der Anteil des Verkäufers ist kleiner, und der
Verkauf im Bereich nennt, wie viel davon auf offene Gebühren ging. Die
Gebühr übersteigt nie die Hälfte des Bestellpreises, das Höchste, was der
Escrow-Vertrag nimmt. Die Schuld sinkt erst, wenn das Geld die Kasse
erreicht: wenn der Escrow die Zahlung freigibt oder eine direkte Zahlung auf
Solana bestätigt ist. Eine Bestellung, die erstattet wird oder verfällt, zieht
nichts ein. Sind mehrere USDC-Bestellungen gleichzeitig offen, nimmt jede
nur, was die anderen nicht schon genommen haben. Zieht ein Verkauf mehr ein,
als noch offen ist, weil eine direkte Zahlung die Schuld inzwischen beglichen
hat, bleibt der Rest als Guthaben und zahlt zuerst die Gebühren der nächsten
Coin-Verkäufe.

**Direkt.** Die Gebührenzeile hat eine Schaltfläche, die den offenen Betrag
in USDC aus der Wallet im Bereich an die Kasse der Plattform sendet, auf
jedem Ethereum-Netz, auf dem die Edge abrechnet, und die Transaktion der
Edge übergibt. Die Edge liest sie von ihrem eigenen Knoten und rechnet sie
an, sobald sie so viele Bestätigungen hat wie eine Bestellzahlung. Sie
rechnet nur eine USDC-Überweisung an die Kasse von der Auszahlungsadresse
des Verkäufers an, jede Transaktion einmal und nie mehr als offen ist. Was
über die Schuld hinaus gezahlt wird, wird nicht erstattet. Auf Solana werden
keine Gebühren bezahlt.

**Wann Coin-Zahlungen stoppen.** Solange ein Verkäufer mehr als die Grenze
der Edge schuldet, 10 US-Dollar, sofern ihr Betreiber keine andere gesetzt
hat, oder seit mehr als 30 Tagen irgendeinen Betrag schuldet, können Käufer
ihn nicht in Bitcoin, Monero oder Zcash bezahlen. Eine neue Bestellung
bietet nur USDC an, und eine neue Coin-Zahlung wird mit dem Grund abgelehnt.
Eine Coin-Zahlung, die schon läuft, wird bis zum Ende verfolgt. USDC
funktioniert weiter und zahlt mit jedem Verkauf auf die Schuld ein, sodass
Käufer wieder in Coins zahlen können, sobald sie beglichen ist. Bei einem
Verkäufer, der nur Coins annimmt, kann bis dahin nicht bestellt werden.

## Nicht abgedeckt {#not-covered}

- **Streitfälle und Erstattungen, die nicht die Edge vorgenommen hat.** Eine
  Erstattung, nachdem der Verkäufer bezahlt wurde, ist Sache von Käufer und
  Verkäufer: Der Escrow hat die Zahlung schon freigegeben.
- **Messung auf die Sekunde.** Ein gemieteter Job wird in ganzen vCPU-Stunden
  berechnet, ab dem Moment, in dem der Edge ihn zum ersten Mal als laufend
  erkannt hat; er prüft alle paar Sekunden. Was der Edge beim Rest durchsetzt:
  Gekaufter Speicher ist auf die Größe seines Volumes begrenzt, nach Ende der
  bezahlten Zeit lehnt der Edge Anfragen an den Backup-Pfad ab (das beschreibt
  die [Erfüllung](#fulfilment)), und die Replikate einer abgelaufenen Maschine
  werden gestoppt.
- **Steuern, Rechnungsstellung und Verkäuferprüfung.** Der Betrieb eines Marktplatzes bringt
  rechtliche Pflichten mit sich, die davon abhängen, wo du tätig bist. Dies
  ist ein Experiment, keine Beratung.
