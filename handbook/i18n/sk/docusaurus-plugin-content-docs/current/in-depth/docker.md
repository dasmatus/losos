---
title: Docker pre každý účet
sidebar_position: 11
mdx:
  format: md
---

# Docker pre každý účet

Každý účet na zariadení, ktorý spúšťa kontajnery, má vlastného démona Docker.
Démon beží bez roota, ako systémový používateľ vytvorený len preň:

| Účet | Používateľ démona | Beží, keď |
| --- | --- | --- |
| `notshared` | `docker-notshared` | vždy |
| `shared` | `docker-shared` | zariadenie zdieľa úložisko v sieti |
| `kindashared` | `docker-kindashared` | zariadenie zdieľa so svojimi lokálnymi bránami |

## Prečo samostatný používateľ

Používateľ démona nie je účet. Nemá domovský priečinok, heslo ani
prihlasovací shell a nevlastní nič okrem úložiska obrazov v
`/var/lib/losos-docker/<účet>`. Kontajner beží ako tento používateľ alebo ako
jedno z jeho sub-id (od 500000, 600000 a 700000), nikdy ako root. Proces,
ktorý unikne z kontajnera, skončí u používateľa, ktorý nemôže čítať súbory
účtu.

## Hovorí s ním len lososd

Socket je `/run/losos-docker/<účet>/docker.sock`, v priečinku s právami 700,
ktorý patrí používateľovi démona. Otvoriť ho môže len tento používateľ a root.
lososd beží ako root, takže je jedinou cestou dnu. K démonovi sa nedostane
žiadna aplikácia, skupina ani port TCP a nedostane sa k nemu ani samotný účet.
[Formát aplikácií](app-format.md) odmietne každý súbor Compose, ktorý
menuje socket alebo adresu kontajnerového nástroja, takže aplikácia oň
nemôže požiadať.

## Sieť

Samotný Docker bez roota nemá na zariadení mosty ani prekryvné siete. Každá
služba potom beží na sieti hostiteľa, ako to formát aplikácií už vyžaduje, a
rootlesskit dá démonovi vlastný sieťový menný priestor cez pasta. Port, ktorý
tam kontajner otvorí, sa otvorí aj na zariadení. Keď sa démon pripojí k Swarmu,
Swarm pridá šifrovanú pripojiteľnú prekryvnú sieť `losos-mesh` na komunikáciu
medzi zariadeniami.

## Služby z obchodu

Služba z panela Obchod beží na Dockeri účtu, pod ktorým beží. Synchronizácia
obchodu zapíše pre každú službu jednu jednotku,
`losos-store-service-<id>`, ktorá spustí kontajner ako `docker-<účet>` na
sieti hostiteľa, bez oprávnení navyše a bez nových privilégií. Hodnoty služby
k nej prídu ako poverenie jednotky, nikdy v jej texte. Jej `/data` je jej
vlastný priečinok v dátovej doméne účtu. Domovský priečinok účtu zostáva
zatvorený pre jeho skupinu aj ostatných: zoznam prístupov pustí
`docker-<účet>` cez neho k tomuto priečinku, ale nedovolí mu ho vypísať, a
nechá to, čo kontajner zapíše, čitateľné pre účet. Doplnky stále bežia na
Podmane ako `notshared`. `nix/tests/store-docker.nix` takto spustí službu.

![Obchod so zobrazením systémových služieb: nainštalovaný Jellyfin spolu s Home Assistant, Paperless-ngx a Immich pripravenými na inštaláciu.](@site/docs/img/store-services-sk.png)

## KVM

Ak má box `/dev/kvm`, démon predvolene spúšťa kontajnery v KVM: crun,
zavolaný ako `krun`, spustí každý kontajner ako malý vlastný virtuálny
stroj (libkrun) s procesmi kontajnera vnútri. Proces, ktorý z kontajnera
unikne, skončí v jadre toho stroja, nie v jadre boxu. Sokety stroja sa
prenášajú do sieťového menného priestoru démona, takže služba na sieti
hostiteľa stále odpovedá na adresách boxu. Stroj služby z obchodu dostane
jeden virtuálny procesor a najviac 512 MiB pamäte a box mu stránku pridelí,
až keď ju stroj použije.

