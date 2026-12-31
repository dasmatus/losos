---
title: In VMs ausprobieren
sidebar_position: 6
---

# In VMs ausprobieren

![Die Übersicht einer Box, die in einer virtuellen Maschine läuft.](@site/docs/img/overview-de.png)

Eine Zeile auf einem Linux-Rechner richtet zwei LosOS-Boxen mit einer Edge
dazwischen ein, als virtuelle Maschinen in einem privaten Netz, und zeigt,
was sie zusammen tun:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s --
```

Vorher muss nichts installiert sein. Fehlen die Werkzeuge (QEMU, swtpm,
OVMF) und ist Nix nicht installiert, um sie zu holen, meldet das Skript
das und hält an. Nichts braucht root (außer `--host-mdns`, siehe unten),
nichts wird außerhalb von `/nix` und dem Demo-Ordner
(`~/.local/share/losos-demo`) installiert, und nur dieser Rechner erreicht
die VMs.

## Was das Skript tut \{#what-the-script-does}

Zuerst prüft es den Rechner: Linux auf x86_64, KVM, Prozessoren,
Arbeitsspeicher, freier Plattenplatz und Nix. Dann schreibt es ein zweites
Skript, `stage2.sh` im Demo-Ordner, mit dem Gefundenen am Anfang, und
startet es. Das zweite Skript baut oder lädt alles und startet die VMs.
Später lässt es sich auch allein wieder starten.

Die Demo gibt es in zwei Größen, und das Skript wählt die größere, die der
Rechner ausführen kann:

| | Voll | Leicht |
| --- | --- | --- |
| Braucht | KVM, 14 GiB Arbeitsspeicher, 60 GB freien Platz | 6 GiB Arbeitsspeicher, 15 GB freien Platz |
| Die Boxen | vom Installations-ISO installiert, mit LosOS Cloud | die Admin-Seiten und die Teile, die sich mit der Edge verbinden |
| Die Edge | eine Edge-VM, die auch der Router des Netzes ist | das [Edge-Gateway](../in-depth/edge-federation.md) |
| Dauer | etwa eine halbe Stunde mit KVM | etwa 15 Minuten, mit oder ohne KVM, nach dem ersten Bauen |

`--full` oder `--light` am Ende des Einzeilers wählt die Größe selbst, zum
Beispiel `... | bash -s -- --light`.

## Was Sie sehen \{#what-you-see}

1. Zwei Boxen und keine Edge. Jede findet die andere im Netz unter ihrem
   `.local`-Namen, über mDNS, ohne dass etwas eingerichtet wird. Jede sucht
   eine Edge und findet keine. Gebeten, ihre Platte zu teilen, lehnt jede
   ab, weil es keine Edge gibt, über die sie teilen könnte.
2. Die Edge wird eingeschaltet. Beide Boxen finden sie im Netz von selbst.
3. Die Edge veröffentlicht beide Boxen unter ihren öffentlichen Namen, mit
   je einem Tunnel.
4. Box A öffnet Box B über die Edge unter ihrem öffentlichen Namen, und Box
   B öffnet Box A. Die Admin-Seiten werden über die Edge abgelehnt. Sie
   bleiben im lokalen Netz.
5. Beide Besitzer erlauben der Edge, ihre Box zu verwalten, und die eigene
   Seite der Edge zeigt beide.
6. Mit der Edge in Reichweite nehmen beide Boxen das Teilen ihrer Platte an.
7. Die Edge wird ausgeschaltet. Beide Boxen erkennen es, schließen ihre
   Tunnel, lehnen das Teilen wieder ab, und jede bedient weiter ihr eigenes
   Netz.

Um es jemandem Schritt für Schritt zu zeigen, fügen Sie `--pause` hinzu. Die
leichte Demo wartet dann bei jedem Schritt und gibt aus, wo im Browser die
Mesh-Seite jeder Box und die Seite der Edge zu öffnen sind.

## Einen neuen PC hinzufügen \{#add-a-new-pc}

Wenn die volle Demo läuft, schließe einen leeren PC an ihr Netzwerk an und sieh zu,
wie er sich selbst installiert ([Autoprovision](../in-depth/autoprovision.md)):

1. Schalte auf der Mesh-Seite von Box 1 das Teilen mit den Edge-Gateways dieses
   Netzwerks ein.
2. Öffne auf der Seite der Edge **Neue PCs** und schalte **LosOS auf neuen PCs
   installieren** ein. Warte, bis bei einer Box **Image bereit** steht.
3. Starte den PC:

   ```sh
   bash ~/.local/share/losos-demo/stage2.sh pc
   ```

Die Images enthalten das ab der ersten Version nach 0.9.1.

## Die offizielle Edge \{#the-official-edge}

Die Boxen haben neben der Edge der Demo die Adresse einer weiteren:
`https://losos-edge.onrender.com`, eine öffentliche Edge, die nur für Demos
läuft. Eine Box beantwortet damit die Frage, ob es eine Edge gibt, über die
sie teilen könnte. Ist der Rechner online, erscheinen die Ablehnungen aus den
Schritten 1 und 7 deshalb nicht. Mit `--edge none` sehen Sie sie:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s -- --edge none
```

`--edge` nimmt auch die Adresse einer anderen Edge. Die öffentliche Edge
veröffentlicht keine Box: Sie hat keinen Tunnel, kein Mesh und keinen Markt,
und die Edge im eigenen Netz der Boxen hat immer Vorrang. Die öffentliche Edge
stoppt, wenn niemand sie benutzt, und startet bei Bedarf wieder, daher finden
die Boxen sie manchmal erst nach einer Minute. Die Images enthalten die Adresse
ab der ersten Version nach 0.8.0. Ältere ignorieren sie.

Für eine echte Box mit der Adresse dieser Edge bauen Sie das Installationsmedium
für Demos:

```sh
nix build .#nixosConfigurations.iso-demo.config.system.build.isoImage
```

## Die Boxen über ihren Namen öffnen \{#open-the-boxes-by-name}

Die VMs antworten über mDNS für `boxa.local`, `boxb.local` und
`edge.local`, aber nur in ihrem eigenen Netz. Das Skript prüft, ob dieser
Rechner einen mDNS-Responder hat (Avahi, oder systemd-resolved mit
eingeschaltetem mDNS) und ob Programme ihn nach `.local`-Namen fragen
(nss-mdns oder nss-resolve). Ist beides da, fügen Sie `--host-mdns` hinzu:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s -- --host-mdns
```

