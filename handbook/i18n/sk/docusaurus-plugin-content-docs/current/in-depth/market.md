---
title: Trh
sidebar_position: 4
mdx:
  format: md
---

# Trh

![Panel Trh, keď je v dosahu oficiálny edge.](@site/docs/img/market-open-sk.png)

Voliteľný trh, na ktorom jedno zariadenie predáva voľné úložisko alebo výpočtový
výkon a iný ho kupuje. Kupujúci platia v USDC na Solane, Base, Arbitrum
alebo OP. Edge každú
platbu drží, kým neskončí obdobie, za ktoré kupujúci zaplatil, vráti peniaze
kupujúcemu, keď zariadenie predajcu prestane dodávať, a ponecháva si 4 % na
pokrytie svojich prevádzkových nákladov. Edge sa dá nastaviť aj na príjem
bitcoinov, Monera a Zcashu, ktoré prídu predajcovi hneď, a preto sa nedajú
vrátiť.

Riadok **Trh** pod Mesh v bočnom paneli otvára panel na adrese
`/settings/market`. Zariadenie ukáže trh, len keď je v dosahu oficiálny edge
LosOS; inak panel povie, že trh na tomto zariadení nie je dostupný. Prepínač
zdieľania disku (`losos.sharingMyStorage`) je na tomto paneli a dá sa zapnúť
v oboch prípadoch, takže stránka Stroje funguje, len čo je zdieľanie zapnuté.
Trh je predvolene vypnutý, a to na troch úrovniach.

|                            | Predvolene | Prepínač                                      |
| -------------------------- | ---------- | --------------------------------------------- |
| Edge ho poskytuje          | vypnuté    | `losos.edgeGateway.market.enable`                    |
| Zariadenie môže obchodovať | vypnuté    | `losos.edgeGateway.tenants.<id>.market`              |
| Predajca môže ponúkať      | zatvorené  | predajca nastavil adresu pre výplaty v USDC alebo kľúč pre mince |

Zariadenie, ktoré nikdy neobchoduje, to neovplyvní. Trh je funkcia
`losos-registrar` na edge.

**Trh predáva to, čo už zdieľate, a nič iné.** Platí zariadeniu za úložisko
a výpočtový výkon, ktorými prispieva do mesh. Nie je to samostatný produkt.
Zariadenie môže ponúkať úložisko, len kým je jeho uzol zaradený do mesh, a výpočtový
výkon, len kým zároveň zdieľa výpočtový výkon (`losos.cluster.shareCompute`).
Prestaňte zdieľať a edge vaše ponuky okamžite prestane ponúkať. Znova ich
ponúkne, keď zdieľanie obnovíte, a už zaplatené objednávky to neovplyvní.

## Ako sa pohybujú peniaze {#how-the-money-moves}

Platby nikdy neprechádzajú cez zariadenie LosOS. Kupujúci platia jedným z
týchto spôsobov, podľa toho, čo edge dovolí:

