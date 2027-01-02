---
title: Federácia edge
sidebar_position: 6
mdx:
  format: md
---

# Federácia edge

Edge si môže pri svojich zariadeniach prevádzkovať ktokoľvek ([Edge gateway, Edge
v tej istej LAN](/in-depth/master-proxy.md#edge-on-the-same-lan)). Táto stránka opisuje,
ako sa taký **lokálny edge** pripojí k **oficiálnym edge**, aby bolo zariadenie za ním
dosiahnuteľné odkiaľkoľvek, ako si zariadenie vyberá, ktorý edge použije, a ako sa
lokálny edge dodáva bez druhého inštalačného ISO.

## Štruktúra {#the-shape}

Hub a spoke. Oficiálny edge je **hub**. Edge, ktorý prevádzkuje používateľ, je
**spoke**: ponechá si všetko, čo má dnes (registrar, koncový bod tunela,
ohlasovanie v LAN, voliteľne riadiacu rovinu mesh), a pridá jeden **uplink**
k hubu. Dve lokality, každá za vlastným spoke, sa navzájom dosiahnu cez hub;
zariadenie sa nikdy nepripája priamo k spoke inej lokality.

![Lokalita A: zariadenie sa cez QUIC pripája k spoke A a ohlasuje sa mu; spoke A sa cez QUIC uplink pripája k hubu na internete a odovzdáva mu zariadenie cez POST /relay; lokalita B je nastavená rovnako. Každý spoke prevádzkuje Traefik v LAN; hub prevádzkuje Traefik s verejným TLS, ktorý smeruje podľa Host(<box>.<zone>).](/img/diagrams/edge-federation-sk.svg)

Tri roviny, z ktorých sa federujú iba dve:

| Rovina  | Čo                                               | Federovaná?                                                                |
| ------- | ------------------------------------------------ | -------------------------------------------------------------------------- |
| control | API registrara: register, heartbeat, join, market | spoke preposiela svoje zariadenia hubu (`POST /relay`); market nie        |
| data    | tunely QUIC + Traefik                            | o jeden skok viac: hub → spoke → zariadenie                                |
| mesh    | Docker Swarm + Hivemind                          | **nie**: každý edge je vlastný Swarm mesh, pozri „Čo zostáva lokálne“      |

## Tri úrovne {#three-tiers}

Každé spojenie, ktoré drží edge alebo zariadenie, má úroveň a zariadenie,
brána aj hub ju hlásia:

| Úroveň      | Spojenie                                                   | Klaster                      |
| ----------- | ---------------------------------------------------------- | ---------------------------- |
| primárne    | edge s edge: uplink brány k oficiálnemu edge               | **hlavný klaster**           |
| sekundárne  | zariadenie s lokálnou bránou vlastného klastra             | **sekundárny klaster**       |
| terciárne   | zariadenie priamo s oficiálnym edge                        | žiadny: záloha               |

Zariadenie samo nikdy nedrží primárne spojenie. Vlastné spojenie vidí ako
`path.tier` v `GET /api/edge` a na stránke Mesh, brána ukazuje svoj hub a
klastre na svojej stránke na správu a hub si brány hlavného klastra, každú na
primárnom spojení, vedie v `main-cluster.json` vedľa registra (stránka na
správu brány vypíše tie z vlastnej lokality v časti **Hlavný klaster**).

### Sekundárne klastre {#secondary-clusters}

Jedna brána v sieti môže vypadnúť. **Sekundárny klaster** tvorí jedna alebo
viac brán v tej istej sieti, ktoré obsluhujú tie isté zariadenia, takže
zariadenie zostane dostupné, aj keď jedna z nich prestane odpovedať. Je to
stav za behu, vytvorený na stránkach na správu brán: **Založiť klaster** na
prvej bráne, ktorá potom ukáže názov klastra, jeho tajomstvo a svoju adresu;
**Pridať sa ku klastru** na každej ďalšej bráne, s týmito tromi údajmi.
Stránka volá `PUT /manage/api/gateway/cluster` (samotný názov klaster založí;
názov, tajomstvo a adresa iného člena sa k nemu pridajú) a **Opustiť** volá
`DELETE` na tej istej ceste.

Súbor klastra (`losos.edgeGateway.secondary.file`, predvolene
`/var/lib/losos-edge/cluster.json`, režim 0600) obsahuje názov, meno tejto
brány v klastri, spoločné tajomstvo a brány, cez ktoré sa pripojila.
Registrar ho číta pri každom prechode, takže založenie, pridanie ani
opustenie nepotrebujú reštart. Členovia sa synchronizujú
každý `losos.edgeGateway.secondary.interval` cez `POST /cluster/secondary/sync`,
každá správa je podpísaná HMAC tajomstva: každý člen dostane zoznam zariadení,
ktoré zapísali ostatní, takže token zariadenia platí na všetkých, a čas
posledného heartbeatu každého zariadenia u každého člena. Zariadenie
preposiela hubu len člen s jeho najnovším heartbeatom, takže trasu zariadenia
na hube nastavuje vždy len jeden člen. `GET /manage/api/gateway` vypíše
členov, ktorí odpovedajú.

`GET /cluster/secondary` je to, čo zariadenie číta z každého edge, ktorý
nájde: rolu edge, úroveň spojení, ktoré obsluhuje, jeho klaster a meno
člena, členov, ktorí odpovedajú, a na oficiálnom edge jeho oficiálny
klaster a partnerov. Brána bez súboru klastra sa počíta ako vlastný klaster
pomenovaný podľa svojho hostiteľa.

### Oficiálne klastre a rozkladanie záťaže {#official-clusters-and-load-balancing}

Oficiálne edge za jedným rozkladačom záťaže tvoria **oficiálny klaster**.
Každý ho pomenuje a vypíše oficiálne edge, ktoré môžu zariadenia použiť:

```nix
losos.edgeGateway.official = {
  cluster = "eu";
  peers = [
    { cluster = "eu"; url = "https://eu-1.losos.cfd"; tunnel = "eu-1.losos.cfd:2333"; }
    { cluster = "eu"; url = "https://eu-2.losos.cfd"; tunnel = "eu-2.losos.cfd:2333"; }
  ];
};
```

Zariadenie pridá vypísaných partnerov, ktorí odpovedajú, k edge, ktoré
našlo. Na terciárnom spojení zostane na oficiálnom edge, ktorý používa,
kým odpovedá. Inak si vezme ten, ktorému rendezvous hash jeho id
zariadenia dá najväčšiu váhu. Zariadenia sa tak rovnomerne rozložia po
klastri a presunú sa len zariadenia edge, ktorý prestal odpovedať.

### Zákazy {#bans}

Zákaz menuje jednotlivé edge, celé oficiálne klastre alebo oboje:

```json
{ "edges": ["https://eu-1.losos.cfd"], "clusters": ["us"] }
```

Zariadenie ho číta z `losos.edgeGateway.bansFile` pri každom skenovaní a edge z
`losos.edgeGateway.registrar.bansFile` pri každom prechode uplinku. Chýbajúci alebo
nečitateľný súbor nezakazuje nič. Zakázaný edge sa nikdy nevyberie.
Zariadenie na ňom sa samo presunie na iný edge tej istej úrovne a
`GET /api/edge` menuje edge, ktorý opustilo, ako `leftBanned`. Brána, ktorej
hub alebo oficiálny klaster hubu je zakázaný, prepíše svoj uplink na
oficiálneho partnera mimo zákazu a zahodí pripnutý kľúč starého hubu.

### Vlastné domény držia zariadenie {#custom-domains-hold-a-box}

Zariadenie so živou vlastnou doménou zostane na edge, ktorý doménu
obsluhuje. Skúša sa k nemu pripájať ďalej, aj keď neodpovedá, a neprejde na
inú bránu ani úroveň, pretože presun by doménu pokazil. `GET /api/edge`
ukazuje edge ako `held` a presun zariadenia do iného klastra
(`POST /api/edge/cluster`) odpovie 409 s `heldByDomain`. Jedinou výnimkou je zákaz:
zákaz drženého edge alebo jeho oficiálneho klastra presunie zariadenie ako
každé iné a zariadenie potom drží nový edge. Edge, ktorý zariadenie vyplo pre
zásah doň, sa počíta ako zakázaný.

## Strana hubu: tenant, ktorý smie preposielať {#hub-side-a-tenant-that-may-relay}

Spoke je bežný tenant hubu s jedným atribútom navyše, so zónou, pod ktorou
smie preposielať:

```nix
# on the hub (an official edge)
losos.edgeGateway.tenants.acme = {
  hostname = "acme.losos.cfd";           # the spoke's own name, as any tenant
  tokenFile = "/var/secrets/tenant-acme";
  relayZone = "acme.losos.cfd";          # it may relay <label>.acme.losos.cfd
};
```

Spoke v pravidelných intervaloch posiela `POST /relay {appliance_id: "acme",
token, tenants: [{id, hostname}, …]}`, overený presne ako `/register`
(rovnaký token, rovnaká kontrola v konštantnom čase, rovnaký limit veľkosti
tela). Hub prijme preposielané zariadenie iba vtedy, ak je jeho id DNS label a jeho
hostname je **presne jeden label pod zónou** (`mattbox.acme.losos.cfd`), a
množinu preposielaných zariadení drží zhodnú s posledným zoznamom, ktorý dostal:
zariadenie, ktoré spoke prestane uvádzať, sa pri ďalšom reconcile odstráni, a
spoke, ktorý prestane posielať, po uplynutí heartbeat TTL príde o všetky svoje
zariadenia ako ktorýkoľvek tenant. Preposielané záznamy sú v registri hubu
uložené ako `<spoke>.<box>` s `via: <spoke>`, dostanú port z toho istého
rozsahu tunela, router Traefiku `Host(<hostname>)` a službu tunela, ktorej
token je token **spoke**: overenou stranou je spoke, hub nikdy nedrží token
zariadenia. Zónu určuje prevádzkovateľ hubu, labely v nej volí spoke; čokoľvek
iné sa odmietne pre každé zariadenie zvlášť a spoke to zaloguje.

:::note[Prečo sa zariadenia neregistrujú na hube]
Prečo nenechať zariadenia spoke registrovať sa na hube priamo? Pretože potom
by prevádzkovateľ hubu musel evidovať každé zariadenie každej lokality. S
lokálnou bránou stačí na oficiálnom edge jeden riadok tenanta na lokalitu.
:::

## Strana spoke: uplink {#spoke-side-the-uplink}

```nix
# on the local edge
losos.edge = {
  enable = true;
  lan.advertise = true;                     # boxes find it by DNS-SD
  lan.openEnrolment = true;                 # boxes on the LAN enrol themselves
  uplink = {
    enable = true;
    registrarUrl = "https://register.losos.cfd";   # the hub's API
    tunnelEndpoint = "edge.losos.cfd:2333";        # the hub's tunnel port
    id = "acme";                                   # the tenant row above
    tokenFile = "/var/secrets/losos-uplink-token";
  };
};
```

Reconciler registrara, keď určí vlastné trasy pre Traefik a zapíše súbor
pre tunel, prepošle hubu svojich **živých** tenantov (registrovaných, na whiteliste
alebo zapísaných, posielajúcich heartbeat) a vygeneruje
`/etc/losos-tunnel/uplink.json`: súbor *klienta* tunela s jednou službou
na každé preposielané zariadenie, `local = 127.0.0.1:<port toho boxu na tomto
spoke>`, token = token uplinku. Jednotka `losos-tunnel-uplink` naň spúšťa
ten istý klient, aký beží na zariadení (štartuje ju path unit v okamihu, keď
súbor vznikne), a keď sa súbor zmení, pripojí sa nanovo. Certifikát tunela
hubu sa pripne pri prvom kontakte (`GET /tunnel-pin`, zapíše ho do
`uplink.pinFile` sám registrar), tak ako zariadenie pripína certifikát
svojho edge. Požiadavka na
`https://mattbox.acme.losos.cfd/` teda príde na hub, ktorý ju podľa názvu v
TLS hello nasmeruje do služby tunela hubu `acme.mattbox`. Prejde uplinkom na
lokálny port spoke pre `mattbox`, prejde tunelom zariadenia a TLS ukončí až
zariadenie vlastným certifikátom pre tento názov
([passthrough](master-proxy.md#the-edge-cannot-read-the-traffic)); hub ani
spoke ju čítať nemôžu. Kým zariadenie taký certifikát nemá, TLS ukončuje hub
a požiadavka ide ďalej ako obyčajné HTTP. Dva tunely, jeden názov, žiadna
zmena na zariadení.

**Otvorený zápis** (open enrolment) umožňuje použiť bežné zariadenie s bránou, pre
ktorú nikto nepripravil tokeny: s `lan.openEnrolment` sa neznáme id
zariadenia, ktoré zavolá `/register`, zapíše systémom trust-on-first-use.
Jeho token a hostname sa uložia pod `/var/lib/losos-registrar/enrolled/` a
každá ďalšia požiadavka pre toto id sa s nimi musí zhodovať. Udeľuje iba
členstvo v proxy (nikdy `cluster` ani `market`), na edge, ktorý sa neohlasuje
v LAN, sa odmietne (VPS ho nesmie nastaviť nikdy) a ohlasovanie to uvádza
(`enrol=open`). `losos-registrar enrol list|forget --dir
/var/lib/losos-registrar/enrolled` (na bráne časť **Zaregistrované pri
prvom kontakte** na jej stránke na správu) zobrazí a odstráni zapísané zariadenia; zariadenie, ktoré stále
posiela heartbeat, sa znova zapíše s tokenom, ktorý drží, takže `forget`
použite pre zariadenie, ktoré túto bránu už nepoužíva. Hub ponecháva zatvorený
zápis.

Hostname patrí jednému zariadeniu. Zariadenie sa nemôže zapísať pod meno,
ktoré uvádza whitelist alebo ktoré drží iné zariadenie, ani sa naň
premenovať (409), a meno, ktoré si stále nárokujú dve zariadenia, sa
nesmeruje k žiadnemu, takže žiadne zariadenie v LAN nemôže prevziať
prevádzku iného.

## Zariadenie: ktorý edge a keď žiadny {#the-box-which-edge-and-when-none}

`lososd` už nájde každý edge v dosahu (v LAN cez DNS-SD, nakonfigurovaný
oficiálny podľa URL) a odmietne zapnúť zdieľanie, keď nie je žiadny. Jednu
cestu vyberie podľa tohto pravidla:

1. **najprv sa vyradia zakázané edge** ([Zákazy](#bans));
2. **edge vlastnej domény**, kým ju zariadenie má a edge nie je zakázaný
   ([Vlastné domény držia zariadenie](#custom-domains-hold-a-box));
3. **brána vlastného sekundárneho klastra** (sekundárne): tá, ktorá sa
   používa, kým odpovedá, inak prvá podľa mena člena. Zariadenie, ktoré
   ešte nie je v žiadnom klastri, sa pridá ku klastru v dosahu s najviac
   bránami (pri zhode podľa názvu) a ponechá si ho, takže medzi klastrami sa
   presunie, len keď to vlastník zvolí na stránke Mesh
   (`POST /api/edge/cluster`). Brána, ktorá nemenuje žiadny klaster, sa použije, ale
   nikdy sa neuloží;
4. **oficiálny edge** (terciárne), podľa
   [rozkladania záťaže](#official-clusters-and-load-balancing), alebo
   nakonfigurovaný edge (`losos.edgeGateway.registrarUrl` a
   `losos.edgeGateway.tunnelEndpoint`), keď žiadny nie je preukázane
   oficiálny;
5. **žiadny**: každá funkcia závislá od edge je vypnutá: lososd zastaví
   jednotky tunela a announce a odmietne zapnúť zdieľanie a relay marketu
   odmieta požiadavky.

`GET /api/edge` nesie voľbu ako `path` (`{name, url, tunnel, source,
tier}`, s `cluster` a `member` na sekundárnom spojení a `officialCluster` na
terciárnom, alebo `null`) vedľa koncového bodu `tunnel` každého edge,
klastrov v dosahu a vlastného `cluster` zariadenia. So zapnutým
`losos.edgeGateway.tunnel.enable`, alebo keď správca pripojil zariadenie k edge
gateway, ktorý používa, zapíše `lososd` cestu do `/run/losos/edge-path.env`
(`LOSOS_EDGE_PATH_URL`, `_TUNNEL`, `_SOURCE`, `_TIER`, `_CLUSTER`,
`_OFFICIAL_CLUSTER`, `_TUNNEL_PIN`) a podľa nej riadi dve jednotky tunela:
zmena cesty reštartuje `losos-tunnel-client` a `losos-registrar-announce`,
presun do iného klastra reštartuje aj `losos-mesh-join` a členstvo v Docker Swarm mesi, žiadna cesta zapíše `/run/losos/edge-none` a
zastaví ich (obe jednotky majú `ConditionPathExists=!/run/losos/edge-none`,
takže ich nič nereštartuje, kým edge znova neodpovie). Oba súbory sú na `/run`:
až do prvého skenovania po štarte sa jednotky pripájajú k nakonfigurovanému
edge. Vlastný `ExecStartPre` klienta pripne certifikát tunela každého edge do
samostatného súboru: certifikát nakonfigurovaného edge v
`losos.edgeGateway.tunnelPinFile`, certifikát každého iného edge (brány v LAN
alebo oficiálneho partnera) pod
`/var/secrets/losos-edge-pins/<host>_<port>.pin`. Druhý edge sa preto nikdy
neoveruje podľa certifikátu prvého. Token zariadenia je rovnaký na každej
ceste. Hub ho má na whiteliste, brána si ho uloží pri prvom kontakte a
`lososd` ho vytvorí pri prvom štarte, keď súbor chýba. Rovnaké je aj jeho
verejné meno: `losos.edgeGateway.hostname` vlastníka musí byť jeden label pod
zónou lokality (`mattbox.acme.losos.cfd`), aby ho relay prijal, a je to
zároveň meno, na ktoré odpovedajú aplikácie zariadenia. Zariadenie, ktoré sa
vráti k oficiálnemu edge, si cez svoj priamy riadok tenanta ponechá rovnaké
meno. Relay marketu nepotrebuje žiadny ďalší prepínač: je podmienený odpoveďou
*oficiálneho* edge a keď žiadny nie je v dosahu, už hlási `available: false`.

`nix/tests/edge-federation.nix` spúšťa tri stroje (hub, brána, zariadenie) a
testuje presne toto: cesta cez LAN, zápis, uplink, návrat k oficiálnemu edge,
vypnuté, späť. `nix/tests/edge-clusters.nix` spúšťa dva oficiálne edge jedného
oficiálneho klastra, dve brány jedného sekundárneho klastra a zariadenie:
synchronizáciu klastra, primárne spojenia, prechod medzi bránami, terciárnu
zálohu, zákaz edge pre zariadenie aj pre bránu a držanie vlastnej domény.

## Čo zostáva lokálne {#what-stays-local}

- **Mesh.** Replikácia Hivemind a výpočty v mesh bežia v jednom Docker Swarm
  mesi na šifrovanej overlay sieti `losos-mesh` a tým meshom je edge, ku
  ktorému sa zariadenie pripojilo. Brána spravuje Swarm vlastnej lokality
  (`losos.edgeGateway.cluster.enable`, v obraze zapnuté) a tamojšie zariadenia
  [sa k nemu pripoja samy](docker.md#sharing-switch), keď zdieľajú so svojou
  sieťou. Hub nepremosťuje Swarm meshe dvoch
  lokalít a nič tu nepreposiela porty Swarmu 2377/7946 cez uplink. Spájanie
  naprieč lokalitami je ďalší krok s vlastným návrhom.
- **Market.** Obchodovanie zariadenie odmietne, pokiaľ nie je v dosahu *oficiálny*
  edge ([Oficiálne edge](/in-depth/master-proxy.md#official-edges)); spoke je
  oficiálny iba vtedy, ak sám prejde overením edge brány, a preposielané zariadenie nie je tenantom hubu, takže v jeho mene
  nemožno uskutočniť žiadne volanie `/market/*`. Relay sprístupňuje zariadenie
  cez HTTP a nič iné nerobí.
- **Pas.** Spoke nepreposiela `/passport` hubu; zariadenie si každý edge, ktorý
  dosiahne, overí samo, a to, ktoré používa market cez hub, dosiahne hub samo,
  cez vlastné internetové pripojenie.

## Vlastné domény za lokálnym edge {#custom-domains-behind-a-local-edge}

[Vlastné domény](/in-depth/master-proxy.md#custom-domains) fungujú aj pre zariadenie za
lokálnym edge, s jedným pravidlom. Doménu smeruje iba oficiálny edge. Lokálny
edge nikdy neobsluhuje zónu, nikdy nekontroluje záznam a nikdy nežiada Let's
Encrypt o certifikát. Prenáša prevádzku oficiálneho edge k zariadeniu tou
istou preposielanou službou, ktorá už prenáša vlastný hostname zariadenia.

Ťažká časť je dôvera. Lokálny edge je niečí stroj a jeho zoznam `/relay`
hovorí „moje zariadenie `mattbox`“. Keby to oficiálny edge prijal a smeroval
tam domény `mattbox`, ktokoľvek s bránou by mohol pomenovať svoje zariadenie
po cudzom, prevziať jeho doménu a získať pre ňu platný certifikát. Zariadenie
preto musí samo povedať, za ktorým lokálnym edge je, a lokálny edge to za
zariadenie povedať nemôže.

Zariadenie to robí pomocou **relay pass**:

1. Zariadenie sa pýta oficiálneho edge na prehľad svojich domén, ako to už robí
   každé dve minúty, cez vlastné internetové pripojenie a s vlastným tokenom.
   Odpoveď teraz obsahuje `relay_pass`, `v1.<hour>.<64 hex>`. Hex časť je
   HMAC-SHA256 nad id zariadenia a hodinou, pod kľúčom
   `/var/lib/losos-registrar/relay-pass.key`. Ten kľúč nikdy neopustí
   oficiálny edge a registrar ho vytvorí pri prvom štarte.
2. lososd zapíše pass do `/run/losos/relay-pass` (iba pre root) a vynechá ho
   z toho, čo dostane administrátorská stránka.
3. `losos-registrar announce` súbor načíta pri každom register a heartbeat a
   pošle pass tomu edge, ktorý zariadenie práve používa. Lokálny edge si ho drží v
   pamäti, a to iba vtedy, ak má správny formát.
4. Uplink lokálneho edge posiela pass každého zariadenia spolu so zariadením v
   `POST /relay`. Oficiálny edge ho overí. Platný pass naviaže zariadenie na tento
   lokálny edge.

Pass platí v hodine, v ktorej bol vydaný, a v dvoch nasledujúcich. Lokálny
edge, ktorý zariadenie opustilo, môže to, čo naposledy videl, prehrávať najviac
počas tejto doby, a nikdy nie cez novší pass z iného lokálneho edge, pretože
väzba sa presunie iba na pass, ktorý je aspoň rovnako nový. Lokálny edge môže
preposielať svoje zariadenia aj bez neho. Tie len nedostanú žiadne domény.

Okrem väzby musí byť zariadenie **v mesh**. Musí sa pripojiť ku clustru tohto
oficiálneho edge cez `/cluster/join`, čím sa pod jeho vlastným id zaznamená
jeho výpočtové okno. Zariadenie, ktoré má iba tunel, dostane svoj hostname a nič
viac. A ak je zariadenie zaregistrované aj priamo na oficiálnom edge, použije
sa priama cesta a lokálny edge nie.

### Tabuľka trás {#the-route-table}

Registrar si tabuľku vedie sám, rovnako ako svoj register. Nie je potrebná
žiadna databáza. Každý priechod reconcilera zistí, ktoré trasy majú
existovať, a podľa toho zostaví routery Traefiku. Keď sa tabuľka zmení,
registrar prepíše `/var/lib/losos-registrar/relay-routes.json` vedľa
`registry.json` a zaloguje každú trasu, ktorú pridá alebo odstráni:

```json
{
  "bindings": {
    "mattbox": { "spoke": "acme", "epoch": 493281 }
  },
  "routes": [
    { "domain": "cloud.example.org", "tenant": "mattbox", "spoke": "acme", "service": "acme.mattbox" }
  ]
}
```

`bindings` zaznamenáva, cez ktorý lokálny edge každé zariadenie poslalo svoj
pass a z ktorej hodiny ten pass je. Túto časť registrar načíta pri reštarte,
takže trasy znova existujú pri jeho prvom priechode a nečaká sa, kým každý
lokálny edge znova zavolá `/relay`. Väzba, ktorej pass vypršal, sa ignoruje.
`routes` je tabuľka, ktorú tieto väzby vytvorili, zapísaná na čítanie pre vás.
Registrar ju znova naplánuje z väzieb a nikdy ju nenačítava. Meno zariadenia v
zóne edge, `<label>.<zone>`, ide rovnakou cestou ako jeho domény, takže k nemu
sa dostane aj cieľ CNAME.

:::note[Kópia na bráne je len na čítanie]
Lokálny edge dostane svoje riadky späť v odpovedi na `/relay`. Brána ich
zapíše do `/var/lib/losos-registrar/hub-routes.json` a zaloguje každú zmenu.
Ten súbor vám iba hovorí, čo oficiálny edge smeruje na vašu bránu. Nič na
lokálnom edge sa podľa neho nesmeruje.
:::

### Zapnutie {#turning-it-on}

Na oficiálnom edge:

```nix
losos.edgeGateway.dns = {
  enable = true;                 # the zone and custom domains
  relayRoutes.enable = true;     # and the route table
};
```

Nič ďalšie pre to nebeží. Súbor tabuľky aj kľúč pre pass sú v stavovom
adresári registrara. Na lokálnom edge ani na zariadení sa nič nemení. Oba
používajú pass, keď na nich beží zostavenie s touto zmenou.

`edge/registrar/tests/domains.rs` prechádza celú cestu proti skutočným
registrarom. Zariadenie za bránou dostane svoju doménu, zariadenie mimo mesh nedostane nič
a tri podvrhnuté passy nedostanú nič. `nix/tests/edge-dns.nix` naštartuje
stroje s konfiguráciou NixOS. Kontroluje súbor s kľúčom, `/relay` s passom,
zápis väzby do `relay-routes.json` a to, že väzba po reštarte
registrara stále existuje.

## Dodanie: brána na vlastnom počítači {#delivery-the-gateway-on-a-machine-of-its-own}

Brána aj jej inštalátor bežia s 512 MB pamäte. Brána má jediný Docker, ten
pre mesh, kým zariadenie ich má viac, a pamäť, ktorú práve nič nepoužíva,
komprimuje (`modules/edge-memory.nix`). `nix/tests/edge-memory.nix` to
overuje s pripojeným zariadením, päťdesiatimi ľuďmi na jeho stránke a ôsmimi
veľkými sťahovaniami. Virtuálne stroje, modely AI, Tor a I2P potrebujú pamäť
navyše.

Tri podoby, jedna konfigurácia:

1. **Obraz VM**, `nix build .#losos-disk-edge-qcow2` (`nix run
   .#losos-disk-edge-qcow2-run` ho spustí v QEMU), priložený ku každému
   označenému vydaniu ako `losos-edge-gateway-<tag>.qcow2`. Je to
   `nixosConfigurations.edge-gateway`: modul edge s
   `losos.edgeGateway.appliance.enable` (`modules/edge-gateway.nix`), ktorý nastaví
   `lan.advertise` a `lan.openEnrolment`, uplink číta za behu z
   `/var/lib/losos-edge/uplink.json`, takže jeden obraz poslúži každej
   lokalite, a pri prvom štarte si vytvorí vlastný certifikát tunela. Tak
   ako zariadenie nemá shell: žiadne prihlásenie na konzolu, žiadne SSH,
   žiadne heslo pre root. Jeho obrazovka ukazuje adresu stránky na správu a
   kľúč, ktorým sa na nej prihlásite. Spustite ho na Proxmoxe, libvirt alebo
   VirtualBoxe so sieťovou kartou v LAN; zariadenia nainštalované zo
   štandardného ISO ho nájdu do minúty. Potom otvorte stránku na správu a v
   časti **Hub** zadajte riadok tenanta, ktorý vám dal prevádzkovateľ hubu:
   ID nájomcu, URL registrátora (napríklad `https://register.losos.cfd`),
   koncový bod tunela (`edge.losos.cfd:2333`) a token. **Zastaviť prenos**
   ho zruší. Stránka volá `PUT` a `DELETE /manage/api/gateway/uplink`.
2. **Inštalačné ISO**, `nix build .#losos-edge-iso`, priložené ku každému
   vydaniu ako `losos-edge-gateway-installer-<tag>.iso`. Tú istú bránu dá na
   počítač. Médium aj jeho obrazovky sú z inštalátora zariadenia, ale nesie
   hotový systém (`losos.installer.carriedSystem`, `nix/edge-installer/`),
   takže ho inštalácia len skopíruje a nepotrebuje sieť. Vymaže každý disk
   v počítači, a to po desaťsekundovom odpočte, ktorý zruší ktorýkoľvek
   kláves. Celý koreň brány je jeden šifrovaný zväzok cez tieto disky. Otvára
   ho čip TPM 2.0. Bez čipu je kľúč na zavádzacom oddiele, rovnako ako na
   zariadení. Brána sa sama neaktualizuje. Aktualizujete ju inštaláciou
   novšieho vydania, ktorá vymaže jej nastavenia aj zoznam zariadení.
3. **Existujúci stroj s NixOS**: importujte `nixosModules.edge` a buď
   nastavte `losos.edgeGateway.appliance.enable = true` (konfigurácia obrazu),
   alebo zapíšte voľby uvedené vyššie ručne, ako to robí demo s dvoma VM a
   `nix/tests/edge-lan.nix`.

Strana hubu pre oficiálne edge je jeden riadok tenanta na lokalitu. Hostiteľ
Vercel má tú istú trasu `/relay`, a preto môže spoke na demo *prijať*, ale
keďže na ňom nebeží tunel, dátová cesta ako predtým potrebuje VPS.