Es legt ein Netzwerkgerät an, `vde-tap77`, das diesen Rechner ins Netz der
VMs bringt. Nur dieser Schritt braucht root, über `sudo`, `doas` oder
`run0`, je nachdem, was der Rechner hat. Der Responder hier empfängt dann die
Ankündigungen der VMs, und ein Browser öffnet `http://boxa.local/` wie eine Box
in einem echten Netz. `bash ~/.local/share/losos-demo/stage2.sh host-mdns-off`
entfernt das Gerät. Löst ein Name nicht auf, verwirft die Firewall vielleicht
UDP-Port 5353 auf diesem Gerät.

## Was anders ist als im echten Einsatz \{#how-it-differs-from-a-real-setup}

- Die Edge hat kein Zertifikat, weil ein privates Netz keinen öffentlichen
  Namen hat, den es nachweisen könnte. Eine echte Edge mit öffentlichem
  Namen bekommt eines von Let's Encrypt.
- Die öffentlichen Namen der Boxen richtet die Demo auf die Edge. In einem
  echten Netz tut das DNS.
- Die Edge ist eine Firmen-Edge, keine offizielle, daher bleibt der Markt
  aus.
- In der leichten Demo läuft LosOS Cloud nicht. Ein kleiner Platzhalter
  antwortet an seiner Stelle, hinter dem echten Webserver der Box.