- **USDC na Solane, Base, Arbitrum One alebo OP Mainnet.** Platba ide do
  escrow: do programu `losos-escrow` na Solane, do kontraktu `LososEscrow` na
  ostatných. Edge ju overí (adresu predajcu, sumu, potvrdenia) a drží ju
  tam, kým obdobie kupujúceho neskončí. Potom ju uvoľní predajcovi
  a pokladnici platformy, ktorá si berie 4 % poplatok. Alebo celú platbu
  vráti kupujúcemu: keď je adresa predajcu nesprávna alebo je to kontrakt,
  keď objednávka už bola zaplatená, keď jej jednotky prepadli, alebo keď sa
  kúpené nepodarilo včas pripraviť. Keď bolo zariadenie predajcu príliš dlho
  offline, platbu rozdelí: kupujúci dostane späť podiel, ktorý nebol
  dodaný, a predajca si ponechá zvyšok. Ak edge nič neurobí, kupujúci si
  môže vklad z escrow vziať späť 33 dní po objednaní. Pozri
  [Platba v USDC](#paying-with-usdc).

Na edge, ktorý nie je nastavený aj na priame platby, je to jediný spôsob
platby. Keď sú priame platby zapnuté, kupujúci vidia aj:

- **USDC na Solane, na edge bez programu escrow.** Priamy prevod, rozdelený
  medzi predajcu a pokladnicu v transakcii samotného kupujúceho.
- **Bitcoin, Monero a Zcash.** Priamo do vlastnej peňaženky predajcu, na
  novú adresu pre každú objednávku, odvodenú z verejného kľúča predajcu:
  rozšíreného verejného kľúča alebo deskriptora pre Bitcoin, primárnej
  adresy a súkromného kľúča na prezeranie pre Monero, zjednoteného kľúča na
  prezeranie pre Zcash. Edge len sleduje a mince nikdy nedrží. 4 % poplatok
  z týchto predajov je dlh, ktorý predajca vyrovná v USDC, pozri
  [Poplatky platformy z predajov v minciach](#platform-fees-on-coin-sales).

Nič zaplatené priamo sa nedá podržať, takže kupujúci, ktorý takto platí,
nemôže dostať peniaze späť, keď je zariadenie predajcu offline.

Poplatok je `feeBps` bázických bodov z hrubej sumy, zaokrúhlený polovicou
nahor. Pri predvolenej hodnote 400 zaplatí predaj za 20.00 USD platforme 0.80
a predajcovi 19.20. Nastavená hodnota je obmedzená na 2000 (20 %).

## Zaplatené obdobia a vrátenie peňazí {#paid-periods-and-refunds}

Zaplatená objednávka kupuje obdobie: mesiac úložiska, výpočtového výkonu
alebo stroja. Edge drží peniaze kupujúceho počas tohto obdobia a sleduje
zariadenie predajcu, kým beží, takže ani jedna strana si nemôže nechať podiel
tej druhej.

- **Predajca nemôže stiahnuť ponuku.** Kým na ponuke beží niečie obdobie,
  tlačidlo Prestať predávať je sivé a uvádza, dokedy. Edge ju pred týmto
  dátumom odmietne zatvoriť.
- **Edge kontroluje, že zariadenie je dostupné.** Pri každom prechode
  reconcile sa pýta mesh, či je uzol predajcu `Ready`, a kde nemá mesh,
  ktorého by sa spýtal, použije heartbeat zariadenia. Čas, keď bol samotný
  edge nedostupný alebo príliš zaneprázdnený na kontrolu, sa predajcovi
  nikdy nepočíta.
- **Zariadenie offline vráti peniaze kupujúcemu.** Ak je zariadenie
  predajcu počas obdobia offline 24 hodín v kuse alebo spolu 48 hodín,
  obdobie sa tým skončí. Kupujúci dostane späť podiel obdobia, ktorý nebol
  dodaný, zaokrúhlený nahor na cent, a predajca dostane zaplatené za
  zvyšok, mínus poplatok z tejto časti. Zariadenie, ktoré je offline od
  začiatku, vráti celú platbu.
- **Úložisko, ktoré neodpovedá, vráti peniaze kupujúcemu tiež.** Zariadenie
  môže byť v sieti mesh a aj tak neposkytovať, čo predalo. Preto sa edge pri
  každom prechode reconcile pýta servera pred zväzkom, podpísanou požiadavkou
  cez tunel zariadenia, a to od chvíle, keď server prvý raz odpovedal. Ak
  neodpovedá 24 hodín v kuse alebo spolu 48 hodín, obdobie sa tým skončí a
  kupujúci dostane späť podiel, ktorý nebol dodaný, rovnako ako pri offline
  zariadení. Čas, keď edge kontrolovať nemohol, lebo nebežal on alebo jeho
  vlastný tunel, sa nepočíta nikomu.
- **Nič nepripravené, nič nezaplatené.** Ak kúpené nie je pripravené do 23
  hodín od platby, kupujúci dostane všetko späť.
- **Predajca dostane zaplatené, keď obdobie skončí.** Skupina Zárobky na
  paneli Trh ukazuje, čo sa drží, čo je pripravené a čo sa práve posiela.
  Vyplatiť pošle pripravené hneď a je sivé, kým nejaké obdobie neskončí. Edge
  vypláca aj sám, deň po skončení každého obdobia, a vždy dosť skoro na to, aby
  si kupujúci v USDC nemohol vziať späť vklad za obdobie, ktoré bolo dodané.
- **Kupujúci nemôže zrušiť obdobie, ktoré sa práve dodáva**, a nemôže
  spustiť vrátenie peňazí. To robia len kontroly edge.

## Čo sa predáva {#what-is-for-sale}

| Druh      | Jednotka    | Význam                                                |
| --------- | ----------- | ----------------------------------------------------- |
| `storage` | GiB-mesiac  | Zväzok na zariadení predajcu, na zálohy               |
| `compute` | vCPU-hodina | Plánovanie na uzle predajcu, v rámci jeho okna        |
| `vm`      | replika-mesiac | Replika virtuálneho stroja na zariadení predajcu, delené 50/50 |

Stroje majú vlastnú stránku, [Virtuálne stroje](/in-depth/virtual-machines.md), a
vlastný panel v administrácii.

Ceny sú v menšej jednotke (centoch) jednej meny na edge
(`losos.edgeGateway.market.currency`, `usd`). Jedna objednávka musí mať spolu
aspoň 50 menších jednotiek.

## Plnenie {#fulfilment}

Zaplatená objednávka je **30-dňový nárok** (`expires_at`). Výpočtové jednotky
sa po jeho vypršaní vrátia do ponuky. Jednotky úložiska sa vrátia, až keď
operátor edge odstráni službu objednávky, pretože zväzok zaberá miesto na
disku predajcu aj po skončení mesiaca.

- **Úložisko.** Edge vytvorí pre každú objednávku jednu službu Docker Swarm
  (`rest-ord-...`), ktorá smie bežať len na zariadení predajcu: vlastný
  `rest-server` nástroja restic na novom zväzku (`ord-...`) [ovládača
  `losos`](/in-depth/docker-volumes.md), s kúpenou veľkosťou, v jednej kópii.
  Beží to po každom prechode reconcile a hneď po potvrdení platby. Zariadenie
  drží naraz najviac 16 objednávok úložiska, každú najviac so 4096 GiB.
  Skončená objednávka sa počíta, kým operátor neodstráni jej službu. Edge
  predáva úložisko len na zariadení, ktorého majiteľ úložisko zdieľa.

  Služba beží pod používateľom `nobody`, so systémom len na čítanie a bez
  oprávnení. Jej obraz je súčasťou LosOS, takže sa nič nesťahuje. Edge sa k
  nej dostane cez tunel predajcu a zariadenie pre ňu neotvára žiadny port.
  Jediný účet, ktorý služba prijme, patrí edge, s heslom vytvoreným pre túto
  objednávku a odovzdaným ako tajná hodnota Swarmu, takže iné zariadenia v
  sieti predajcu ju neotvoria.

  Swarm prijme aj službu, ktorá sa nikdy nespustí, preto sa objednávka
  považuje za splnenú, až keď server odpovedal edge cez tunel. Prehľad účtu
  to hlási ako pripravený zväzok a `volume_ok` hovorí, či odpovedal na
  poslednú kontrolu. Edge si miesto objednávky zapíše skôr, než si čokoľvek
  od Swarmu vyžiada, takže ho nájde aj potom, čo sa zastavil uprostred. Server,
  ktorý neodpovedal do chvíle, keď kupujúci dostal peniaze späť, edge
  odstráni a miesto predajcu je opäť voľné.
- **Zálohy na kúpenom úložisku.** Zariadenie kupujúceho môže svoje zálohy
  držať na objednávke úložiska (Nastavenia, Záloha). Šifruje ich nástrojom
  restic u seba a posiela požiadavky na cestu edge `/market/storage/<order>/`
  protokolom REST nástroja restic. Edge túto cestu otvorí len kľúču, ktorý
  ukladá ako hash SHA-256. Zariadenie kupujúceho ho nastaví cez
  `POST /market/storage-door` a odvodí ho zo svojho kódu obnovy a id objednávky. Nové
  zariadenie s tým istým kódom obnovy sa preto dostane k tomu istému zväzku a
  edge aj zariadenie predajcu dostanú len šifrovaný text nástroja restic.
- **Výpočtový výkon.** Kredit vo vCPU-hodinách, uvedený pod `entitlements`.
  Platená [úloha](../manual/jobs) (`POST /market/compute/rent` s `paid`) si
  pred spustením vezme svoj najhorší prípad, vCPU krát časový limit
  zaokrúhlený nahor na celé hodiny, z jednej živej objednávky a po skončení
  vráti, čo nepoužila. Beží len na boxe toho predajcu ako jednorazová služba
  Docker Swarm, kým je jeho výpočtové okno otvorené. Neplatená úloha beží len
  na vlastnom boxe volajúceho, a len kým ten box zdieľa výpočtový výkon.

:::note[Obmedzenia kúpeného úložiska]
Obmedzenia, o ktorých treba vedieť:

- Kópia je jedna, na zariadení predajcu. Ak sa jeho disk pokazí, zálohy na ňom
  sú stratené a kupujúci dostane späť podiel mesiaca, ktorý nebol dodaný.
- Jediná cesta k zväzku je cesta pre zálohy uvedená vyššie. Nič iné ho
  nepripája.
- Keď sa mesiac skončí, server sa zastaví, jeho heslo sa zmaže a edge odmieta
  požiadavky na cestu pre zálohy. Zväzok ostáva na disku predajcu, lebo drží
  dáta kupujúceho, a jeho GiB ostávajú predané, takže to isté miesto sa nikdy
  nepredá dvakrát. Operátor edge to ukončí tak, že na edge ako root spustí
  `DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker service rm rest-ord-...`.
  Najbližší prechod reconcile potom jednotky vráti do predaja.
  Samotný zväzok je na zariadení predajcu a žiadny príkaz na edge ho nezmaže:
  miesto tam zaberá ďalej.
:::

## Admin UI {#admin-ui}

Riadok **Trh** je pod Mesh v bočnom paneli a otvára ho `/settings/market`.
Panel začína prepínačom zdieľania disku. Presunul sa sem z panela
Úložisko, pretože požičiavanie disku iným zariadeniam a platba zaň sú jedno
rozhodnutie. Pod ním je to, čo vlastník kúpil, s expiráciou a zväzkom,
a ponuky, z ktorých sa nakupuje. Na predaj slúži nastavenie výplat (adresa
USDC a kľúč pre Bitcoin, Monero alebo Zcash),
dlžné poplatky platformy z predajov v minciach, formulár ponuky
a vlastníkove vlastné ponuky a predaje. Prepínač sa zobrazuje
bez ohľadu na to, či edge tomuto zariadeniu trh ponúka, pretože je to nastavenie
zariadenia, nie edge.

- Formulár ponuky ponúka len to, čo sa už zdieľa: úložisko, keď sa zariadenie pripojilo
  k mesh, výpočtový výkon, keď zároveň zdieľa výpočtový výkon. Všetko ostatné
  je sivé s uvedeným dôvodom. Edge vynucuje to isté pravidlo, panel ho len
  vysvetľuje.
- Ponuka, za ktorú niekto zaplatil, uvádza „zaplatené do“ s dátumom a jej
  tlačidlo Prestať predávať zostáva dovtedy sivé. Každá objednávka uvádza stav
  svojej platby: držaná, posiela sa predajcovi, vrátená alebo rozdelená, s
  vrátenou sumou a dôvodom.
- Skupina Zárobky sa objaví, len čo sa drží nejaký predaj: čo sa drží za
  bežiace obdobia, čo je pripravené a čo sa práve posiela, s tlačidlom
  Vyplatiť, ktoré je sivé, kým nejaké obdobie neskončí.
- Platba nikdy neotvára inú stránku. Faktúru v USDC zaplatí peňaženka na
  paneli a lososd odmietne odpoveď edge, ktorá by prehliadač presmerovala na
  nejakú stránku.
- Stránky nemôžu volať edge samy, keďže CSP admin UI je `connect-src 'self'`.
  Namiesto toho to preposiela `lososd`: `GET /api/market`
  a `POST /api/market/{payout,coins/key,listings,listings/close,orders,release}`.
  UUID zariadenia k adrese pre výplaty alebo kľúču pre mince pridá sám lososd. Relay
  používa URL registrara, id appliance a proxy token, ktoré už poskytuje
  `losos.edgeGateway.tunnel.enable`. Vyžaduje https a token posiela do `curl` cez stdin,
  nie na príkazovom riadku.
- Tam, kde je trh vypnutý (žiadna proxy, edge ho má vypnutý alebo tento
  tenant nie je prihlásený), `GET /api/market` odpovie `{"available": false}`
  so stavom 200 a panel to tak aj povie. Zámerne to nie je 404. Admin UI berie
  404 ako „toto zariadenie túto routu neposkytuje“ po zvyšok relácie.

## API {#api}

Všetky routy sú na verejnom API registrara (`register.<publicDomain>`).
Overené routy berú rovnaké `appliance_id` a `token` ako `/register`.
Telá sú JSON.

| Routa                          | Overenie   | Účel                                             |
| ------------------------------ | ---------- | ------------------------------------------------ |
| `GET /market/listings`         | žiadne     | Čo sa dá teraz kúpiť. Nemenuje žiadneho predajcu |
| `POST /market/account`         | token      | Vaše ponuky, nákupy, predaje, nároky             |
| `POST /market/payout`          | token      | `address`, `signature`, `box_uuid`; kam sa platí USDC |
| `POST /market/listings`        | token      | `kind`, `unit_price`, `capacity`                 |
| `POST /market/listings/close`  | token      | `listing_id`; zaplatené objednávky si jednotky ponechajú; 409, kým beží zaplatené obdobie |
| `POST /market/orders`          | token      | `listing_id`, `quantity`; vráti faktúru v USDC   |
| `POST /market/sales/release`   | token      | Vyplatí predaje, ktorých obdobia skončili; 409, kým žiadne také nie sú |
| `POST /market/fees/pay`        | token      | `tx`, `network`; započíta prevod USDC do dlžných poplatkov z mincí |

Každá routa odpovedá 503, keď je trh vypnutý. Na tokenových routách dostane
tenant bez bitu `market` odpoveď 403. Verejný prehľad ponúk nepatrí žiadnemu
tenantovi, takže to sa mu nikdy nestane. `POST /market/account`
vracia 100 najnovších nákupov a predajov na každej strane, živé ako prvé.
Zatvorená ponuka, z ktorej si nikto neobjednal, sa zmaže; ponuka
s objednávkami zostáva, kým zostávajú ony. Ani jedna strana sa nedozvie id
appliance tej druhej a verejný prehľad ponúk ho nikdy neukazuje.

## Nastavenie pre operátora {#operator-setup}

1. Zapečaťte jeden RPC endpoint pre každú sieť USDC a kľúč releasera, ako
   opisujú poznámky pre operátora pri zdrojovom kóde
   (`docs/ci-and-releases.md`), cez `losos edge secret set` z terminálového
   klienta.
2. Nastavte `losos.edgeGateway.market.enable = true` a
   `losos.edgeGateway.market.usdc.enable = true` so sieťami.
3. Nastavte `losos.edgeGateway.tenants.<id>.market = true` pre každé zariadenie, ktoré smie
   obchodovať.

:::tip[Začnite na testovacích sieťach]
Začnite na testovacích sieťach (Base Sepolia, Solana Devnet). Testy edge
bežia proti náhrade za každú sieť; prvý beh na testovacej sieti ukáže, čo
prijme tá skutočná.
:::

### Testovací a ostrý režim {#test-mode-and-live-mode}

Edge prečíta režim zo svojich sietí USDC: testovacie siete spustia trh
v testovacom režime, ostré v ostrom, a zmes registrar odmietne. Každá
odpoveď trhu obsahuje `"mode": "test"` alebo `"mode": "live"`.

Každý režim má vlastnú knihu: `market.json` pre ostrý a `market-test.json`
vedľa neho pre testovací. Do ostrého režimu prejdete tak, že uvediete ostré
siete. Testoví predajcovia, ponuky a objednávky zostanú v testovacej knihe,
ostrý trh začína bez ponúk a každý predajca znova nastaví adresu pre výplaty.
Keď znova uvediete testovacie siete, edge znova použije testovaciu knihu bez
zmeny. Služby testovacích objednávok zostanú na zariadeniach predajcov, kým ich
operátor neodstráni. Odstráňte ich pred prechodom do ostrého režimu: držia tam
miesta, ktoré ostrá kniha neuvádza.

## Bezpečnostné vlastnosti {#safety-properties}

- Platba sa počíta, len keď ju ukazuje reťazec: id objednávky, sumu, escrow
  a adresu predajcu, s dostatkom potvrdení.
- **Registrar nedrží kľúč, ktorý by sám pohol peniazmi.** Platba čaká
  v escrow a pohne sa len s dvoma z troch kľúčov: zariadenia kupujúceho,
  zariadenia predajcu a releasera edge. Skompromitovaný registrar môže
  odmietnuť podpísať, no nikomu nezaplatí.
- Edge nikdy neukladá svoje RPC endpointy ani kľúč releasera v otvorenom
  texte. Sú uložené ako bloby `systemd-creds`, zapečatené pomocou TPM2, kde
  ho edge má, a inak kľúčom hostiteľa, a k registraru sa dostanú cez
  `LoadCredentialEncrypted=`. Kópia `/var` obsahuje len šifrovaný text.
  Chýbajúci blob spôsobí, že tá sieť odpovie 503.
- **Trh identifikuje zariadenie podľa UUID, nie podľa kódu na obnovenie.** Kód
  na obnovenie je prihlasovací údaj a zostáva na zariadení. Zariadenie posiela
  jednosmernú hodnotu z neho odvodenú, prvých 16 bajtov
  `SHA-256("losos-box-id-v1:" + code)` naformátovaných ako UUID. Je stabilná po
  celú životnosť inštalácie a neprezrádza nič, z čoho by sa dal kód obnoviť.
  Registrar overí, že ide o kanonické UUID. Prehliadač ho nemôže zvoliť,
  pretože ho pridáva sám lososd.
- `market.json` má 0600 a zapisuje sa atomicky. Súbor, ktorý sa nedá
  sparsovať, zabráni spusteniu edge. Keby sa považoval za prázdny, stratil by
  sa záznam o tom, kto za čo zaplatil.
- Chyby reťazca a RPC zostávajú v žurnále; volajúci dostanú pevnú správu.

## Platba v USDC {#paying-with-usdc}

Edge účtuje úložisko, výpočtový výkon a stroje v USDC. Ktoré siete prijíma,
si vyberá sám:

| Sieť         | Pre testovací edge  |
| ------------ | ------------------- |
| Base         | Base Sepolia        |
| Arbitrum One | Arbitrum Sepolia    |
| OP Mainnet   | OP Sepolia          |
| Solana       | Solana Devnet       |

Na Solane platbu drží program `losos-escrow`, ak ho edge uvádza. Solana
vyrovná platbu za pár sekúnd a za zlomok centu, preto ju panel ponúkne ako
prvú. Edge bez tohto programu ponúka Solanu len vtedy, keď prijíma aj priame
platby, keďže nič zaplatené na nej by sa nedalo podržať.

Edge beží buď na ostrých, alebo na testovacích sieťach, nikdy na oboch,
a beží v režime svojich sietí. Zmes registrar odmietne, takže testovacia platba
sa nemôže zapísať do ostrej knihy. Každá sieť má vlastný RPC endpoint,
zapečatený cez systemd-creds, a číta ho len registrar. Nastavenie opisujú
poznámky pre operátora pri zdrojovom kóde (`docs/ci-and-releases.md`).

### Ako platiť {#how-you-pay}

1. Na Trhu vytvorte peňaženku, importujte 12 alebo 24 slov, alebo pripojte
   peňaženku v prehliadači: MetaMask, Rabby, Rainbow alebo Coinbase Wallet
   pre siete Etherea, Phantom, Solflare alebo Backpack pre Solanu. Jedna
   fráza dá adresu na každej sieti, ktorú edge prijíma, odvodenú tak ako v
   týchto peňaženkách (`m/44'/60'/0'/0/0` pre Ethereum, `m/44'/501'/0'/0'`
   pre Solanu), takže frázu odtiaľto do nich importujete a naopak. Slová sa
   v prehliadači zašifrujú. Zariadenie ich nedostane.
2. Panel ukáže USDC peňaženky na každej sieti a vedľa mince, ktorou sa na
   nej platia poplatky: ETH, na Solane SOL.
3. Objednajte ponuku. Žiadna iná stránka sa neotvorí. Panel ukáže sumu v USDC a
   spýta sa, na ktorej sieti platiť. Ako prvé ponúkne escrow na Solane,
   pokiaľ peňaženka nemá USDC len na inej sieti; potom sieť, kde má
   peňaženka dosť, s najnižším poplatkom.
4. Zaplaťte. Na sieti Etherea peňaženka schváli USDC pre `LososEscrow` a
   zavolá `pay`. Zmluva platbu podrží a zapíše si predajcu, poplatok a
   lehotu na vrátenie; predajcovi zatiaľ nič nepríde. Na Solane jedna
   transakcia zavolá `pay` programu escrow, ktorý pre objednávku otvorí
   vklad, presunie doň USDC a zapíše tie isté tri údaje. Vklad drží z
   peňaženky asi 0,0043 SOL nájomného, ktoré sa jej vrátia, keď sa vklad
   uzavrie. Bez programu escrow jedna transakcia pošle poplatok platformy do
   treasury a zvyšok predajcovi a v memo uvedie objednávku; prvá platba
   predajcovi alebo treasury im aj otvorí účet USDC, čo stojí trochu SOL.
5. Edge prečíta transakciu cez svoj endpoint pre danú sieť a objednávku
   označí ako zaplatenú. Jedna transakcia zaplatí len jednu objednávku.
   Objednávka potom uvádza svoju sieť a odkaz na transakciu v prehliadači
   blokov tej siete, pre kupujúceho aj predajcu.
6. Na sieti Etherea edge overí adresu predajcu na tej sieti. Ak tam USDC
   prijať nemôže, edge vráti celú platbu kupujúcemu a objednávka sa
   nevybaví. Inak, a na Solane vždy, vklad zostane v escrow, kým obdobie
   beží, a edge ho vyrovná tak, ako opisuje
   [Zaplatené obdobia a vrátenie peňazí](#paid-periods-and-refunds):
   poplatok do treasury a zvyšok predajcovi, všetko späť kupujúcemu, alebo
   rozdelenie. Objednávka ukáže, čo z toho sa stalo.

Kým platbu na sieti Etherea započíta, edge overí, že RPC odpovedá za reťazec
tej siete, že `LososEscrow` sťahuje USDC od Circle pre tento reťazec, platí
nastavenej treasury a prijíma pokyny od vlastného kľúča edge, a že reťazec má
po bloku s platbou aspoň jeden ďalší blok. `LososEscrow` si vezme najviac
polovicu platby, čo je pevné delenie pri strojoch; presný poplatok a lehotu na
vrátenie každej objednávky kontroluje edge.

Adresa predajcu USDC prijať môže, keď na tej sieti nemá kód zmluvy, alebo má
len delegáciu podľa EIP-7702, takže zostáva účtom, ku ktorému niekto má
kľúč. Že ho niekto má, ukázal už podpis výplatnej adresy. Treasury, zmluva
USDC, escrow a nulová adresa sa nepočítajú nikdy. Vklad sa dá uvoľniť len
predajcovi a treasury zapísaným pri platbe, vrátiť kupujúcemu, alebo medzi
nich rozdeliť (`settle`); nikam inam ho poslať nič nevie. Ak je vklad 33 dní
od zadania objednávky stále držaný, kupujúci si ho môže zo zmluvy vziať späť
sám. Edge vypláca aspoň dva dni predtým.

### Dva z troch kľúčov

Držaná platba sa pohne, len keď podpíšu dva z troch kľúčov: kľúč edge,
kľúč zariadenia kupujúceho a kľúč zariadenia predajcu. Peňaženka pri platbe
uvedie kľúče oboch zariadení z faktúry a edge platbu započíta, len keď sú to
kľúče, ktoré mu tie dve zariadenia dali. O tom, kedy sa platba uvoľní,
vráti alebo rozdelí, rozhoduje edge ako doteraz, a potom čaká, kým to jedno
zariadenie podpíše:

- uvoľnenie potrebuje zariadenie predajcu, ktoré podpíše len uvoľnenie
  vlastného predaja;
- vrátenie alebo rozdelenie potrebuje zariadenie kupujúceho, ktoré podpíše len
  vrátenie alebo rozdelenie vlastného nákupu, alebo vrátenie celej platby,
  ktorá sa nezapočítala žiadnej objednávke.

Každé zariadenie pred podpisom overí rozhodnutie voči vlastnému účtu a
druhým kľúčom je transakcia samotného edge. Ukradnutý alebo vynútený kľúč
edge teda sám nepohne ničím a edge nemôže platbu ani zadržať navždy, lebo
kupujúci si ju po lehote stále vezme späť.

Kľúč zariadenia je poverenie `market-escrow-key`, vytvorené pri prvom
štarte a zapečatené ako ostatné tajomstvá zariadenia. Zariadenie nikdy
neopustí: lososd z neho odvodí jeden kľúč pre siete Ethereum a jeden pre
Solanu, oba zaregistruje na edge a pri každej novej faktúre overí, že ako
kľúč kupujúceho uvádza ten jeho. Zariadenie sa edge zhruba raz za minútu
pýta na rozhodnutia, ktoré naň čakajú, takže uvoľnenie prebehne do minúty
alebo dvoch od rozhodnutia edge.

Čo to nepokrýva:

- Edge spolu s predajcom stále môžu uvoľniť platbu za obdobie, ktoré sa
  nedodalo, a edge spolu s kupujúcim vrátiť platbu za obdobie, ktoré sa
  dodalo. Výšku rozdelenia určuje sám edge a zariadenie kupujúceho ju prijme.
- Zariadenie kupujúceho nevie overiť kľúč predajcu, ktorý k nemu prichádza
  cez edge. Edge, ktorý by tam dal vlastný kľúč, by mohol platbu uvoľniť
  zapísanému predajcovi aj bez zariadenia predajcu; peniaze aj tak idú len
  tomuto predajcovi.
- Ostatné platobné údaje novej objednávky, adresa predajcu a sumy, tiež
  prichádzajú cez edge. Dva z troch chránia už držané platby, nie prvú,
  ktorú si vypýta edge ovládaný niekým iným.

Na Solane edge overí, že endpoint hlási genesis hash siete a že konfigurácia
programu escrow pre treasury uvádza USDC od Circle a vlastný kľúč edge. Potom
prečíta vklad, ktorý potvrdená transakcia vytvorila, a započíta ho, len keď
patrí k tejto konfigurácii a uvádza objednávku, predajcu a presnú sumu,
poplatok a lehotu na vrátenie. Program drží tie isté pravidlá ako
`LososEscrow`: poplatok najviac polovica, uvoľnenie len zapísanému predajcovi
a treasury, vrátenie len kupujúcemu a vlastné vrátenie kupujúceho až po
lehote. Vklad sa pri vyplatení uzavrie a jeho nájomné sa vráti kupujúcemu.
Malý poplatok za vlastné transakcie platí edge v SOL a predajcovi a treasury
otvorí účty USDC, ak ich nemajú. Bez programu escrow edge overí, že
transakcia prešla a je potvrdená, že jej memo uvádza objednávku a že USDC
predajcu a treasury narástli presne o ich podiely.

Objednávka drží svoje jednotky štvrť hodiny. Panel v posledných dvoch
minútach novú platbu nezačne a transakciu odoslanej platby si pamätá, kým ju
edge nezapočíta, takže opätovná kontrola nikdy nezaplatí dvakrát. Platba,
ktorá príde po uplynutí tejto doby, platí, kým sú jednotky voľné. Ak sa
medzitým predali alebo objednávku už zaplatila iná platba, edge platbu z
escrow vráti a panel to oznámi. Priama platba na Solane, bez programu
escrow, zostane predajcovi a vrátenie peňazí sa musí vyriešiť mimo trhu.

:::tip[Testovacie mince sú z faucetov]
Pre testovací edge je testovacie USDC z
[faucet Circle](https://faucet.circle.com), ktorý obsluhuje všetky štyri.
Testovacie ETH dá faucet každej siete, testovacie SOL faucet Solany. Nič z
toho nemá hodnotu.
:::

### Kúpa USDC za eurá {#buying-usdc-with-euros}

Peňaženka s adresou na sieti Base si tam môže kúpiť USDC za eurá na
[Binance](https://www.binance.com), s vaším vlastným účtom Binance. Panel Trh
ukáže tento riadok len vtedy, keď je edge partnerom Binance Connect a
vyrovnáva platby na hlavnej sieti Base. Binance predáva len USDC na sieti
Base, takže Bitcoin a Monero sa naďalej platia z vašej vlastnej peňaženky.

1. Zvoľte Kúpiť. Panel uvedie, že USDC predáva Binance, nie LosOS, a uvedie
   Podmienky používania, Podmienky produktov, Oznámenie o ochrane súkromia a
   Upozornenie na riziká od Binance. Každý dokument sa otvorí na novej karte
   a políčko na ich prijatie zostane zamknuté, kým neotvoríte všetky štyri.
   Potom zadajte sumu od 1 do 100 000 eur. Prehliadač si zapamätá, ktorú
   verziu podmienok ste prijali a kedy.
2. Vytvorte objednávku. Zariadenie pošle edge len sumu a adresu peňaženky.
   Edge objednávku podpíše svojím partnerským kľúčom a Binance odpovie
   odkazom na svoju platobnú stránku.
3. Otvorte Binance. Tam sa prihlásite, Binance overí vašu totožnosť, ukáže
   kurz a poplatok a prijme platbu. LosOS vašu totožnosť ani platobné údaje
   nikdy nedostane.
4. Kým je panel otvorený, každých 15 sekúnd sa edge pýta na objednávku a po
   opätovnom načítaní ju sleduje ďalej až sedem dní. Oznámi, keď Binance
   prijíma platbu, keď posiela USDC a keď ich poslal, s odkazom na
   transakciu na Basescan. Ak si Binance USDC namiesto toho nechá na vašom
   účte Binance alebo nákup neprejde, panel to tiež oznámi.

Binance rozhoduje, v ktorých krajinách predáva. V čase písania (október 2026)
nemá Binance licenciu podľa nariadenia EÚ MiCA a nové nákupy od obyvateľov EÚ
neprijíma, takže kupujúceho v EÚ stránka Binance odmietne.

Nákup je medzi vami a Binance: vrátenie peňazí alebo spor riešite s Binance,
nie s edge.

### Mená ENS a posielanie USDC {#ens-names-and-sending-usdc}

Panel vie z peňaženky poslať USDC na adresu na ktorejkoľvek sieti edge. Ak má
edge endpoint pre ENS, panel ukáže pri adrese Etherea aj jej primárne meno a
pri posielaní na sieti Etherea prijme meno namiesto adresy. Mená sa hľadajú
na Ethereum mainnete, pre testovací edge na Sepolii. Nájdu sa len mená so záznamami na
reťazci: stránka správy nedosiahne nič okrem zariadenia, takže mená
obsluhované cez gateway mimo reťazca sa nehľadajú.

### Ako dostávať platby {#how-you-get-paid}

Podpíšte peňaženkou, ktorá má USDC prijímať. Adresa Etherea berie predaje
zaplatené na Base, Arbitrum a OP; prídu na ňu, keď obdobie kupujúceho skončí a
edge platbu z escrow uvoľní. To isté kliknutie podpíše aj adresu Solany,
ktorá berie predaje zaplatené na Solane rovnako, alebo priamo na edge bez
programu escrow. Edge overí každý podpis a uloží len adresy. Predajca, ktorý má
nastavenú len jednu z nich, sa ponúka iba kupujúcim na tom druhu siete. Tú
istú frázu importujete do MetaMask, Rabby, Rainbow, Trust Wallet alebo
Phantom, keď peniaze chcete minúť.

:::warning[Peňaženka vytvorená tu zostane v jednom prehliadači]
Peňaženka vytvorená na Trhu je uložená len v tom prehliadači, preto sa panel
pred ponukou spýta, kam majú ísť jej predaje. Podpíšte ňou ako vyššie, alebo
zvoľte „Použiť adresu inej peňaženky“: vložte adresu peňaženky, ktorú držíte
inde, podpíšte ňou správu, ktorú panel ukáže, a vložte podpis. Edge ho overí
rovnako.
:::

## Platba v bitcoinoch {#paying-with-bitcoin}

Edge, ktorý vyrovnáva v USDC a prijíma priame platby, môže za objednávky
úložiska, výpočtov a strojov prijímať aj bitcoiny. Beží na ňom vlastný orezaný
uzol Bitcoinu: na mainnete pre ostrý edge, na testnet4, signete alebo regteste
pre testovací. Registrár odmietne každé iné spárovanie, takže ostrý edge nikdy
nezapočíta testovacie mince. Uzol drží peňaženku len na sledovanie a žiadny
súkromný kľúč.

### Predaj za bitcoiny {#selling-for-bitcoin}

Na Trhu vložte do riadka Bitcoinu rozšírený verejný kľúč svojej peňaženky:
zpub, xpub alebo ypub, ktorý exportuje Sparrow, Electrum či BlueWallet (na
testovacom edgi vpub, tpub alebo upub), alebo deskriptor výstupu s rozsahom.
Kľúč vie robiť adresy, ale nevie míňať, a súkromný kľúč edge odmietne. Každá
objednávka potom dostane z tohto kľúča prijímaciu adresu, ktorú žiadna iná
objednávka nepoužila, takže mince idú rovno do vašej peňaženky a zobrazia sa
v nej ako každá iná platba. Použite účet, ktorý držíte len na tieto predaje:
všetko, čo príde na jeho adresu potom, ako ju dostala objednávka, sa počíta
k tej objednávke. Peňaženky kontrolujú len asi 20 ďalších nepoužitých adries;
ak za sebou ostane nezaplatených viac ako 20 objednávok, zvýšte v peňaženke
limit medzery (gap limit), aby ste videli platby po nich.

Poplatok platformy sa z platby v bitcoinoch nestrháva. Celá suma príde
predajcovi a edge vedie priebežný súčet poplatkov z týchto predajov, ktorý
predajca dlhuje platforme a vidí ho na paneli (ako sa vyrovnáva, opisuje
[Poplatky platformy z predajov v minciach](#platform-fees-on-coin-sales)).
Predajca s kľúčom Bitcoinu a bez adresy USDC môže
ponúkať aj tak; kupujúci potom platia len v bitcoinoch.

### Platba v bitcoinoch pre kupujúceho {#paying-in-bitcoin}

Pri objednávke zvoľte pod „Zaplatiť cez“ Bitcoin. Panel ukáže sumu v BTC,
adresu, QR kód a odkaz, ktorý otvorí peňaženku v počítači. Zaplaťte z
ľubovoľnej peňaženky; nič netreba hlásiť späť. Uzol edgu platbu zistí a panel
ukazuje jej stav od zachytenia po potvrdenie.

Suma v BTC je ponuka z cenových zdrojov, ktoré sa medzi sebou zhodujú, platná
štvrť hodiny. Objednávku do 50 $ započíta jedno potvrdenie, do 500 $ dve, do
5 000 $ tri a nad to šesť. Pri nedoplatku panel povie, koľko ešte chýba, a
čo prevýši sumu, ostáva predajcovi. Platba poslaná po uplynutí ponuky sa
porovná s cenou v tej chvíli: do 1 % sa objednávka dokončí, inak panel
požiada o rozdiel. Objednávka potom ako sieť uvádza Bitcoin a odkazuje na
transakciu na mempool.space.

## Platba v Monere {#paying-with-monero}

Edge, ktorý vyrovnáva v USDC a prijíma priame platby, môže za tie isté
objednávky prijímať aj Monero. Beží na ňom vlastný orezaný uzol Monera
a vedľa neho služba peňaženiek: na mainnete pre ostrý edge, na stagenete
alebo testnete pre testovací. Registrár odmietne každé iné spárovanie aj
adresu vytvorenú pre inú sieť, než na akej je uzol.

### Predaj za Monero {#selling-for-monero}

Na Trhu vložte do riadka Monera dve veci: hlavnú adresu peňaženky, tú, ktorá
sa začína na 4 (pre testovací edge na 5 alebo 9), a jej súkromný kľúč na
prezeranie (view key). Feather, Cake Wallet aj oficiálne peňaženky ho
ukazujú vedľa seedu, medzi kľúčmi peňaženky. S kľúčom na prezeranie môže edge
čítať, čo prichádza na vaše adresy, a nič viac: míňať nevie. Zariadenie dvojicu
pred odoslaním overí a kľúč na míňanie (spend key) odmietne so správou, o aký
kľúč ide, takže omylom vložený kľúč na míňanie zariadenie nikdy neopustí. Seed
nikdy nevkladajte.

Edge pre vás drží peňaženku len na prezeranie a každej objednávke dá ďalšiu
podadresu prvého účtu vašej peňaženky, takže mince idú rovno do vašej
peňaženky. Vaša peňaženka ich nájde tiež: kontroluje aj podadresy, ktoré ešte
neukázala. Ak za sebou ostane nezaplatených viac ako asi 200 objednávok, zvýšte
v peňaženke dosah hľadania podadries (subaddress lookahead), aby ste videli
platby po nich.

Rovnako ako pri bitcoinoch predajca dlží poplatok platformy zvlášť a
celá platba príde predajcovi.

### Platba v Monere pre kupujúceho {#paying-in-monero}

Pri objednávke zvoľte pod „Zaplatiť cez“ Monero. Panel ukáže sumu v XMR,
podadresu, QR kód a odkaz, ktorý otvorí peňaženku. Zaplaťte z ľubovoľnej
peňaženky. Objednávku do 5 000 $ započíta desať potvrdení a nad to dvadsať;
nedoplatok, preplatok aj oneskorená platba sa riešia ako pri bitcoinoch.
Platba uzamknutá na neskoršie bloky sa nepočíta. Monero skrýva, kto komu čo
zaplatil, takže zaplatená objednávka uvádza Monero ako sieť bez odkazu na
prehliadač blokov.

## Platba v Zcashi {#paying-with-zcash}

Edge, ktorý vyrovnáva v USDC a prijíma priame platby, môže za tie isté
objednávky prijímať aj tienený Zcash. Nebeží na ňom žiadny uzol Zcashu. Pýta
si kompaktné bloky od verejných serverov lightwalletd, predvolene od štyroch
serverov na mainnete od rôznych prevádzkovateľov, a dešifruje ich sám, takže
váš kľúč na prezeranie edge nikdy neopustí. Platba sa počíta, až keď ju
servery dvoch rôznych prevádzkovateľov ukážu v bloku s rovnakým hašom; čo ukáže
len jeden server, sa nepočíta. Ostrý edge vyrovnáva len na mainnete a nepýta sa
servera, ktorý hlási inú sieť; testnet a regtest sú pre testovací edge.

### Predaj za Zcash {#selling-for-zcash}

Na Trhu vložte do riadka Zcashu zjednotený kľúč na prezeranie vašej
peňaženky: úplný, ktorý sa začína na `uview1`, alebo lepšie kľúč pre
prichádzajúce platby, ktorý sa začína na `uivk1` a ukazuje len to, čo
prichádza, nič z toho, čo posielate vy. Kľúč potrebuje časť Orchard, ktorú má
každá peňaženka vytvorená od roku 2022. Edge si z nej nechá len kľúč pre
prichádzajúce platby, ktorým sa dá čítať, čo prichádza, ale nie míňať.
Zariadenie aj edge odmietnu kľúč na míňanie aj seed so správou, čo to je, takže
omylom vložený kľúč zariadenie nikdy neopustí. Panel ukáže späť prvú adresu
vašej peňaženky, aby ste videli, do ktorej peňaženky objednávky platia; samotný
kľúč už nikdy neukáže.

Každá objednávka dostane novú tienenú adresu vašej peňaženky: zjednotenú
adresu len s časťou Orchard s indexom diverzifikátora vysoko nad tými,
ktoré prideľuje vaša peňaženka sama. Vaša peňaženka platby na ňu nájde sama,
lebo dešifruje všetko, čo príde na ktorúkoľvek adresu jej kľúča. Od NU6.3
platba na adresu Orchard ide do poolu Ironwood, ktorý používa tie isté
kľúče; edge číta oba.

Rovnako ako pri bitcoinoch predajca dlží poplatok platformy zvlášť a
celá platba príde predajcovi.

### Platba v Zcashi pre kupujúceho {#paying-in-zcash}

Pri objednávke zvoľte pod „Zaplatiť cez“ Zcash. Panel ukáže sumu v ZEC,
adresu, QR kód a platobný odkaz `zcash:` (ZIP 321), ktorý otvorí peňaženku.
Zaplaťte z peňaženky, ktorá vie posielať na zjednotenú adresu. Počítajú sa
len platby v blokoch po tom, čo objednávka adresu dostala, a platba čakajúca
v mempoole sa ukáže ako videná, keď ju ukážu dvaja prevádzkovatelia.
Objednávku do 50 $ započítajú tri potvrdenia, do 500 $ šesť, do 5 000 $
desať a nad to 24; nedoplatok, preplatok aj oneskorená platba sa riešia ako
pri bitcoinoch. Platba je tienená, takže zaplatená objednávka uvádza Zcash
ako sieť bez odkazu na prehliadač blokov.

## Hardvér z Diagramov {#hardware-from-diagrams}

Keď je zapnuté `losos.lab.ordering.enable`, LosOS Diagramy majú tlačidlo
Objednať, ktoré kúpi súčiastky diagramu z katalógu hardvéru oficiálneho
edge. Edge sám ocení košík podľa svojho katalógu
(`losos.edgeGateway.market.hardware.items`) a odmietne krajinu mimo
`hardware.countries`. Objednávka (`POST /market/hardware/orders`) si
uchová adresu doručenia a peňaženku, ktorá zaplatí, a odpovie sumou a
sieťami EVM, ktoré berie. Stránka potom pošle jeden prevod USDC v tejto
sume z tejto peňaženky do pokladnice edge, buď z vlastnej peňaženky boxu
(odomkne ju jeho heslo), alebo z peňaženky v prehliadači, a
`POST /market/hardware/pay` ho overí na reťazci rovnako ako poplatky z
mincí. Prevod sa započíta raz, pre jednu objednávku. Nezaplatená
objednávka po siedmich dňoch zanikne. Operátor posiela tovar podľa
zaplatených objednávok v knihe edge (`hardware_orders` v `market.json`).

## Poplatky platformy z predajov v minciach {#platform-fees-on-coin-sales}

Platba v bitcoinoch, Monere alebo Zcashi príde do peňaženky predajcu celá,
takže 4 % platformy z týchto predajov sú dlh, ktorý edge vedie voči
predajcovi. Panel Trh ho ukazuje vo vlastnom riadku pod kľúčmi mincí spolu
s limitmi nižšie. Vyrovnáva sa v USDC, dvoma spôsobmi.

**Z predajov v USDC.** Kým predajca dlží poplatky z mincí, edge zvýši
poplatok z jeho ďalších objednávok v USDC o dlžnú sumu, na sieťach Etherea
aj na Solane. Kupujúci platí stále uvedenú cenu. Menší je len podiel
predajcu a predaj na paneli uvádza, koľko z neho išlo na dlžné poplatky.
Poplatok nikdy neprekročí polovicu ceny objednávky, čo je najviac, koľko si
escrow kontrakt vezme. Dlh klesne až vtedy, keď peniaze prídu do pokladnice:
keď escrow platbu uvoľní, alebo keď sa potvrdí priama platba na Solane.
Objednávka, ktorá sa vráti alebo prepadne, nevyberie nič. Keď je naraz
otvorených viac objednávok v USDC, každá si vezme len to, čo si ešte
nevzali ostatné. Ak predaj vyberie viac, než sa ešte dlží, lebo dlh medzitým
vyrovnala priama platba, zvyšok zostane ako kredit a najprv sa použije na
poplatky z ďalších predajov v minciach.

**Priamo.** Riadok poplatkov má tlačidlo, ktoré pošle dlžnú sumu v USDC
z peňaženky na paneli do pokladnice platformy, na ktorejkoľvek sieti
Etherea, na ktorej edge vyrovnáva, a odovzdá transakciu edge. Edge ju
prečíta zo svojho vlastného uzla a započíta ju, keď má toľko potvrdení ako
platba objednávky. Započíta len prevod USDC do pokladnice z adresy predajcu
pre výplaty, každú transakciu raz a nikdy viac, než sa dlží. Čo sa zaplatí
nad dlh, sa nevracia. Na Solane sa poplatky neplatia.

**Kedy sa platby v minciach zastavia.** Kým predajca dlží viac, než je limit
edge, teda 10 USD, ak jeho operátor nenastavil iný, alebo dlží akúkoľvek
sumu dlhšie ako 30 dní, kupujúci mu nemôžu platiť v bitcoinoch, Monere ani
Zcashi. Nová objednávka ponúkne len USDC a nová platba v minciach sa odmietne
s dôvodom. Platba v minciach, ktorá už prebieha, sa sleduje do konca. USDC
funguje ďalej a každým predajom spláca dlh, takže kupujúci môžu znova platiť v
minciach, keď je dlh vyrovnaný. U predajcu, ktorý prijíma len mince, sa dovtedy
objednávať nedá.

## Čo nie je pokryté {#not-covered}

- **Spory a vrátenia peňazí, ktoré neurobil edge.** Vrátenie peňazí potom,
  ako predajca dostal zaplatené, je vecou kupujúceho a predajcu: escrow už
  platbu uvoľnil.
- **Meranie na sekundy.** Prenajatá úloha sa účtuje v celých vCPU-hodinách od
  chvíle, keď edge prvý raz zistil, že beží; kontroluje to každých pár sekúnd.
  Čo edge vynucuje pri ostatnom: kúpené úložisko ohraničuje veľkosť zväzku,
  po skončení plateného času edge odmieta požiadavky na cestu pre zálohy (ako
  hovorí [Plnenie](#fulfilment)) a repliky vypršaného stroja sú zastavené.
- **Dane, fakturácia a overovanie predajcov.** Prevádzka trhoviska prináša právne povinnosti, ktoré
  závisia od toho, kde pôsobíte. Toto je experiment, nie rada.