Box bez `/dev/kvm` (starší procesor alebo virtuálny stroj bez vnorenej
virtualizácie) spúšťa kontajnery cez runc ako doteraz, rovnako ako box v
emulátore, napríklad v QEMU bez KVM, ktorého `/dev/kvm` stroj libkrun
nespustí. Modul KVM procesora sa môže načítať chvíľu po štarte démona;
démon naň počká a raz sa reštartuje, aby ho prevzal.
`losos.docker.kvm = false` ponechá runc všade. `docker info` ukáže, ktorý
runtime démon zvolil.

VMM, ktorý libkrun spúšťa, je vlastný proces kontajnera. Ostáva v menných
priestoroch kontajnera, beží ako `docker-<account>` bez oprávnení (capabilities)
a bez nových privilégií, pod filtrom seccomp od Dockeru a vidí len súbory
kontajnera a jeho `/data`. Vnorená virtualizácia ostáva vypnutá. Jednotka
celého démona povoľuje zo zariadení len `/dev/kvm` a `/dev/net/tun`, necháva
`/usr`, `/boot` a `/etc` len na čítanie, zatvára moduly jadra, log jadra a
hodiny a povoľuje len sokety Unix, IP a netlink.

## Swarm

Docker Swarm je sieť mesh zariadenia a jeho jediná vrstva orchestrácie
kontajnerov; nahrádza Kubernetes, k3s, rke2, kubectl a Helm. Ten istý démon
môže byť správcom alebo pracovníkom Swarmu. Rola sa volí až za behu, takže
každé zariadenie štartuje ten istý obraz. Swarm počúva na všetkých adresách v
mennom priestore a ohlasuje adresu zariadenia v LAN, takže port 2377 vedie k
správcovi rovnako ako ktorýkoľvek port kontajnera.

Swarm prináša vlastnú infraštruktúru:

- **vstavanú routing mesh** na vstupnej prekryvnej sieti, takže publikovaný
  port služby odpovedá na každom zariadení Swarmu;
- **vstavaný load balancer** (virtuálna IP a interné DNS vyhľadávanie služieb),
  ktorý rozdeľuje požiadavky medzi zdravé repliky služby;
- replikáciu služieb, obmedzenia umiestnenia, tajomstvá a konfigurácie;
- **šifrovanú pripojiteľnú prekryvnú sieť** `losos-mesh`, vytvorenú pri
  `docker swarm init`. Hivemind cez ňu spája úložisko ([Hivemind](hivemind.md)).

Swarm používa porty 2377/tcp (správca), 7946/tcp a 7946/udp (gossip) a
4789/udp (VXLAN prekryv).

Zariadenie môže spustiť alebo sa pripojiť k Swarmu v LAN bez edge brány, cez
**Nastavenia → Mesh → Docker Swarm** alebo trasy `/api/swarm` v lososd:
`GET /api/swarm` hlási stav a uzly a `POST /api/swarm/init`, `/api/swarm/join`
a `/api/swarm/leave` Swarm spustia, pripoja alebo opustia. Zariadenie
pripojené k edge bráne si namiesto toho stiahne join token pracovníka z
registra edge brány a pripojí sa k správcovi uvedenému v
`losos.cluster.serverAddr` cez `losos-mesh-join`.

`nix/tests/docker-accounts.nix` spustí dve zariadenia. Overí, ktoré démony
bežia, komu patria a kto môže otvoriť ich sockety. Potom spojí dvoch démonov
`notshared` do Swarmu a spustí službu, ktorá odpovedá na oboch zariadeniach.

## Obmedzenia

Démon nemá používateľského správcu systemd, ktorého by požiadal o scope, preto
umiestňuje kontajnery ovládačom `cgroupfs` do vlastnej cgroup jednotky.
Limity pamäte a CPU pre jednotlivé kontajnery sa zatiaľ neuplatňujú. Limity
jednotky platia pre všetky kontajnery účtu spolu.
