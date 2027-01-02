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
| `notshared` | `docker-notshared` | na zariadení vždy, na bráne nikdy |
| `shared` | `docker-shared` | zariadenie zdieľa úložisko v sieti |
| `kindashared` | `docker-kindashared` | zariadenie zdieľa so svojimi lokálnymi bránami |
| mesh | `docker-mesh` | zariadenie je v sieti mesh |

## Prečo samostatný používateľ

Používateľ démona nie je účet. Nemá domovský priečinok, heslo ani prihlasovací
shell a nevlastní nič okrem úložiska obrazov v `/var/lib/losos-docker/<účet>`.
Kontajner beží ako tento používateľ alebo ako jedno z jeho sub-id (od 500000,
600000 a 700000), nikdy ako root. Proces, ktorý unikne z kontajnera, beží ako
používateľ, ktorý nemôže čítať súbory účtu.

## Pripája sa k nemu len lososd

Socket je `/run/losos-docker/<účet>/docker.sock`, v priečinku s právami 700,
ktorý patrí používateľovi démona. Otvoriť ho môže len tento používateľ a root.
lososd beží ako root a je jediným programom, ktorý sa k nemu pripája zvonka.
Používa ho aj vlastný [plugin zariadenia pre porty](#publikované-porty), ktorý
beží v démonovi. K démonovi sa nedostane žiadna aplikácia, skupina ani port TCP
a nedostane sa k nemu ani samotný účet. [Formát aplikácií](app-format.md)
odmietne každý súbor Compose, ktorý menuje socket alebo adresu kontajnerového
nástroja, takže aplikácia oň nemôže požiadať.

## Sieť

Služba beží na sieti hostiteľa, ako to formát aplikácií už vyžaduje, alebo na
prekryvnej sieti Swarmu. rootlesskit dá démonovi cez pasta vlastný sieťový
menný priestor a port, ktorý tam kontajner otvorí, sa otvorí aj na zariadení.
Predvolený most Docker bez roota na zariadení nemá. Keď sa démon pripojí k
Swarmu, Swarm pridá pripojiteľnú prekryvnú sieť `losos-mesh` na komunikáciu
medzi zariadeniami a Swarm môže mať vedľa nej ďalšie. Ako fungujú bez roota,
je v časti [Swarm](#siete-swarmu-bez-roota).

## Publikované porty

Firewall zariadenia otvorí port pre LAN, kým ho kontajner alebo služba Swarmu
publikuje (`docker run --network front -p 8080:80`, `docker service
create --publish 8080:80`), a zavrie ho, keď port zmizne. Pre port netreba nič nastavovať.
Zatvorené ostávajú tri druhy portov:

- port publikovaný na `127.0.0.1`, ktorý je len pre daný Docker;
- port, na ktorom kontajner v sieti hostiteľa počúva, ale nepublikuje ho;
- každý port Swarmu siete mesh na zariadení, ktoré používa edge, lebo o tom, čo
  sa tam publikuje, môže rozhodovať prevádzkovateľ edge. Zatvorené ostanú, aj keď
  tunel neskôr vypnete.

Docker bez roota nesmie meniť firewall zariadenia, preto sa o prácu delia dve
časti. V každom démonovi beží
[spravovaný plugin Dockera](https://docs.docker.com/engine/extend/)
`losos/ports`. Číta zoznam publikovaných portov démona a každé dve sekundy ho
ohlási. Nemá žiadne oprávnenia (capabilities) a má vlastný profil AppArmor. Na
zariadení hlásenie prijíma služba `losos-docker-ports` a port otvorí, len ak na
ňom počúva démon daného účtu a žiadny iný program. Kontajner preto nikdy
neotvorí port samotného zariadenia, ani keby démona ovládol. Keď sa plugin alebo
jeho démon zastaví, jeho porty sa zavrú.

Cez tieto porty sa dostanú len súkromné adresy (`10.0.0.0/8`, `172.16.0.0/12` a
`192.168.0.0/16`) a len cez IPv4. Router sa nemení, takže z internetu nebude
dostupné nič nové. Vypína sa to voľbou `losos.docker.openPorts = false`, a na
samotnom edge je to vypnuté. **Nastavenia → Záznamy** so službou **Celý denník**
ukazujú každý port, keď sa otvorí a zavrie.

`nix/tests/docker-ports.nix` to overuje z notebooku v LAN dvoch zariadení.

## Služby z obchodu

Služba z panela Obchod beží na Dockeri účtu, pod ktorým beží. Synchronizácia
obchodu z každej služby urobí samostatný stack, `store-<id>`, ktorý spustí
kontajner pod `docker-<účet>` na sieti hostiteľa, bez oprávnení navyše a bez
nových privilégií. Jej `/data` je jej
vlastný priečinok v dátovej doméne účtu. Domovský priečinok účtu zostáva
zatvorený pre jeho skupinu aj ostatných: zoznam prístupov pustí
`docker-<účet>` cez neho k tomuto priečinku, ale nedovolí mu ho vypísať, a
nechá to, čo kontajner zapíše, čitateľné pre účet. Doplnky stále bežia na
Podmane ako `notshared`.

PostgreSQL, Redis, MariaDB a MySQL bežia ako databázový
používateľ z vlastného obrazu. Zariadenie overí, že odpovedajú, skôr než ich
označí za spustené, a heslo im odovzdá ako tajomstvo Swarmu. Pri každom inom
obraze použije vlastnú kontrolu stavu obrazu, ak ju obraz má, a hodnoty, ktoré
ste zadali, sú nastavenia služby. Obraz, ktorý musí štartovať ako root s
právami navyše, napríklad `nginx`, tu nebeží. `backend/store-core/data/services.json` uvádza
služby s obrazom, portom, dátovým priečinkom, používateľom a nastaveniami.
Súbor zapisuje `nix/store-list/update.ts` zo zoznamu awesome-selfhosted, z
receptov vedľa neho a z pravidiel, ktoré vynechajú to, čo už robí aplikácia
LosOS. Služba, ktorá podpisuje svoje relácie, dostane náhodnú hodnotu
vytvorenú pre túto inštaláciu. `nix/tests/store-docker.nix`
takto spustí službu a databázu.

![Obchod so zobrazením systémových služieb: nainštalovaný Jellyfin spolu s Home Assistant, Audiobookshelf a FreshRSS pripravenými na inštaláciu.](@site/docs/img/store-services-sk.png)

## Stacky

Aplikácie ([Formát aplikácií](app-format.md)) a služby z obchodu sú stacky:
Docker každého účtu je Swarm s jedným zariadením na loopback portoch 2471 až
2473 a `losos-stack` mu pošle jeden stack na aplikáciu. Swarm ho potom spustí
po každom reštarte, nahradí službu, ktorá sa zastaví, a uchováva jej tajomstvá
a konfigurácie. Aktualizácia, ktorá nefunguje, sa vráti na predchádzajúcu
verziu. `losos-stack` najprv stiahne obrazy a počká, kým každá služba beží
ustálene, takže neúspešná inštalácia povie prečo.

`127.0.0.1` v aplikácii je Docker jej účtu, nie zariadenie: aplikácie jedného
účtu sa tam navzájom dosiahnu, vlastné služby zariadenia nie.

## KVM

Ak má box `/dev/kvm`, démon predvolene spúšťa kontajnery v KVM: crun, zavolaný
ako `krun`, spustí každý kontajner ako malý vlastný virtuálny stroj (libkrun)
s procesmi kontajnera vnútri. Proces, ktorý z kontajnera unikne, beží na jadre
toho stroja, nie na jadre boxu. Sokety stroja sa otvárajú v sieťovom mennom
priestore démona, takže služba na sieti hostiteľa stále odpovedá na adresách
boxu. Stroj služby z obchodu dostane jeden virtuálny procesor a najviac 512
MiB pamäte a box mu stránku pridelí, až keď ju stroj použije.
Za každý súbor, ktorý stroj používa, drží box jeden otvorený. Program stroja
ich preto smie mať otvorených toľko, koľko povoľuje tvrdý limit démona.

Box bez `/dev/kvm` (starší procesor alebo virtuálny stroj bez vnorenej
virtualizácie) spúšťa kontajnery cez runc ako doteraz, rovnako ako box v
emulátore, napríklad v QEMU bez KVM, ktorého `/dev/kvm` stroj libkrun
nespustí. Modul KVM procesora sa môže načítať chvíľu po štarte démona; démon
naň počká a raz sa reštartuje, aby ho použil. `losos.docker.kvm = false`
ponechá runc všade. `docker info` ukáže, ktorý runtime démon používa.

VMM, ktorý libkrun spúšťa, je vlastný proces kontajnera. Ostáva v menných
priestoroch kontajnera, beží ako `docker-<account>` bez oprávnení
(capabilities) a bez nových privilégií, pod filtrom seccomp od Dockeru a vidí
len súbory kontajnera a jeho `/data`. Vnorená virtualizácia ostáva vypnutá.
Jednotka celého démona povoľuje zo zariadení len `/dev/kvm` a `/dev/net/tun`,
necháva `/usr`, `/boot` a `/etc` len na čítanie, blokuje prístup k modulom
jadra, logu jadra a hodinám a povoľuje len sokety Unix, IP a netlink.

## AppArmor

Každý kontajner beží pod profilom AppArmor, ktorý vynucuje jadro, navyše k
menným priestorom a filtru seccomp od Dockeru. Kontajner ho nemôže vypnúť a
privilegovaný kontajner má ten istý profil. Profil odmieta:

- pripájanie súborových systémov a vlastné používateľské menné priestory;
- zápis do nastavení jadra v `/proc` a `/sys` a čítanie jeho kľúčov a
  symbolov;
- surovú pamäť a celé disky;
- soket kontajnerového démona;
- paketové sokety, takže kontajner nemôže zachytávať prevádzku siete, ktorú
  zdieľa;
- každé oprávnenie (capability) mimo predvolenej sady Dockeru a signály či
  trasovanie smerom k procesu mimo kontajnera.

Vlastné súbory a programy kontajnera, TCP, UDP a sokety Unix ostávajú bez
obmedzenia.

Rootless Docker to sám nedokáže, lebo nesmie nahrať profil do jadra. Box
nahráva profily pri štarte ako root a malý program, ktorý beží pred runtime
kontajnerov, zapíše názov profilu do konfigurácie každého nového kontajnera.
Ak profil chýba, kontajner sa nespustí.

Profily sú dva. `losos-container` je pre kontajner pod runc.
`losos-container-vm` je pre monitor kontajnera v KVM: programy kontajnera bežia
vnútri stroja, takže monitor nesmie na boxe spustiť vôbec žiadny program.

AppArmor je stále zapnutý, žiadne nastavenie ho nevypína.
`nix/tests/docker-apparmor.nix` overuje bežné, privilegované aj Swarm
kontajnery.

## Swarm

Docker Swarm je sieť mesh zariadenia a jeho jediná vrstva orchestrácie
kontajnerov; nahrádza Kubernetes, k3s, rke2, kubectl a Helm. Beží vo
vlastnom démone `docker-mesh`, oddelene od vlastníkovho `docker-notshared`,
takže úlohy siete mesh nikdy nebežia v účte vlastníka. Ten istý démon
môže byť správcom alebo pracovníkom Swarmu. Rola sa volí až za behu, takže
každé zariadenie štartuje ten istý obraz. Swarm počúva na všetkých adresách v
mennom priestore a ohlasuje adresu zariadenia v LAN, takže port 2377 vedie k
správcovi rovnako ako ktorýkoľvek port kontajnera.

Staršie verzie púšťali Swarm siete mesh v `docker-notshared`. Zariadenie ho po
aktualizácii raz presunie do `docker-mesh`: zostane pripojené a brána si
ponechá svoje služby aj pripájacie tokeny. Obrazy sa stiahnu znova.
Zariadenie, ktoré medzitým mesh opustilo, premenuje priečinok so starým stavom
na `swarm.old`, aby aplikácie vlastníka dostali vlastný Swarm.

Swarm obsahuje:

- **vstavanú routing mesh** na vstupnej prekryvnej sieti, takže publikovaný
  port služby odpovedá na každom zariadení Swarmu;
- **vstavaný load balancer** (virtuálna IP a interné DNS vyhľadávanie služieb),
  ktorý rozdeľuje požiadavky medzi zdravé repliky služby;
- replikáciu služieb, obmedzenia umiestnenia, tajomstvá a konfigurácie;
- **šifrovanú pripojiteľnú prekryvnú sieť** `losos-mesh`, vytvorenú pri
  `docker swarm init`. Kópie [zväzkov](docker-volumes.md) idú namiesto toho
  cez vlastné spojenia [Hivemindu](hivemind.md).

Swarm používa porty 2377/tcp (správca) a 7946/tcp a 7946/udp (gossip).
Prekryvné siete medzi zariadeniami idú cez 4790/udp a na 4790/tcp si
zariadenia navzájom posielajú verejný kľúč. Zariadenie mimo siete mesh spustí
`docker-mesh` a otvorí tieto porty, až keď založí Swarm alebo sa k nejakému
pripojí. Porty, ktoré služba publikuje, otvorí firewall zariadenia sám
([Publikované porty](#publikované-porty)).

### Prepínač zdieľania {#sharing-switch}

**Zdieľať s bránami tejto siete** na paneli Mesh (`losos.sharingLocally`) zapína
a vypína [Hivemind](hivemind.md) aj účasť zariadenia v Swarme naraz. Ktorý Swarm
to je, závisí od siete:

| V sieti zariadenia | Správca | Zariadenie |
| --- | --- | --- |
| je edge brána | brána | pripojí sa ako pracovník do minúty od jej nájdenia |
| nie je brána | zariadenia, najviac tri z nich | vytvorí jeden Swarm so zariadeniami, s ktorými je [spárované](hivemind.md#párovanie) |

Brána vydá token pracovníka iba zariadeniam vlastnej siete, na
`POST /cluster/lan`. Zariadenie sa pýta každú minútu, takže nasleduje bránu,
ktorá dostala novú adresu alebo nový Swarm. Zapína to
`losos.edgeGateway.cluster.openJoin` a [obraz brány](edge-federation.md) to má
zapnuté. Zariadenia jednej brány si aj [navzájom držia kópie
zväzkov](docker-volumes.md#same-gateway), na `POST /cluster/pool`.

Správca rozhoduje, čo beží, takže ten, kto vo vašej sieti prevádzkuje bránu,
môže spúšťať kontajnery v `docker-mesh` každého zariadenia, ktoré s ňou zdieľa.
Bežia oddelene od účtu a dát vlastníka.

Keď sa brána objaví v sieti, ktorej zariadenia už majú vlastný Swarm, prejde do
jej Swarmu zariadenie, ktoré je samo v prázdnom Swarme. Swarm s druhým
zariadením alebo so službou zostane, ako je.

Vypnutie prepínača nič nevymaže:

- Zariadenie sa vyprázdni, vzdá sa úlohy správcu a odíde. Ostatné zariadenia
  pokračujú so službami.
- Ak nezostáva iný správca, Swarm sa na zariadení odloží aj so službami a
  tajomstvami. Vráti sa, keď je prepínač znova zapnutý.
- Hivemind sa zastaví. Jeho kópie [zväzkov](docker-volumes.md) zostanú na disku.
  Zväzok funguje bez tohto zariadenia ďalej, kým je väčšina jeho kópií na
  ostatných, inak počká, kým zariadenie znova nezdieľa.

Zariadenie v mesh vzdialenejšieho edge (`losos.cluster.enable` s tunelom) si
stiahne join token pracovníka z registra toho edge a pripojí sa k správcovi
uvedenému v `losos.cluster.serverAddr` cez `losos-mesh-join`.

Dopyt `swarmStatus` v API ukáže stav a uzly. Mutácie `swarmStart`, `swarmJoin` a
`swarmLeave` sú pre zariadenie, ktoré nič nezdieľa.

`nix/tests/kindashared.nix` spustí bránu a zariadenie: prepínač bez brány,
brána preberie správu, zmení sa jej adresa a prepínač sa vypne.
`nix/tests/sharing-toggle.nix` robí to isté s dvomi zariadeniami bez brány.

`nix/tests/docker-accounts.nix` spustí dve zariadenia. Overí, ktoré démony
bežia, komu patria a kto môže otvoriť ich sockety. Potom spojí dvoch démonov
`notshared` do Swarmu a spustí službu, ktorá odpovedá na oboch zariadeniach.

### Siete Swarmu bez roota

Jadro dovolí Dockeru bez roota menej, než Swarm potrebuje. Zariadenie preto
používa dva iné mechanizmy.

**Rozdeľovanie záťaže.** Docker zvyčajne rozdeľuje požiadavky cez IPVS, ktoré
smie nastaviť iba root zariadenia. Tunajší démoni namiesto toho používajú
nftables (`--firewall-backend=nftables`), ktoré fungujú aj v ich vlastných
menných priestoroch. Požiadavka na adresu služby alebo na jej publikovaný port
na ktoromkoľvek zariadení Swarmu ide na náhodne vybranú úlohu služby. Keď sa
úlohy spustia alebo zastavia, Docker pravidlá hneď zmení.

**Cesta medzi zariadeniami.** Každé zariadenie si vytvorí kľúč WireGuard a
drží ho pri svojich ostatných [prístupových
údajoch](../reference/credentials.md). `losos-swarm-link` vytvorí sieťové
rozhranie na zariadení a presunie ho do menného priestoru démona, ktorý je v
sieti mesh. Prevádzka všetkých prekryvných sietí ide cez neho šifrovaná. Kľúče
ostatných zariadení nájde plugin `swarmnet` v lososd a `losos-swarm-net@mesh`
ich na rozhraní nastaví zvnútra menných priestorov démona. Adresa zariadenia
je tam začiatok SHA-256 jeho verejného kľúča. Swarm svojim členom oznamuje
adresy ostatných, takže cudzí kľúč žiadnej nezodpovedá a je odmietnutý. Sieť s
`--opt encrypted` funguje tiež a šifruje ju WireGuard. Paket pre takúto sieť,
ktorý neprišiel cez toto rozhranie, Docker naďalej zahodí.

Mená nepotrebujú nič navyše: `web` je adresa služby a `tasks.web` sú adresy
jej úloh, na každom zariadení s kontajnerom v danej sieti.

Dopyt `swarmNetworks` v API ukáže, čo plugin našiel: prekryvné siete každého démona,
zariadenia v každej z nich, zariadenia, na ktoré šifrovaná cesta dosiahne, a
tie, na ktoré ešte čaká.

`nix/tests/swarm-net.nix` spustí tri zariadenia a toto všetko overí zo
zariadenia, na ktorom nebeží žiadna úloha služby: mená, obe úlohy na
publikovanom porte každého zariadenia, nič čitateľné v sieťovej prevádzke,
reštartovaného démona a vypnuté zariadenie.

[Edge brána](../types/official-edge.md), ktorá spravuje Swarm, nemá lososd,
a teda ani šifrovanú cestu: prekryvné siete siahajú od zariadenia k zariadeniu,
nie na samotnú bránu.

### Pripojenie cez hivemind

Bez brány v sieti si box, ktorý zdieľa, zostaví Swarm sám, s boxmi, s ktorými
je spárovaný cez [Hivemind](hivemind.md), bez edge a bez vpisovania tokenu.
Rovnako aj box v sieti mesh, ktorý drží jej konfiguráciu
([Autoprovision](autoprovision.md)). Každých 20 sekúnd lososd zapíše ponuku boxu
do vlastného priečinka hivemindu: v ktorom Swarme je, jeho správcov a pri
správcovi aj tokeny na pripojenie. Ponuka je podpísaná kľúčom boxu pre sieť a
box prijme len ponuky podpísané za posledné tri minúty, a to kľúčom, o ktorom
spárovaný box sám cez spárované spojenie povedal, že je jeho, alebo kľúčom z
`losos.autoprovision.trustedKeys`. Box, ktorý nie je v žiadnom Swarme, sa
pripojí k Swarmu boxu s najnižším menom: ako správca, kým nie sú pripravení
traja správcovia, potom ako pracovník. Keď žiadny Swarm ponúknutý nie je, jeden
založí box s najnižším menom. Boxy, ktoré si každý založili vlastný Swarm skôr,
než dostali ponuku toho druhého, skončia v jednom: box sám vo Swarme bez služieb
ho opustí a pripojí sa k väčšiemu Swarmu, pri rovnakej veľkosti k Swarmu boxu s
najnižším menom. Swarm s druhým boxom alebo so službou box takto nikdy neopustí.
Správcovia tiež odstránia nepoužívaný záznam, ktorý po sebe nechá box, keď sa
jeho pripojenie zastaví v polovici, takže sa nikdy nezapočíta do kvóra
správcov. Keď zostanú menej ako traja správcovia, ich vedúci povýši pracovníka
s najnižším menom, ktorého box ponúkol svoj uzol, aby mal Swarm znova troch.
Správca, ktorý je len vypnutý, sa stále počíta.

`nix/tests/swarm-hivemind.nix` spustí tri boxy, ktoré sa spárujú cez hivemind
a samy zostavia jeden Swarm s tromi správcami. Potom na všetkých troch beží
služba a jeden box sa vypne, kým Swarm presunie jeho úlohu na zapnutý box.
Táto služba nemá žiadne dáta. Služba, ktorá ich má, ich môže mať na [zväzku s
kópiami na viacerých boxoch](docker-volumes.md).

[Úloha](../manual/jobs) je služba, ktorá raz prebehne na jednom boxe. lososd ju
spustí, prečíta jej výstup a odstráni ju.

### Štítky, vyprázdnenie a okno výpočtov

Ponuka boxu tiež menuje jeho uzol Swarmu a tri štítky: `losos.box` (jeho
meno), `losos.kvm` (či jeho kontajnery štartujú v hosťovi KVM) a
`losos.sharing` (či zdieľa svoje úložisko). Uzol môže meniť len správca, takže
každý správca nastaví štítky každého boxu podľa jeho ponuky a stack môže
umiestniť službu podmienkou ako `node.labels.losos.sharing == true`. Ponuka
boxu platí len pre uzol, ktorého vlastný Docker má meno toho boxu, takže
žiadny box nemôže vyprázdniť ani preznačiť iný. Všetky ostatné štítky
zostávajú, ako sú.

Skôr než sa box vypne, pri nočnom reštarte alebo vymazaní, sa vyprázdni.
Jednotka `losos-swarm-drain` pri vypínaní čaká: požiada lososd, aby označil
ponuku boxu ako vyprázdňovanú, správca nastaví uzol na `drain` a Swarm
presunie jeho úlohy na iné boxy. Keď na boxe už nebeží žiadna úloha, lososd to
oznámi a vypínanie pokračuje, najneskôr po dvoch minútach. Keď je box späť,
jeho ponuka znova žiada `active`.

Na bráne edge so zapnutou sieťou mesh drží `losos-mesh-window` okno výpočtov,
ktoré každý box nastavil: každú minútu prečíta okná, ktoré boxy poslali, a
uzol každého boxu označí `losos.window=open` v jeho okne, kým vlastník zdieľa
výpočty a je preč, inak `losos.window=closed`. Práca, ktorá smie bežať len v
okne, sa umiestňuje podmienkou `node.labels.losos.window == open` a Swarm ju
zastaví, keď sa štítok zmení na `closed`. Služba platená 24 hodín denne,
napríklad prenajatý stroj, takú podmienku nemá a beží ďalej. Okno sa číta v
časovom pásme boxu a okno, ktoré sa nedá prečítať, znamená `closed`. Brána
nájde uzol boxu podľa štítku démona `losos.node`, ktorý `docker-mesh` nastaví
na meno uzla boxu v sieti mesh. lososd ponechá každý štítok, ktorý sám
nenastavuje, takže box štítok od brány nikdy nezruší. Box v Swarme brány sa
nevyprázdňuje: môže to urobiť len správca, a tým je brána.

`nix/tests/swarm-hivemind.nix` overuje štítky a vyprázdnenie na svojich
troch boxoch.

### Zamknutý na disku

Manager Swarmu má na disku celý Swarm: každú službu, každé tajomstvo aj
autoritu, ktorá podpisuje certifikáty uzlov. Swarm siete mesh používa autolock
Dockera, takže táto kópia je zašifrovaná a démon, ktorý sa znova spustí,
ostane `locked`, kým nedostane kľúč.

Kľúč vytvorí Docker. lososd zapne autolock v každom Swarme, ktorý tento box
spravuje, a kľúč zapečatí ako prihlasovací údaj `swarm-unlock-key`
([Prihlasovacie údaje](../reference/credentials.md)), do TPM, ak ho box má. Po
reštarte, páde alebo aktualizácii ho démonovi dá do niekoľkých sekúnd. Ak sa
kľúč nedá zapečatiť, autolock sa zase vypne, takže Swarm nikdy nie je zamknutý
kľúčom, ktorý nie je nikde uložený. Všetci manageri Swarmu majú jeden spoločný
kľúč a každý si zapečatí svoju kópiu. Worker kópiu Swarmu nemá, takže nemá čo
zamykať. Brána, ktorá spravuje Swarm, robí to isté bez lososd, v
`losos-mesh-swarm`.

Povýšený worker sa stane managerom, až keď sa ostatní dostanú na jeho port 2377.
Ak sa nedostanú, Docker svoj Swarm zastaví a zamknutý sa sám znova nespustí.
lososd preto démona reštartuje, kým sa box nepripojí. Najprv to skúsi hneď
znova, potom čaká vždy dlhšie, najviac desať minút.

Ak sa kľúč stratí, napríklad preto, že niekto vymazal TPM, kópiu tohto boxu už
nič neotvorí. To isté platí, ak pri prvom zamknutí Swarmu vypadne prúd v
chvíli, keď Docker kľúč už vytvoril a lososd ho ešte nezapečatil. Keď
spárovaný box ponúka Swarm, box svoju zamknutú kópiu zahodí a pripojí sa znova
ako nový uzol. Box, ktorý je sám, ostane zamknutý a **Nastavenia → Mesh →
Docker Swarm** to ukáže. Nový Swarm vytvoríte tak, že prepínač zdieľania
vypnete, použijete zmeny a znova ho zapnete; služby toho starého sú preč. Aj pri
bráne v tomto stave musí nový Swarm vytvoriť jej prevádzkovateľ.

Swarmy z jedného boxu, v ktorých bežia aplikácie a služby z obchodu
([Stacky](#stacky)), takto zamknuté nie sú. Sú na zašifrovanom zväzku boxu ako
všetko ostatné.

`nix/tests/swarm-lock.nix` overuje, že kľúč nie je v žiadnom súbore na disku,
že démon bez lososd ostane zamknutý a že Swarm aj jeho služba sa vrátia po
reštarte démona, po páde aj po reštarte boxu.

## Obmedzenia

Každý používateľ démona má od štartu používateľského správcu systemd a Docker
si od neho pre každý kontajner pýta scope (ovládač cgroup `systemd`). Scope
nastavuje vlastné limity pamäte, CPU a procesov kontajnera, takže
`docker service create --limit-memory 64m --limit-cpu 0.25 --limit-pids 40`
ich uplatní na každú úlohu: úloha, ktorá prekročí pamäť, sa ukončí, a úloha,
ktorá sa pokúsi použiť celé jadro, dostane štvrtinu. Kontajner bez limitov
môže použiť všetko, čo box má. Limity `cpuset` (viazanie na jadrá) nie sú
dostupné.

Používateľský správca beží pod rovnakými pravidlami pre zariadenia a v
rovnakom sandboxe ako démon. Keď je démon zabitý, skončia s ním aj jeho
kontajnery.

`nix/tests/docker-limits.nix` spúšťa úlohy Swarmu, ktoré sa snažia prekročiť
každý limit.
