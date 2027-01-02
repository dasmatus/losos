---
title: Docker-Volumes auf mehreren Boxen
sidebar_position: 12
mdx:
  format: md
---

# Docker-Volumes auf mehreren Boxen

Ein gewöhnliches Docker-Volume bleibt auf der Box, die es angelegt hat.
Verschiebt der Swarm einen Dienst auf eine andere Box, startet er dort mit
einem leeren Volume. Der Volume-Treiber `losos` hält ein Volume in mehreren
Kopien auf Boxen, die über [Hivemind](hivemind.md) gekoppelt sind oder [hinter
demselben Edge-Gateway](#same-gateway) stehen. So sind
die Daten überall da, wo der Dienst startet. Jede Box im Mesh hat den
Treiber.

## Eines anfordern

In einer Compose-Datei:

```yaml
services:
  db:
    image: postgres:17
    volumes:
      - db:/var/lib/postgresql/data
volumes:
  db:
    driver: losos
    driver_opts:
      size: 20G
      copies: "3"
```

Für einen einzelnen Dienst dasselbe als Mount:
`--mount type=volume,src=db,dst=/data,volume-driver=losos,volume-opt=size=20G,volume-opt=copies=3`.

| Option | Bedeutung | Ohne sie |
| --- | --- | --- |
| `size` | Die Größe des Volumes, von `64M` bis `4T`. Sie bleibt, wie sie angelegt wurde. | `10G` |
| `copies` | Auf wie vielen Boxen es liegt, von 1 bis 5. | `3` |

Ein Name meint auf jeder Box dasselbe Volume, solange es dasselbe Docker-Konto
ist. Die Apps des Besitzers und die Dienste des Mesh können beide ein Volume
`db` haben, und keine kann das der anderen benutzen. Die erste Kopie liegt auf
der Box, die das Volume anlegt, die anderen auf den gekoppelten Boxen, die
ihren Speicher teilen und am meisten Platz haben. Jede davon muss mit allen
anderen gekoppelt sein. Gibt es zu wenige solche Boxen, zeigt Docker den Grund
und legt kein Volume an. Platz wird erst mit den geschriebenen Daten belegt,
nicht am Anfang.

Eine gekoppelte Box, die aus ist, kann ein Volume mit dem gewünschten Namen
halten, und ein leeres neues darf es nicht ersetzen. Ein neues Volume braucht
deshalb mehr Kopien (`copies`), als gekoppelte Boxen nicht antworten. Sonst
nennt Docker diese Boxen: Schalten Sie sie ein, entkoppeln Sie sie oder
verlangen Sie mehr Kopien.

## Boxen hinter einem Edge-Gateway {#same-gateway}

Boxen, die mit demselben Edge-Gateway teilen, halten Kopien füreinander, und
niemand muss sie koppeln. Schalten Sie auf jeder Box **Mit den Edge-Gateways
dieses Netzwerks teilen** ein. Nach etwa zwei Minuten kennen sie einander, und
die Seite Mesh führt sie als **Gleiches Gateway** auf.

Einer solchen Box wird weniger anvertraut als einer gekoppelten:

- Sie bekommt nur Volumes, die die Box, der sie gehören, vorher verschlüsselt.
  Ein Volume, das nicht verschlüsselt ist, bleibt auf gekoppelten Boxen.
- Sie hält die Kopien getrennt von ihren eigenen Volumes, unter dem Namen der
  Box, der sie gehören. Deren andere Volumes kann sie weder finden noch öffnen.
- Ein Volume, das auf ihr angelegt wird, ist ihr eigenes, auch wenn eine andere
  Box den Namen benutzt.
- Sie nimmt Kopien nur an, solange mindestens ein Zehntel ihrer Platte frei
  bleibt.

Wählt ein neues Volume seine Boxen, kommen gekoppelte zuerst. Koppeln Sie zwei
Boxen hinter demselben Gateway, sind sie ab dann gekoppelt, und ein Gateway
kann das nicht aufheben.

Wer auf der Liste steht, entscheidet das Gateway. Mit
`losos.edgeGateway.lan.openEnrolment`, im [Gateway-Image](edge-federation.md)
eingeschaltet, kann jedes Gerät in seinem Netzwerk beitreten und Kopien
bekommen. Es sieht verschlüsselte Daten, ihre Größe und die Namen der Volumes
und der Boxen, denen sie gehören. Es kann seine Kopien auch löschen oder nicht
mehr antworten, wie bei einer kaputten Platte, und ein Gateway, das lügt, kann
nur solche Boxen aufführen. Machen Sie von Daten, die Sie nicht verlieren
dürfen, [Backups](../manual/backup-and-erase.md).

Ein Gateway führt bis zu 64 Boxen auf und streicht eine, von der es 30 Tage
nichts gehört hat. Gateways eines [Clusters](edge-federation.md) tauschen ihre
Listen nicht aus. Schalten Sie das Teilen aus, verlässt die Box die Liste, und
die Kopien, die sie hält, bleiben auf ihrer Platte, bis sie wieder teilt.

## Was passiert, wenn eine Box aus ist

Ein Schreibvorgang, den eine App auf die Platte erzwungen hat (`fsync`),
liegt auf der Mehrheit der Kopien, bevor die App weiterläuft.

| Kopien | Boxen, die aus sein dürfen |
| --- | --- |
| 1 oder 2 | keine |
| 3 oder 4 | eine |
| 5 | zwei |

Immer nur eine Box hängt ein Volume ein. Mehrere Container auf dieser Box
können es gemeinsam nutzen. Verliert die Box den Strom, startet der Swarm den
Dienst anderswo, und die neue Box übernimmt das Volume, sobald die alte rund
30 Sekunden nicht geantwortet hat. Alles vorher Erzwungene ist da. Was eine
App geschrieben und nie erzwungen hat, kann verloren gehen.

Solange zu wenige Kopien erreichbar sind, wartet ein erzwungener
Schreibvorgang und die App mit ihm. Er läuft von selbst weiter, wenn genug
Boxen zurück sind. Eine Box, die aus war, kopiert die verpassten Blöcke,
während der Dienst weiterläuft. Eine Box, die zurückkommt und das Volume noch
eingehängt hat, kann nichts ändern: Die anderen Kopien lehnen ihre
Schreibvorgänge ab.

`docker volume inspect` zeigt die Größe, die Boxen und auf der Box, die es
eingehängt hat, einen Zustand: `ready`, wenn jede Kopie alles hat,
`degraded`, wenn die Mehrheit alles hat, `stalled`, wenn Schreibvorgänge
warten.

## Den Speicher ansehen {#combined-storage}

Die Seite **Speicher** zeigt Administratoren den Abschnitt **Gemeinsamer
Speicher**, sobald eine Box im Mesh mit einer anderen gekoppelt ist oder mit
ihr hinter demselben Gateway steht. Einzurichten gibt es nichts. Der Abschnitt
zählt den Speicher dieser Box und dieser anderen Boxen zusammen, fragt sie alle 15 Sekunden neu und listet
auf, was jede Box beiträgt, und jedes Volume mit seinen Kopien. Ein Volume
mit Kopien auf Boxen, mit denen diese nicht gekoppelt ist, steht nur dann
dort, wenn auch diese Box eine Kopie hat.

![Gemeinsamer Speicher auf der Seite Speicher: die Summe von drei Boxen als ein Balken, Platz für neue Daten in 3 Kopien, eine Zeile je Box und ein Volume mit 3 von 3 Kopien.](@site/docs/img/mesh-storage-de.png)

**Platz für neue Daten** ist kleiner als der freie Platz aller Boxen zusammen,
weil alle Daten auf mehreren Boxen liegen. Bei drei Kopien auf drei Boxen ist
der freie Platz der Box, die am wenigsten davon hat, die Grenze. Antwortet
eine der drei nicht, gibt es keinen Platz, bis sie zurück ist: Ein neues
Volume bekäme seine drei Kopien nicht. Volumes, die schon drei Kopien haben,
arbeiten weiter. Von zwei Boxen, die nicht miteinander gekoppelt sind, bringt
nur die mit mehr freiem Platz etwas dazu, weil ein Volume nicht auf beiden
liegen kann. Ein neues Volume hat immer eine Kopie auf der Box, auf der es
angelegt wird, auch wenn sie ihren Speicher nicht teilt.

Ein Volume zeigt, wie viele seiner Kopien alles haben, was gespeichert wurde.
Administratoren lesen dieselben Zahlen im Feld `hiveStorage` der
[API der Box](../reference/api.md). Jede Box zählt die Boxen, mit denen sie
gekoppelt ist. Alle antworten also gleich, wenn jede mit allen anderen
gekoppelt ist und ihren Speicher teilt.

## Die Dateien Ihrer Apps {#apps}

Ihre Apps und die Dienste aus dem Store, die unter Ihrem Konto laufen, legen
ihre Dateien von selbst in solche Volumes. Jede App bekommt ein Volume in drei
Kopien. Dafür braucht es mindestens drei Boxen, die ihren Speicher teilen und
alle miteinander gekoppelt oder [hinter demselben Edge-Gateway](#same-gateway)
sind, und 10 GB Platz für neue Daten. Mit weniger
Boxen oder weniger Platz bleiben die Dateien auf dieser Box. Die Einstellung
heißt `losos.apps.pool` und ist standardmäßig an.

- **Eine App, die Sie installieren**, beginnt im gemeinsamen Speicher.
- **Eine App, die es schon gab**, zieht von selbst dorthin um. Während der
  ersten Kopie läuft sie weiter, für eine zweite, kurze hält sie an.
  Funktioniert sie dort nicht, kehrt sie in ihren Ordner zurück und bleibt da
  bis zu ihrer nächsten Version.
- **Die App läuft nur auf Ihrer Box.** Die anderen Boxen halten Kopien und
  starten nichts. Der Ordner der App hat denselben Pfad wie vorher.
- **Ist eine der drei Boxen aus**, läuft die App weiter. Sind zwei aus, warten
  ihre Schreibvorgänge, bis eine zurück ist. Kommen zwei nie wieder, lassen
  sich die Dateien der App nicht mehr öffnen. Die Backups der Box enthalten sie
  nicht. Exportieren Sie deshalb aus der App, was Sie nicht verlieren dürfen.
- **Schalten Sie das Teilen aus**, kopiert die Box die Dateien zuerst zurück.
  Passen sie nicht auf die Box oder sind zwei der drei Boxen aus, bleibt das
  Teilen an, das Anwenden schlägt fehl und nichts geht verloren.
- **Eine App, die Sie entfernen**, lässt ihre Dateien im gemeinsamen Speicher,
  so wie sie sonst ihren Ordner auf der Box lässt.

Höchstens 12 Apps nutzen den gemeinsamen Speicher gleichzeitig.

## Einen Dienst aktualisieren

Ein Update eines Dienstes mit einem solchen Volume muss die alte Aufgabe
stoppen, bevor es die neue startet (`order: stop-first`, die Voreinstellung
des Swarms).

## Eines löschen

`docker volume rm` löscht jede Kopie. Es weigert sich, solange eine Box das
Volume eingehängt hat und wenn die Mehrheit seiner Boxen nicht gefragt werden
kann. Eine Box, die aus war, löscht ihre Kopie von selbst, wenige Minuten
nachdem sie zurück ist.

## Wer es lesen kann

Die Kopien werden über die versiegelten Verbindungen von Hivemind gesendet und
liegen auf der verschlüsselten Platte jeder Box. Alles Weitere hängt davon ab,
wessen Docker das Volume angelegt hat.

- **Die eigenen Dienste des Mesh** können auf jeder der Boxen starten. Ihre
  Volumes sind deshalb vor den Boxen, die sie halten, nicht versiegelt: Eine
  gekoppelte Box, die ihren Speicher teilt, kann die lesen, die sie hält, und
  eine gekoppelte Box kann die Blöcke jedes Volumes anfordern. Koppeln Sie nur
  Boxen, deren Besitzern Sie die Daten der Dienste anvertrauen.
- **Alles andere**, auch Ihre Apps, verschlüsselt Ihre Box vor dem Senden. Der
  Schlüssel entsteht aus dem
  [Wiederherstellungscode](../reference/credentials.md) der Box. Die anderen
  Boxen halten also Blöcke, die sie nicht lesen können. Sie sehen, wie groß ein
  Volume ist und welche Teile sich ändern.

Auf einer Box liegt ein eingehängtes Volume in einem Ordner, den nur der
Docker seines eigenen Kontos öffnen darf.

## Wie es funktioniert

Die Kopien hält `losos-hivemind`, jede als Datenbankdatei unter
`/var/lib/losos-hivemind/volumes`. Gekoppelten Boxen antwortet es dafür auf
demselben LAN-Port und über dieselben Verbindungen wie der Rest von Hivemind.

`losos-volumes`, ein Dienst, der als root läuft, ist das Volume-Plugin für
Docker. Ein eingehängtes Volume reicht er dem Kernel der Box über einen
Unix-Socket (NBD) als Platte mit dem Dateisystem ext4. Erzwingt das
Dateisystem ein Schreiben, gehen alle seit dem letzten Mal geschriebenen
Blöcke an jede Kopie, als eine Aktualisierung von einer Version zur nächsten.
Eine Kopie übernimmt sie ganz oder gar nicht, und nur, wenn sie die Version
davor hat.

Zum Einhängen fordert eine Box die Kopien auf, ab jetzt jeden älteren
Schreiber abzulehnen, und braucht die Bestätigung der Mehrheit. Zwei
Mehrheiten haben immer eine Box gemeinsam, also hat eine dieser Kopien den
letzten erzwungenen Schreibvorgang. Der neue Schreiber aktualisiert eine
Mehrheit auf diese Version, bevor sich das Volume öffnet.

`nix/tests/swarm-volumes.nix` startet drei Boxen und einen Dienst, der auf
einem solchen Volume einen Zähler führt. Die Box, auf der er läuft, verliert
den Strom, und der Dienst zählt auf einer anderen Box von derselben Zahl
weiter. Die erste Box kommt zurück und kopiert die verpassten Blöcke, dann
verliert die zweite den Strom, und der Dienst läuft auf der ersten weiter.

Zum Zusehen: `nix run github:dasmatus/losos#losos-demo` auf einem
Linux-Computer mit Nix. Das startet drei Boxen, speichert Dateien über eine
davon und nimmt der Box, die sie ausliefert, den Strom. Eine Seite im Browser
zeigt dabei, was ein Laptop im selben Netz noch zurückbekommt. [Die README der
Demo](https://github.com/dasmatus/losos/tree/main/nix/demo/shared-storage)
beschreibt, wie sie ohne Netz läuft.

## Kopien einer älteren Version

Beim ersten Start dieser Version zieht jede Kopie in eine neue Datei um, denn
die Datenbank Turso, die sie jetzt verwendet, kann in die alten Dateien nicht
schreiben. Die neue Datei wird zurückgelesen und verglichen, bevor sie die
alte ersetzt. Ein Stromausfall dabei kostet nichts: Der nächste Start macht
weiter.

- Solange eine Box eine Kopie umzieht, ist diese Kopie nicht erreichbar.
  Aktualisieren Sie eine Box nach der anderen, damit eine Mehrheit bleibt.
- Die Box braucht so viel freien Platz, wie die Kopie belegt. Fehlt er, bleibt
  die alte Datei, wie sie ist, die Kopie bleibt unerreichbar, und das
  Protokoll von `losos-hivemind` nennt, wie viel frei sein muss. Die Box
  versucht es alle zehn Minuten erneut.
- Die alte Datei bleibt als `<id>.before-turso` neben der neuen, bis das
  Volume gelöscht wird.

## Grenzen

- Die Boxen und die Größe stehen beim Anlegen fest. Verlässt eine Box das Mesh
  für immer, wird ihre Kopie nicht verschoben.
- Ein erzwungener Schreibvorgang wartet auf das Netz. Eine Datenbank auf
  einem solchen Volume ist langsamer als auf der eigenen Platte der Box.
- Alle Kopien liegen auf Boxen, die einander in einem LAN erreichen.
- Jedes Konto kann auf einer Box höchstens 16 dieser Volumes gleichzeitig
  eingehängt haben.
