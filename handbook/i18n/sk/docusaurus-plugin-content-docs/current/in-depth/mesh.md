---
title: Mesh
sidebar_position: 3
mdx:
  format: md
---

# Mesh

![Panel Mesh na zariadení bez dostupného edge gateway.](@site/docs/img/mesh-none-sk.png)

Zariadenie môže požičať voľný disk a CPU iným zariadeniam losos. Pripojenie je predvolene
vypnuté. Panel Mesh má dva prepínače: pripojiť sa k sieti mesh a zdieľať výpočtový
výkon. Tretí prepínač, zdieľanie disku tohto zariadenia, je na paneli
[Trh](/in-depth/market.md), pretože požičať disk a dostať zaň zaplatené je jedno
rozhodnutie. Prepínač funguje bez ohľadu na to, či edge tomuto zariadeniu trh
ponúka.

Na zariadení pripojenom k [edge gateway](/in-depth/edge-web-ui.md) sú tieto
prepínače na edge gateway, jeden pre všetky jeho zariadenia. Panel Mesh potom
ukazuje tri kroky: pripojené k edge gateway, pripojiť do meshu a požičiavať
zariadenie, kým spíte. Krok, ktorý je na rade, má tlačidlo, ktoré otvorí jeho
prepínač na edge gateway. Zvyšok panela je pod **Podrobnosti**.

## Sieť Docker Swarm {#docker-swarm-mesh}

Každé zariadenie prevádzkuje rootless Docker pre každý účet (`notshared`,
`shared`, `kindashared`) a používa **Docker Swarm** ako svoju jedinú sieť mesh
a vrstvu orchestrácie kontajnerov; nahrádza Kubernetes, k3s, rke2, kubectl,
Helm a KubeVirt. Vlastné aplikácie zariadenia bežia na lokálnych rootless
daemonoch; mesh je vrstva Swarmu, ku ktorej sa zariadenia pripájajú, aby
zdieľali úložisko a výpočtový výkon.

Docker Swarm prináša infraštruktúru mesh siete sám, bez samostatnej riadiacej
vrstvy Kubernetes:

|                     | Sieť Docker Swarm                                          |
| ------------------- | ---------------------------------------------------------- |
| Smerovanie          | vstavaná routing mesh na vstupnej prekryvnej sieti         |
| Objavovanie a vyvažovanie | vstavaný load balancer a interné DNS vyhľadávanie služieb |
| Prenos              | šifrovaná pripojiteľná prekryvná sieť `losos-mesh`         |
| Úložisko            | zväzky ovládača `losos` s kópiami na spárovaných zariadeniach |
| Porty               | 2377/tcp (správca), 7946/tcp+udp (gossip), 4790/udp (prekryvné siete), 4790/tcp (verejný kľúč) |

:::warning[Držte vlastné služby mimo siete mesh]
Vaše vlastné aplikácie bežia na vlastných rootless daemonoch Docker zariadenia,
nie v sieti mesh. Zariadenie sa každú noc o 00:07 reštartuje a výpadok siete
mesh nesmie nikdy odstaviť vaše vlastné služby. Držte ich oddelene.
:::

Zariadenie je v Swarme, kým zdieľa, a nikto ho nespúšťa ani sa k nemu
nepripája ručne. **Zdieľať s bránami tejto siete** na paneli Mesh ho zaradí do
Swarmu brány v jeho sieti alebo do Swarmu, ktorý si spárované zariadenia
spravujú samy ([Prepínač zdieľania](docker.md#sharing-switch)). Zariadenie v
mesh vzdialenejšieho edge si stiahne join token pracovníka z registra toho edge
a pripojí sa k správcovi na `losos.cluster.serverAddr` cez `losos-mesh-join`.

## Zdieľanie výpočtového výkonu {#sharing-compute}

Zariadenie prijíma prácu z mesh iba vtedy, keď platí oboje:

1. Aktuálny čas je vnútri okna, ktoré ste nastavili
   (`losos.cluster.computeWindow`).
2. Zariadenie je nečinné (`losos.cluster.idleLoadThreshold`).

Nečinnosť môže okno zavrieť skôr. Mimo okna ho otvoriť nemôže.

:::note[Neznáme sa počíta ako zaneprázdnené]
Všetko neznáme sa počíta ako zaneprázdnené: chýbajúce hlásenie o nečinnosti,
zastarané hlásenie alebo edge, ktorý sa práve reštartoval. Edge vyhodnocuje
okno v časovom pásme zariadenia.
:::

## Hľadanie edge gateway {#finding-the-edge}

Zdieľanie cez edge potrebuje edge v dosahu. Sieť Docker Swarm v LAN funguje aj
bez neho (pozri vyššie), ale zariadenie bez edge v dosahu nemôže použiť
registrátor edge ani trh, nech sú jeho prepínače nastavené akokoľvek, preto
`lososd` každých 20 sekúnd nejaký hľadá:

- **v lokálnej sieti**, cez DNS-SD, bez akejkoľvek konfigurácie. Edge so
  `losos.edgeGateway.lan.advertise = true` publikuje `_losos-edge._tcp` cez mDNS so
  záznamom `url=`, ktorý uvádza jeho API registrátora, a zariadenie ho nájde
  cez systemd-resolved. Toto je predvolené.
- **na adrese, ktorú nastavíte**, `losos.edgeGateway.registrarUrl`, iba ako
  voliteľná náhrada, keď edge nie je v tej LAN. Predvolene nie je nastavená;
  žiadny predvolený hostiteľ nie je. Zariadenie ho skúša bez ohľadu na to, či
  je tunel zapnutý.

Kandidát sa počíta, až keď odpovie jeho `/health`. Naraz ich môže byť v dosahu
viac, napríklad firemný edge v LAN a verejný cez internet. `GET /api/edge` ich
vypíše všetky, LAN ako prvé, a panel Mesh ich ukazuje ako zoznam: pripojená
okrajová brána navrchu so začiarknutím, potom **Dostupné v tejto sieti** pre
ostatné, alebo "Hľadajú sa okrajové brány…" spolu s tým, kedy naposledy hľadal.
Zoznam sa mení, keď brány pribúdajú alebo miznú. Zariadenie môže používať aj
bránu, ktorú iba našlo. Tlačidlo **Pripojiť** v jej riadku ho k nej pripojí a
odvtedy voľby zariadenia nastavuje brána. Zdieľanie je povolené, kým
odpovedá ktorýkoľvek z nich. Zväčšenie vlastného disku zariadenia nepotrebuje
edge vôbec a Swarm v LAN tiež nie. Edge je stále potrebný na internetový tunel
a zdieľanie cez edge. V LAN bez internetu je týmto edge jeden stále zapnutý
počítač s modulom edge, pozri [Edge gateway, edge v tej istej
LAN](/in-depth/master-proxy.md#edge-on-the-same-lan).

![Panel Mesh, ktorý hľadá okrajové brány.](@site/docs/img/mesh-searching-sk.png)

![Panel Mesh so zoznamom pripojenej okrajovej brány a ďalších dostupných v tejto sieti.](@site/docs/img/mesh-list-sk.png)

Keď žiadny edge neodpovedá, zariadenie môže stále zdieľať s vlastnou sieťou,
kde Swarm spravujú spárované zariadenia. Iba `losos.sharingMyStorage` dostane
odpoveď 409 s dôvodom a ten prepínač je sivý s tou istou vetou. Vypnúť
zdieľanie sa dá vždy a počas výpadku môže zariadenie zmeniť čokoľvek iné. Vaše
vlastné súbory a aplikácie od edge nikdy nezávisia.

Zariadenie, ktoré zdieľa úložisko a potom desať minút nenájde žiadny edge,
samo vypne zdieľanie, rovnako ako by to urobil jeho prepínač, a panel Mesh
ukáže **Zdieľanie pozastavené**. Keď edge minútu odpovedá, zariadenie
zdieľanie znova zapne. Vráti iba vlastné pozastavenie: ak medzitým
zdieľanie zapnete alebo vypnete, platí vaša voľba. `losos.edgeGateway.pauseSharingAfter`
nastavuje čakanie v sekundách a `0` pozastavenie vypína.

Na zdieľanie a na obchodovanie zariadenie kontroluje rôzne veci. Na zdieľanie
stačí ktorýkoľvek edge, ktorý odpovedá. Obchodovať na markete sa dá iba cez **oficiálny**
edge, bránu, ktorá prejde overením zariadenia: pas podpísaný jej vlastníkom,
TPM, ktorý ukazuje, že nezmenený naštartoval zverejnený obraz brány LosOS, a
adresy poplatkov LosOS. Zariadenie to kontroluje pri každom skenovaní. Riadok
každého edge má vedľa mena značku, fajku pre overenú bránu a varovanie pre
akýkoľvek iný edge. Tooltip varovania vypíše, čo tento edge pre toto zariadenie
urobiť nemôže: nakupovať na markete a predávať voľné úložisko a výpočtový výkon
tohto zariadenia. Vlastný edge firmy má varovanie a nie je to chyba. Pozri
[Edge gateway, oficiálne edge](/in-depth/master-proxy.md#official-edges).

:::note[Vyskúšajte to na virtuálnych strojoch]
`nix/demo/edge-lan/run.ts` nabootuje dve zariadenia a jeden edge v jednej
virtuálnej sieti a otestuje presne toto v poradí overovacieho kontrolného
zoznamu (`nix/demo/edge-lan/CHECKLIST.md`). Najprv bez edge kdekoľvek: nič sa
nenašlo, zdieľanie odmietnuté, lokálne používanie funguje ďalej, reštart nič
nezmení. Potom so zapnutým edge: nájdený na oboch zariadeniach v rámci jedného
skenovania, povolené, edge preč, odmietnuté, späť. `bun
nix/demo/edge-lan/record-driver.ts` nahrá ten istý priebeh z admin UI
zariadení.
:::

## Zdieľanie úložiska {#sharing-storage}

Prispené úložisko je v domovskom adresári používateľa `shared` pod politikou
fscrypt. Kľúč je zapečatený v TPM. Keď je zdieľanie vypnuté, kľúč nie je
načítaný a adresár sa nedá čítať, ani pre roota na bežiacom zariadení. LUKS
chráni zariadenie, keď je vypnuté; fscrypt chráni tento adresár, keď je
zapnutý.

Prispené súbory sú oddelené menným priestorom podľa stroja.

Úložisko predané na trhu je zväzok Dockera na zariadení samotného predajcu.
Vytvorí ho [ovládač zväzkov `losos`](/in-depth/docker-volumes.md) a má kúpenú
veľkosť. Leží v `/var/lib/losos-hivemind/volumes`, nie v domovskom adresári
`shared`, takže vypnutie zdieľania ho nezamkne. Ten istý ovládač vie na
požiadanie držať zväzok služby vo viacerých kópiách na spárovaných
zariadeniach. Disk zariadenia je šifrovaný, no kľúč je na tom istom zariadení,
takže požičiavateľ dokáže čítať, čo je tam uložené. Zálohy kupujúceho na takom
zväzku sa preto najprv zašifrujú na zariadení kupujúceho, nástrojom restic a
kódom obnovy kupujúceho ([Trh](/in-depth/market.md)).

## Predaj {#selling}

Úložisko aj výpočtový výkon sa dajú predávať aj iným zariadeniam cez voliteľný
trh, v bočnom paneli pod Mesh, Trh. Kupujúci platia v USDC, alebo v
bitcoinoch, Monere či Zcashi, ak ich edge prijíma. Zariadenie ukáže trh, len
keď je v dosahu oficiálny edge LosOS. Pozri [Trh](/in-depth/market.md).

## Perzistencia {#persistence}

Docker Swarm drží svoj stav uzla v stavovom adresári démona pod
`/var/lib/losos-docker/notshared` a join token pracovníka je v
`/var/secrets/losos-mesh-token`. `/var` je v zozname perzistencie, takže
zariadenie zostane členom Swarmu aj po reštarte; bez neho by zariadenie po
ďalšom reštarte už členom nebolo.
