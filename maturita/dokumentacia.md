# Návrh, inštalácia a overenie operačného systému LosOS

**Technická dokumentácia k maturitnému projektu**

| | |
|---|---|
| **Škola** | [Názov školy] |
| **Študent** | [Meno študenta] |
| **Trieda** | [Trieda] |
| **Študijný odbor** | 2561 M informačné a sieťové technológie |
| **Školský rok** | [Školský rok] |
| **Téma** | č. 8 – LINUX, MESH ÚLOŽISKO |
| **Konzultant** | [Meno konzultanta] |
| **Forma** | praktická časť odbornej maturitnej skúšky |

---

## Zadanie

Navrhnúť operačný systém založený na distribúcii NixOS (pracovný názov **LosOS**), popísať jeho funkcie a porovnať ho s existujúcimi operačnými systémami a riešeniami. Systém nainštalovať a nakonfigurovať: zvoliť jadro, vykonať inštaláciu vo virtuálnom stroji alebo na hardvéri, urobiť základnú konfiguráciu a overiť prepojenie viacerých inštalácií do zdieľaného mesh úložiska. Vypracovať cenovú ponuku. Vyhotoviť technickú dokumentáciu projektu v rozsahu 20 – 25 strán bez príloh v predpísanej šablóne školy, ktorá spĺňa požiadavky normy STN 01 6910 a pravidlá jazykovej a administratívnej úpravy záverečnej práce. Súčasťou odovzdania je aj elektronická prezentácia a nosič CD alebo USB s textom práce.

Dokumentácia nižšie vychádza z repozitára projektu `losos`, konkrétne z modulov v `modules/`, testov v `nix/tests/`, vývojárskych poznámok v `docs/` a z používateľskej príručky v `handbook/`. Príručka je dostupná na adrese <https://losos.dasmat.us> a jej zdrojová podoba je v adresári `handbook/docs/`.

---

## Úvod a ciele

LosOS je operačný systém typu appliance pre malý počítač, typicky znova použitý mini-PC. Po pripojení k sieti a napájaniu sa nainštaluje raz z USB kľúča a potom sa s ním pracuje výlučne cez webový prehliadač. Neobsahuje SSH ani prihlasovací shell pre používateľa; správa prebieha cez administrátorské stránky a systém sa sám aktualizuje. Základná myšlienka je, že zariadenie je „domáca schránka“ na súbory, fotky, kalendáre, kontakty, poznámky a kód, ktorá vie časť svojej voľnej kapacity požičať iným boxom v sieti mesh.

Cieľom projektu je overiť, či je takýto koncept realizovateľný na NixOS a či ho možno popísať, nainštalovať a prevádzkovať v laboratórnych podmienkach bez špeciálneho hardvéru. Práca si kladie tieto čiastkové ciele:

1. Analyzovať existujúce riešenia (NAS, VPS, čistý NixOS, iné self-hosting stacky) a určiť, čím sa LosOS odlišuje a čo neponúka.
2. Navrhnúť architektúru pozostávajúcu z modulov NixOS, z bezstavového koreňového súborového systému, zašifrovaného oddielu `/persist`, bezpečnostného modelu, administrátorského rozhrania a sieťových služieb.
3. Zdôvodniť výber jadra a nastavení zavádzania (`modules/boot.nix`).
4. Vykonať inštaláciu z ISO a prípadne zo siete, overiť inštaláciu vo virtuálnom stroji a na hardvéri.
5. Urobiť základnú konfiguráciu (siete, používatelia, prvé spustenie) a popísať správu nastavení.
6. Prepojiť viacero inštalácií do mesh úložiska a overiť, čo je v súčasnom stave projektu skutočne funkčné a čo nie je dokončené.
7. Vypracovať cenovú ponuku a odporúčania pre nasadenie a prevádzku.

Dôležitým východiskom je úprimnosť o stave projektu. Príručka v `handbook/docs/start/what-is-losos.md` v časti „What it is not“ výslovne hovorí, že systém **nie je dokončený**: chýba trh (market), jedno úložiskové pole naprieč boxmi a podpísaný inštalátor. Táto dokumentácia preto nepopisuje plánované funkcie ako hotové; tam, kde je funkcia rozpracovaná alebo overená len čiastočne, je to uvedené priamo pri nej.

---

## 1. Analýza a porovnanie s existujúcimi systémami

### 1.1 Východiskové požiadavky

Zadanie vyžaduje operačný systém, ktorý je možné nainštalovať na lacný hardvér, spravovať bez priameho prístupu ku konzole, aktualizovať bez zásahu používateľa a ktorý vie spolupracovať s ďalšími inštaláciami. Z toho plynú štyri kvalitatívne požiadavky:

* **Reprodukovateľnosť** – systém musí byť možné zostaviť z deklaratívneho popisu a obnoviť po chybe.
* **Odolnosť voči zmenám** – chyba, útok alebo nešikovná zmena nesmie zostať v systéme natrvalo.
* **Ochrana údajov** – dáta musia byť zašifrované a oddelené od zvyšku systému aj od seba navzájom.
* **Sieťová spolupráca** – box musí vedieť požičať kapacitu iným boxom, ale len za podmienok, ktoré vlastník určí.

Práve kombinácia týchto štyroch požiadaviek odlišuje LosOS od bežných riešení.

### 1.2 Porovnanie s NAS (Synology, QNAP)

Domáci sieťový disk (NAS) je najbližším konkurentom. Podobne ako LosOS ide o malý box s webovým rozhraním, ktorý poskytuje súbory a aplikácie v lokálnej sieti. Zásadný rozdiel je v tom, čo sa stane po spustení systému.

Na klasickom NAS je koreňový súborový systém trvalý. Ak útočník alebo chyba zmení konfiguračný súbor, démon alebo binárku, zmena pretrváva dovtedy, kým ju niekto ručne nevráti späť. V LosOS je koreňový súborový systém `tmpfs`, ktorý sa pri každom štarte znovu zostaví z Nix store. Prežijú iba adresáre výslovne uvedené v `modules/impermanence.nix` a nachádzajú sa na zašifrovanom oddiele `/persist`. Zmena kdekoľvek inde „zmizne“ najneskôr do nasledujúceho reštartu. Reštart pritom nie je výnimka, ale pravidelná údržba: `midnight-reboot.timer` spúšťa reštart každý deň o 00:07 (`Persistent=true`, takže box, ktorý bol vypnutý, to urobí pri najbližšom štarte).

Druhý rozdiel je v transparentnosti. Na komerčnom NAS je väčšina systému uzavretá; v LosOS je možné prečítať si celý zdrojový kód modulov a démona a zostaviť systém z repozitára. Tretí rozdiel je v správe: NAS zvyčajne ponúka shell alebo aspoň rozsiahly administrátorský režim, kým LosOS zámerne žiadny shell neponúka, pretože „nič na boxe ho nepotrebuje“ (`README.md`, `handbook/docs/in-depth/index.md`).

### 1.3 Porovnanie s VPS

Virtuálny privátny server beží v dátovom centre, nie v domácnosti. Jeho disk je vo vlastníctve poskytovateľa a prístup k nemu je cez SSH. LosOS beží v domácej sieti, disk je zašifrovaný a kľúč je v čipe TPM (Intel PTT alebo AMD fTPM), alebo – na stroji bez čipu – uložený v nezašifrovanej podobe na zavádzacom oddiele. Rozdiel je teda v tom, komu dôverujeme: poskytovateľovi VPS, alebo vlastnému hardvéru.

Pre prístup z internetu ponúka LosOS voliteľný master proxy: tunel k VPS, vďaka ktorému box nemusí mať v domácej sieti otvorený žiadny prichádzajúci port. Dokumentácia uvádza, že tunel prichádza do boxu len cez `127.0.0.1`, a preto LAN filter na administrátorských trasách musí slučku (loopback) odmietnuť (`docs/security-model.md`). Porovnanie s VPS teda nie je o tom, že by box nahrádzal server v cloude, ale o tom, že dáta zostávajú doma a ich kľúč je zviazaný so strojom.

Treba pripomenúť aj obmedzenie TPM: kľúč nie je viazaný na merania firmvéru (PCR), pretože box aktualizuje firmvér a zavádzač bez dohľadu a nemá shell, z ktorého by sa dalo zotaviť. Následkom je, že kto odnesie celý box vrátane čipu, k dátam sa dostane. Kto však vytiahne len disk, neprečíta ho.

### 1.4 Porovnanie s čistým NixOS

NixOS umožňuje deklarovať celý systém vo výraze jazyka Nix a zostaviť ho reprodukovateľne. LosOS je v podstate „NixOS s názorom“: všetko, čo treba napísať ručne, už v repozitári je. `handbook/docs/in-depth/index.md` v kapitole „Compared with alternatives“ uvádza: izolácia používateľov, zašifrovaná perzistencia, rast disku, hardening a mesh gating majú vlastné VM testy.

Rozdiel je aj v tom, že čistý NixOS je všeobecný operačný systém – možno naň nainštalovať SSH, ľubovoľné balíky a meniť čokoľvek. LosOS je appliance: konfigurácia sa mení cez administrátorské stránky, ktoré generujú `modules/overrides.nix`, a nasleduje `nixos-rebuild switch`. Niektoré voľby (`losos.targetDrives`, `losos.tpm.enable`, `losos.bios`) sú po inštalácii iba na čítanie, pretože zmena by mohla systém znefunkčniť bez možnosti opravy z príkazového riadku.

### 1.5 Iné self-hosting stacky

Existujú riešenia, ktoré spájajú súbory, kalendáre a kód do jedného balíka. LosOS sa od nich líši tým, že požičiavanie kapacity nie je trvalé, ale viazané na dve podmienky: aktuálny čas musí byť v okne určenom vlastníkom (`losos.cluster.computeWindow`) a box musí byť nečinný (`losos.cluster.idleLoadThreshold`). Neznámy stav sa počíta ako „zaneprázdnený“. Okno môže skončiť skôr kvôli činnosti boxu, ale nemôže sa otvoriť mimo neho. Žiadny z bežných self-hosting stackov túto kombináciu „len vo svojom čase a len keď som nečinný“ neponúka.

### 1.6 Zhrnutie porovnania

| Kritérium | NAS (Synology, QNAP) | VPS | Čistý NixOS | LosOS |
|---|---|---|---|---|
| Umiestnenie | domáci box | dátové centrum | ľubovoľné | domáci mini-PC |
| Správa | web, často aj shell | SSH | príkazový riadok | web, bez shellu |
| Koreň FS | trvalý | trvalý | voliteľné | `tmpfs`, obnovený pri každom štarte |
| Perzistencia | celý disk | celý disk | podľa konfigurácie | iba `/persist`, zašifrovaný |
| Aktualizácia | ručná alebo plánovaná | ručná | `nixos-rebuild` | automatická o 03:00 |
| Oprava chyby | zásah správcu | zásah správcu | zásah správcu | nočný reštart o 00:07 |
| Kľúč disku | zvyčajne na zariadení | u poskytovateľa | podľa konfigurácie | TPM alebo kľúč v initrd |
| Mesh úložisko | nie | nie | možné dopísať | rozpracované (Longhorn) |
| Dostupnosť zdrojového kódu | obmedzená | žiadna | áno | áno (AGPL-3.0-or-later) |

### 1.7 Čo LosOS nie je

Príručka v `handbook/docs/start/what-is-losos.md` a prehľad v `handbook/docs/in-depth/index.md` sa zhodujú v troch bodoch, ktoré treba v dokumentácii zachovať:

* **Nie je to všeobecný server.** Bez shellu nikto nemôže dostať box do stavu, ktorý nikto nezapísal.
* **Nie je to záloha.** Box je jedna kópia. Kto nemôže stratiť dáta, musí mať druhú kópiu; LosOS Cloud ponúka desktopových a mobilných klientov ako jednu z ciest.
* **Nie je dokončený.** Príručka v `what-is-losos.md` v riadku 52 menuje trh, jedno úložiskové pole naprieč boxmi a podpísaný inštalátor ako veci, ktoré ešte len prídu. Iná kapitola (`handbook/docs/in-depth/install.md`) zároveň popisuje podpísané release ISO a test `nix/tests/secure-boot.nix`; pri odovzdaní je preto potrebné vychádzať z konkrétneho release a overiť podpis podľa príručky, nie z predpokladu. Táto dokumentácia ďalej rozlišuje medzi tým, čo je overené testom, a tým, čo je iba deklarovaný zámer.

### 1.8 Metodika analýzy a jej obmedzenia

Porovnanie vychádza z primárnych zdrojov projektu, nie z marketingových materiálov. Pre každé riešenie sa sledovalo sedem kritérií: čo sa stane so systémom po reštarte, kto vlastní dáta, ako prebieha aktualizácia, aká je plocha pre útok, či je možná prevádzka bez internetu, aké sú nároky na hardvér a či je možné systém znovu zostaviť z verejného zdrojového kódu. Podklady boli `handbook/docs/in-depth/index.md`, komentáre v moduloch v `modules/` a testy v `nix/tests/`; kde sa hodnotenie opiera o tvrdenie v dokumentácii, je to v texte uvedené.

Je potrebné pomenovať aj obmedzenia. Nešlo o merací experiment: neboli spustené paralelné inštalácie Synology, QNAP ani komerčného VPS a nevznikli žiadne výkonnostné čísla, ktoré by bolo možné zaradiť do tabuľky. Porovnanie je preto kvalitatívne a vychádza z architektonických vlastností, nie z benchmarkov. Rovnako nie je možné tvrdiť, že by LosOS nahradil NAS vo všetkých prípadoch – chýba mu napríklad podpora RAID v klasickom zmysle a bežný diskový parking, a namiesto toho sa spolieha na LVM a jednu zašifrovanú skupinu zväzkov. Záver analýzy je teda taký, že LosOS je alternatívou pre používateľa, ktorý uprednostňuje obnoviteľnosť a kontrolu nad zdrojovým kódom pred pohodlím uzavretého produktu, nie univerzálnou náhradou všetkých NAS zariadení.

---

## 2. Návrh operačného systému LosOS

### 2.1 Celková architektúra

Box má jednu „prednú bránu“ – nginx – ktorá na `80` a voliteľne na `443` obsluhuje administrátorské stránky na `/`, LosOS Cloud na `/cloud/`, LosOS Git na `/git/`, príručku na `/handbook/` a ďalšie stránky. Za nginxom beží kontrolný démon `lososd` (Rust, `backend/`), ktorý číta a zapisuje nastavenia, spravuje používateľov, spúšťa úlohy a komunikuje s edge serverom. Služby bežia ako systémové jednotky alebo v kontajneroch; súbory a databázy sú v domovských adresároch dátových používateľov na `/persist`.

Sieťová vrstva má dve časti. Lokálna sieť je dôveryhodná po prvom prihlásení; administrátorské rozhranie odmieta prevádzku mimo LAN vrátane prevádzky cez master proxy. Internetová vrstva je voliteľná a realizovaná cez edge VPS, ktorý ako jediný vystavuje verejnú adresu. Synchronizácia siete mesh prebieha medzi boxmi a edge serverom, pričom box sa pripája aktívne – nepotrebuje otvorený prichádzajúci port.

### 2.2 Moduly NixOS

Systém je rozdelený do modulov v adresári `modules/`. Každý modul má úzku zodpovednosť a možno ho testovať samostatne:

| Modul | Zodpovednosť |
|---|---|
| `modules/configuration.nix` | základ: sieť, čas, locale, balíky, používatelia |
| `modules/boot.nix` | zavádzač, jadro, initrd, moduly pre LUKS a TPM |
| `modules/disko.nix` | rozloženie diskov, LVM, LUKS, ext4 so `encrypt` |
| `modules/impermanence.nix` | zoznam adresárov, ktoré prežijú reštart |
| `modules/options.nix` | definícia všetkých volieb `losos.*` |
| `modules/cluster.nix` | lokálny k3s, agent rke2 pre mesh, uzly Longhorn |
| `modules/daemon.nix` | `lososd`, kontrolná rovina boxu |
| `modules/identity.nix` | LosOS Login (Authelia), prihlasovanie osôb |
| `modules/updates.nix` | automatické aktualizácie, GC, reštartovanie |
| `modules/backup.nix`, `modules/recovery.nix` | zálohy a obnova |
| `modules/hardening.nix` | bezpečnostné sprísnenia |
| `modules/installer.nix`, `modules/setup.nix` | inštalátor a sprievodca prvým spustením |
| `modules/cloud.nix`, `modules/repos.nix` | LosOS Cloud a LosOS Git |

Výhodou tohto rozdelenia je, že zmena v jednom module neznamená prepísanie celého systému a že test v `nix/tests/` vie pomenovať presnú časť, ktorú overuje. Moduly sa importujú do konfigurácie `install`, z ktorej sa stavia hotový systém; ISO a edge VPS majú vlastné konfigurácie a importujú len to, čo potrebujú.

### 2.3 Bezstavový koreň a zašifrovaný `/persist`

Koreňový súborový systém je `tmpfs`. Pri každom štarte sa z Nix store znovu vytvorí, takže všetko, čo nebolo výslovne uložené na `/persist`, je po reštarte preč. Zoznam prežívajúcich ciest je v `modules/impermanence.nix`:

* `/nix` – samotný Nix store, aby balíky prežili reštart;
* `/var` – stav služieb (LosOS Cloud, LosOS Git, k3s/rke2), tajomstvá v `/var/secrets`;
* `/etc/ssh` – hostiteľské kľúče;
* `/etc/keys` – zdroj kľúča pre LUKS, aby automatická aktualizácia vedela znovu vložiť initrd;
* `/etc/nixos` – zdroj flake, z ktorého sa dá bez siete znovu zostaviť;
* `/etc/rancher` – identita uzla Kubernetes, najmä `/etc/rancher/node/password`;
* `/etc/credstore.encrypted` s právami `0700` – šifrované tajomstvá (credentials);
* `/home/notshared/data`, `/home/shared/data`, `/home/kindashared/data` – dáta troch domén;
* súbor `/etc/machine-id`.

Dôvod pre `/etc/rancher` je zásadný a v kóde výslovne zdokumentovaný: agent rke2 si pri prvom pripojení vygeneruje `/etc/rancher/node/password` a server si uloží hash kľúča pod názvom uzla. Ak by sa súbor pri reštarte stratil, server by uzol odmietol s „Node password rejected“ a box by bez shellu ticho vypadol zo siete mesh. Podobne ak by sa stratil `/etc/credstore.encrypted`, všetky služby čítajúce tajomstvá by po reštarte zlyhali.

`/persist` je logický zväzok LVM v skupine `persist-vg`, zašifrovaný cez LUKS2 a naformátovaný ako ext4 so zapnutou vlastnosťou `encrypt`, ktorú potrebuje fscrypt. Práve preto sa nepoužíva btrfs – hoci ponúka kompresiu a kontrolné súčty, fscrypt na ňom nefunguje. Zväzok štandardne zaberie 90 % voľného miesta (`losos.storage.fillPercent`); zvyšok je rezerva pre `losos-ctl grow`.

### 2.4 Bezpečnostný model

Bezpečnostný model (`docs/security-model.md`) vymedzuje štyri hranice dôvery: internet → edge, edge → box, LAN → box a `notshared` ↔ `shared`. Kľúčové prvky:

* **Žiadne SSH, žiadne heslo dátových účtov.** `services.openssh.enable = false`. Dáta nie je možné prečítať prihlásením na konzole, pretože NixOS odmietne prihlásiť používateľa bez hesla.
* **Izolácia dátových domén.** Účty `notshared` (uid/gid 1000), `shared` (1001) a `kindashared` (1004) majú vlastné primárne skupiny a domovské adresáre s právami `700`. Pôvodne mali spoločnú skupinu `users` a adresáre `750`, takže sa navzájom čítali; súčasný stav overuje `nix/tests/impermanence.nix` v spustenom VM.
* **Administrátorský token.** `lososd` vygeneruje pri prvom štarte náhodný 64-znakový hexadecimálny token s právami `0600`, ktorý sa nikdy nedostane do Nix store. Na neprevzatom boxe ho prvý volajúci z LAN získa spolu s heslom vlastníka cez `POST /api/setup/claim`. Po prevzatí ho box už nevydá; token sa vytlačí ako „spare admin key“ a funguje, aj keď prihlasovanie nebeží. Strata hesla *a* náhradného kľúča znamená preinštaláciu.
* **Prihlasovanie osôb.** LosOS Login (Authelia) beží na `127.0.0.1:9091` za nginxom na `/auth/`. Heslá sú uložené ako argon2id hash v `/var/lib/losos-identity/users.yml`. nginx sa pred každým `/api/` dotazom pýta Authelie a posiela meno a skupiny ďalej; box dôveruje týmto hlavičkám výlučne zo slučky a s nastaveným `LOSOS_IDENTITY=authelia`.
* **LAN filter.** Trasy administrátora sú dostupné len z LAN. Filter výslovne odmieta podsieť `10.42.0.0/16` (sieť mesh podov) ešte pred povolením `10.0.0.0/8` a odmieta aj požiadavku, ktorej zdrojová adresa je adresou, na ktorú prišla. Voči DNS rebindingu chráni kontrola `Host` a `Origin`.
* **Hardening.** Základná línia je v `modules/hardening.nix`, testovaná v `nix/tests/hardening.nix`; niektoré sprísnenia sú voliteľné.

### 2.5 Administrátorské rozhranie a služby

Administrátorské stránky sú v `admin-ui/`. Hlavná stránka zobrazuje dlaždice aplikácií, kartu úložiska a nástenku widgetov. Nastavenia sú v podstate voľby Nixu: stránka vygeneruje `modules/overrides.nix` a spustí `nixos-rebuild switch`. Z toho plynie niekoľko praktických dôsledkov, ktoré treba v dokumentácii uviesť:

* zmena nastavenia vyžaduje zostavenie, nie reštart služby;
* box je možné znovu zostaviť z repozitára a jedného súboru `overrides.nix`;
* tlačidlo Apply nahrádza celý súbor, takže voľba, ktorú UI nepíše, sa pri ďalšom uložení vráti na predvolenú hodnotu;
* voľby označené ako „Careful“ (`admin.*`, `cluster.*`, `hostName`, `storage.*`, `tls.*`) sa pýtajú na potvrdenie, pretože zlá hodnota môže zanechať box bez možnosti opravy.

Históriu zmien uchováva Git repozitár v `/etc/nixos`: každé Apply, zmena úložiska a továrenský reset je commit s názvom podľa zmenených voľieb a s rozdielom pred/po v tele. S `losos.configRepo.enable` sa konfigurácia synchronizuje aj do súkromného repozitára `<owner>/losos-config` na LosOS Git; reconciler v `lososd` beží každých 30 sekúnd. Tajomstvá sa do repozitára nedostávajú – `overrides.nix` obsahuje iba hodnoty voľieb.

Medzi služby patria LosOS Cloud (súbory, fotky, kalendáre, kontakty a tabule; synchronizácia cez aplikáciu LosOS a klientov WebDAV, CalDAV a CardDAV), LosOS Git (vlastný Git server), príručka na `/handbook/`, editor diagramov na `/diagrams/` a voliteľné veci ako proxy, chat, pošta, kancelársky balík a AI modely. Každá služba má svoj modul a väčšina má aj svoj VM test v `nix/tests/`.

### 2.6 Aktualizácie a sebaoprava

Dva časovače definujú životný cyklus boxu:

* **03:00** – `lososd` najprv presunie `/etc/nixos` na najnovší commit kanála, pričom si ponechá `modules/overrides.nix` a `modules/install-target.nix`. Potom `system.autoUpgrade` zostaví konfiguráciu z `git+file:///etc/nixos#install`. Fragment `#install` je povinný; bez neho zostavenie zlyhá. Ak sa medzi tým zmenil iný súbor v `/etc/nixos`, box si ho ponechá a neaktualizuje – história to oznámi.
* **00:07** – `midnight-reboot.timer` reštartuje box bez ohľadu na stav. Pretože koreň je dočasný, reštart je mechanizmus opravy.

Kanály sú denný, týždenný a mesačný (`channel/daily`, `channel/weekly`, `channel/monthly`); pred verziou 1.0.0 box sleduje denný kanál. Každý posun kanála ukazuje na commit `main`, ktorý prešiel CI vrátane nahratia do binary cache, takže box nezostavuje verziu, ktorá zlyhala kontrolu. Opravy (hotfixy) aplikuje bot do všetkých kanálov v ten istý deň. `nix/tests/invariants.nix` kontroluje kľúčové hodnoty (GC, limit záznamov v boot menu, spôsob odomknutia, fragment `#install`) už pri vyhodnotení, bez zostavovania.

### 2.7 Toky dát a hierarchia kľúčov

Pochopenie toku dát je nevyhnutné pre posúdenie bezpečnostného modelu. Požiadavka na administrátorskú stránku prechádza nginxom, ktorý sa pred každým volaním `/api/` pýta LosOS Loginu (Authelia) a dostáva meno a skupiny; ďalej sú už len hlavičky `Remote-User` a `Remote-Groups`, ktoré `lososd` akceptuje výlučne zo slučky. Pravidlá prístupu k jednotlivým trasám sú v `backend/sections.json` a čítajú ich obe vrstvy – démon aj nginx. Náhradný kľúč cestu cez Autheliu obchádza a overuje sa priamo v démonovi, čo je zámer: má fungovať aj vtedy, keď prihlasovanie nebeží.

Súbor nahraný do LosOS Cloudu putuje do domovského adresára `notshared` na `/persist`; databáza aplikácie je v `/var/lib/losos-cloud`, tiež na `/persist`. Pri zálohe ho `restic` v samostatnej prechodnej (transient) jednotke zašifruje kódovým heslom boxu a až potom odošle do bucketa. Push do LosOS Gitu používa token na slučkovom porte `127.0.0.1:3000`, kde sa hlavičky s identitou nikdy neprijímajú. Zdieľané dáta sú v domove `shared` pod politikou fscrypt, ktorej kľúč je zapečatený v TPM a načítaný len počas povoleného zdieľania.

Kľúče sú teda štyri rôzne veci a netreba ich zamieňať:

| Kľúč | Kde je | Na čo slúži |
|---|---|---|
| Náhodný kľúč LUKS | v hlavičke LUKS2 zapečatený do TPM, alebo v initrd; kópia v `/etc/keys/persist-keyfile` | šifrovanie celého `/persist` |
| Kľúč fscrypt | v správe kľúčov boxu, načítaný iba za behu zdieľania | šifrovanie zdieľaného adresára za behu |
| Admin token | v úložisku credentials démona `lososd`, mimo Nix store | správa nastavení, ekvivalent roota |
| Obnovovací kód | `/var/secrets/losos-recovery-code`, vypisuje ho stránka Backup | šifrovanie záloh a obnova |

Z toho vyplýva praktické pravidlo: strata TPM znamená stratu automatického odomknutia, strata admin tokenu znamená stratu správy, strata obnovovacieho kódu znamená stratu záloh. Žiadny z týchto kľúčov nie je možné získať späť z Nix store, pretože sa tam nikdy nenachádza.

---

## 3. Voľba jadra a zavádzanie

### 3.1 Prečo `linuxPackages_latest`

V `modules/boot.nix` v riadkoch 37 – 44 je voľba zdôvodnená priamo v kóde:

```nix
# Latest upstream kernel. The losos appliance runs on repurposed mini-PCs
# whose NVMe/Wi-Fi/sleep hardware quirks are fixed fastest in mainline, so
# track linuxPackages_latest rather than the nixpkgs default LTS. ...
boot.kernelPackages = pkgs.linuxPackages_latest;
```

Dôvod je hardvér: znova použité mini-PC mávajú špecifiká NVMe, Wi-Fi a režimy spánku, ktorých opravy sa najrýchlejšie objavia v hlavnej vetve jadra. Box sa okrem toho aktualizuje sám – `modules/updates.nix` posúva systém aj nixpkgs – takže voľba zostáva aktuálna bez ručného zásahu. Dôležité je, že voľba je **viazaná na appliance**: `boot.nix` importuje iba konfigurácia `install`. Inštalačné ISO aj edge VPS zostávajú na predvolenom jadre nixpkgs. Toto rozlíšenie je v kóde výslovne uvedené a treba ho v dokumentácii zachovať, aby nedošlo k mylnému záveru, že celý projekt beží na `latest`.

### 3.2 Zavádzač a počet generácií

UEFI používa systemd-boot v ESP, legacy BIOS používa GRUB zapísaný na prvý cieľový disk; v oboch prípadoch zostáva `/boot` rovnaký vfat oddiel. ESP má 500 MiB a každá nočná zostava s novým jadrom doň kopíruje jadro a initrd. Bez limitu by sa ESP za mesiace zaplnil a `nixos-rebuild switch` by zlyhal v kroku zavádzača – na boxe bez shellu by to bolo ťažko zistiteľné. Preto je v `boot.nix` nastavené `boot.loader.systemd-boot.configurationLimit = 5` a pre GRUB `configurationLimit = 5`. Druhú polovicu tvorí `nix.gc` v `modules/updates.nix`; obe strany sú overené v `nix/tests/invariants.nix`.

### 3.3 Initrd, TPM a LVM

`boot.initrd.systemd.enable = true` je tvrdý predpoklad pre odomknutie LUKS pomocou TPM2 a zároveň zabezpečuje čisté spracovanie crypttab pri ceste cez kľúčový súbor. `boot.initrd.systemd.tpm2.enable = useTpm` zapája podporu podľa voľby `losos.tpm.enable`.

Šifrovaný `/persist` leží na logickom zväzku LVM, preto musí byť skupina zväzkov aktivovaná skôr, než sa cryptsetup pokúsi o otvorenie `/dev/persist-vg/persist`. `services.lvm.enable = true` zapája LVM2 za behu a so systemd initrd sa predvolene zapája aj v initrd; disko by pridalo iba moduly jadra, nie službu, takže tento riadok je nevyhnutný.

Zoznam `boot.initrd.availableKernelModules` obsahuje `dm_mod`, `dm-snapshot`, `xhci_pci`, `ahci`, `nvme`, `usb_storage`, `sd_mod`, voliteľne `tpm_tis` a – čo je dôležité pre túto prácu – `virtio_pci`, `virtio_blk` a `virtio_scsi`. Moduly virtio umožňujú, aby **nainštalovaný** systém nabootoval vo VM. Bez nich ISO systém nainštaluje bez problémov (live médium nesie kompletnú sadu inštalačných modulov), ale prvý štart z disku skončí v initrd na „waiting for device /dev/persist-vg/persist“ a v núdzovom shelli, do ktorého sa nikto nedostane. Tento problém bol nájdený reálnou inštaláciou a reštartom pod QEMU/SeaBIOS; `nix/tests/install.nix` ho nevidí, lebo jeho bootovacia časť končí pri GRUB. Na reálnom mini-PC sa tieto moduly nenačítajú, takže ich prítomnosť nič nestojí.

### 3.4 Cesty odomknutia

Existujú dve cesty. Na stroji s TPM 2.0 inštalátor hneď po formátovaní zapečatí kľúč do čipu pomocou `systemd-cryptenroll`. Kľúč nie je na zavádzacom oddiele, disk vyňatý z boxu je nečitateľný a box štartuje bez zásahu. Ten istý náhodný kľúč zostáva aj vnútri zašifrovaného zväzku ako `/etc/keys/persist-keyfile` – ide o zálohu. V initrd sa v tomto prípade žiadne tajomstvo nedeklaruje; `nix/tests/invariants.nix` overuje, že množina je prázdna.

Na stroji bez čipu sa `boot.initrd.secrets` nastaví na `"/crypto_keyfile.bin" = "/etc/keys/persist-keyfile"`, teda kľúč sa vloží do initrd a ocitne sa na nezašifrovanom ESP. Kto získa disk, získa aj dáta. Inštalátor o tom informuje na obrazovke; voľba `losos-ctl install --tpm` spraví z chýbajúceho čipu chybu namiesto tichej inštalácie. Poznámka v kóde vysvetľuje, prečo sa nepoužíva voľba disko `settings.keyFile`: disko by tú istú hodnotu znovu použilo pri formátovaní pred `passwordFile` a `/crypto_keyfile.bin` v tom čase ešte neexistuje.

---

## 4. Inštalácia

### 4.1 Získanie inštalačného média

Inštalátor je možné stiahnuť z najnovšieho release na <https://github.com/dasmatus/losos/releases> (spolu so súborom `.sha256`) alebo zostaviť:

```sh
nix build .#nixosConfigurations.iso.config.system.build.isoImage
```

Médium sa zapíše na USB kľúč; jeho popisok (volume label) je `LOSOS_INSTALLER`. Bootovacia ponuka, UEFI splash a konzolový banner zobrazujú LosOS a značku release. Pod NixOS sa skrýva `ID_LIKE=nixos`.

Existuje aj ISO s úplným uzáverom (`nix build .#losos-disk-iso`), ktoré nesie zostavený systém, holý git mirror repozitára a všetky vstupy flake. Inštalácia potom môže prebehnúť bez siete: `nixos-install` kopíruje uzáver z kľúča a klonuje z `file://…`. Treba ho zostaviť z presne toho commitu, ktorý sa má inštalovať – inak sa cesty v store nezhodujú a inštalátor začne stavať. Toto ISO je príliš veľké na release asset. Pre demo a vývoj slúži predinštalovaný QCOW2 obraz (`nix build .#losos-disk-qcow2`); ten **nemá šifrovanie disku** a neprechádza inštalátorom.

### 4.2 Pred spustením

* **Secure Boot.** Release ISO sú podpísané: UEFI loader je jednotný obraz jadra, initrd a príkazového riadku podpísaný certifikátom LosOS a kontroluje hash systémového obrazu. Firmvér, ktorý dôveruje iba kľúčom Microsoftu, médium odmietne; certifikát z `EFI/losos/` alebo z release stránky treba pridať do `db` vedľa existujúcich certifikátov, nikdy nie namiesto nich. Nainštalovaný box má nepodpísaný zavádzač, preto musí mať Secure Boot vypnutý. Podpis overuje `nix/tests/secure-boot.nix`.
* **UEFI alebo BIOS.** ISO ponúka na bootovacej obrazovke voľbu 1/2/3 (BIOS, UEFI, autodetekcia); bez odpovede do 30 sekúnd nastupuje autodetekcia. UEFI znamená systemd-boot, BIOS znamená GRUB a 1 MiB oddiel BIOS boot na prvom disku. Voľba UEFI vyžaduje, aby sa aj samotný kľúč spustil v režime UEFI, pretože systemd-boot zapisuje záznam do firmvéru. Ak sa kľúč spustil v režime BIOS, inštalátor voľbu UEFI odmietne ešte pred dotykom s diskom. Ponuka je iba na ISO, nie na nainštalovanom systéme.
* **Sieť.** Inštalátor počas behu klonuje flake, preto potrebuje pripojenie. Bez siete čaká a po zapojení kábla pokračuje. Pre Wi-Fi je k dispozícii Alt+F2 a `nmtui`.

### 4.3 Priebeh inštalácie

Po voľbe firmvéru prebieha inštalácia bez výziev. Inštalátor nájde všetky pevné disky, zlúči ich do jednej skupiny LVM `persist-vg`, zašifruje ju cez LUKS, naformátuje `/persist` ako ext4 so `encrypt` a nainštaluje systém. Obrazovka zobrazuje jednotlivé kroky a zvýrazňuje práve prebiehajúci; na konci oznámi úspešnú inštaláciu a po vybratí kľúča a stlačení klávesu reštartuje. Ak inštalácia zlyhá, obrazovka povie, prečo, a stlačenie klávesu odhalí plný výstup s root shellom. Na stroji, kde sa displej nenašiel včas, sa rovnaké hlásenia zobrazia na tty1.

Test `nix/tests/install.nix` overuje, že detekcia nájde tri cieľové disky a preskočí koreň VM, že disko ich zlúči do `persist-vg`, že logický zväzok `persist` je odomknutý ako LUKS a pripojený ako ext4 so zapnutým `encrypt`, že autodetekcia aj obe ručné voľby firmvéru dávajú očakávaný cieľ, že prvý disk má BIOS boot partíciu a ESP a že nainštalovaný GRUB naozaj bootuje pod SeaBIOS. Test `nix/tests/iso-install.nix` ide ďalej a spúšťa skutočný inštalátor z média na prázdny disk a bootuje výsledok; ide o ťažký test (približne 20 GB voľného miesta a desiatky minút bez KVM). Ďalšie testy pokrývajú TPM (`nix/tests/tpm.nix`), sieťové odomknutie (`nix/tests/network-unlock.nix`), zmenu veľkosti (`nix/tests/resize.nix`) a invarianty (`nix/tests/invariants.nix`).

### 4.4 Inštalácia vo virtuálnom stroji

Pre laboratórne overenie je pripravená konfigurácia `docs/vm/losos.conf` pre quickemu:

```sh
# Inštalačné ISO z release umiestni ako losos/losos-installer.iso
quickemu --vm docs/vm/losos.conf
```

Súbor nastavuje 4 jadrá, 8 GiB RAM, 64 GiB disk, UEFI so Secure Boot vypnutým, emulovaný TPM 2.0 (`tpm="on"`) a presmerovanie `8080:80` a `8443:443`. Minimum je 4 GiB RAM a 40 GiB disku; uvedené hodnoty sú vyššie, pretože na boxe bežia dva uzly Kubernetes s LosOS Cloud a LosOS Git a každú noc sa znovu zostavuje na disk, ktorý nesie dáta. Stav TPM zostáva v adresári `losos/` medzi bootmi – pri ceste cez TPM je kľúčové použiť rovnaký stav pri inštalácii aj pri každom ďalšom štarte. Na hostiteľovi sa potom otvorí `http://localhost:8080`.

Ekvivalentný postup s QEMU priamo z príručky:

```sh
mkdir -p tpm
swtpm socket --tpmstate dir=tpm --ctrl type=unixio,path=tpm/sock --tpm2 --daemon
qemu-img create -f raw disk.img 40G
qemu-system-x86_64 -m 4096 -smp 2 -enable-kvm -machine q35 \
  -drive file=losos.iso,media=cdrom,readonly=on \
  -drive file=disk.img,format=raw,if=virtio \
  -nic user,hostfwd=tcp::8080-:80 \
  -chardev socket,id=chrtpm,path=tpm/sock -tpmdev emulator,id=tpm0,chardev=chrtpm \
  -device tpm-tis,tpmdev=tpm0
```

Tri riadky pre TPM sa pridávajú tak pri inštalácii, ako aj pri neskorších bootoch. Bez nich sa box nainštaluje v režime kľúčového súboru; obrazovka o tom povie `unlock: keyfile in the initrd`. Po inštalácii VM vypneme, odstránime riadok s CD a spustíme znovu. Adresa je z hosta dostupná iba cez presmerovanie, preto použijeme `http://localhost:8080`. Práve tu sa uplatnia moduly virtio v initrd z kapitoly 3.3.

### 4.5 Netboot a inštalácia v sieti mesh

Stroj bez USB kľúča je možné zaviesť zo siete:

```sh
nix build .#nixosConfigurations.netboot.config.system.build.netbootImage
```

Výsledok sa sprístupní cez HTTP a iPXE sa nasmeruje na `boot.ipxe`. Inštalácia prebehne s vlastnou konfiguráciou siete mesh, takže boxy zostávajú v súlade. Postup je opísaný v `README.md` a v kapitole Autoprovision príručky. Tento spôsob je vhodný pre viacero strojov naraz, pretože nevyžaduje fyzický kľúč na každom z nich.

### 4.6 Overenie po inštalácii

Po reštarte sa na displeji (alebo na tty1) zobrazí IP adresa a `<hostname>.local`. Administrátorské stránky sú na `http://<ip>/` alebo `https://<host>.local/`; v laboratórnom VM s NAT sa `.local` z hosta zvyčajne nerozlíži, preto sa používa IP adresa. Overenie prebehlo v troch vrstvách:

1. **Zostavenie a vyhodnotenie** – `devenv test` (kontroly pinov, lint, testy v Ruste, vyhodnotenie flake) a `nix build .#checks.x86_64-linux.losos-invariants`.
2. **VM testy** – `devenv shell vm-tests`, prípadne `nix build .#checks.x86_64-linux.losos-install` a `nix build .#checks.x86_64-linux.losos-admin-daemon`. Tieto testy potrebujú `/dev/kvm`; bez neho bežia pod TCG.
3. **Reálny inštalačný a reštartovací cyklus** – popísaný vyššie; práve on odhalil chýbajúce moduly virtio, ktoré čistý VM test nevidí, lebo končí pri zavádzači.

Súbor `docs/development.md` varuje, že `devenv test` nezostavuje balíky ani ISO a nespúšťa VM testy – ide o samostatné opt-in kroky. Pre túto prácu je preto dôležité rozlišovať medzi „prešlo vyhodnotenie“ a „prešla inštalácia“.

### 4.7 Rast disku

`/persist` obsahuje `/nix`, takže priestor časom ubúda. Logický zväzok štandardne berie 90 % skupiny; zvyšok sa uvoľní príkazom:

```sh
losos-ctl grow
```

Príkaz vykoná `lvextend`, `cryptsetup resize` a `resize2fs` v tomto poradí, s pripojeným `/persist`. Keď sa rezerva minie, pridá sa ďalší disk:

```sh
pvcreate /dev/sdX && vgextend persist-vg /dev/sdX && losos-ctl grow
```

Ak už nie je čo získať, príkaz zlyhá. Test `nix/tests/resize.nix` overuje rast vo VM.

### 4.8 Kontrolný zoznam po inštalácii

Na záver inštalácie sa odporúča prejsť týmto zoznamom, ktorý vychádza z postupov v `README.md`, `docs/development.md` a z príručky:

1. **Médium** – skontrolovať, že ISO pochádza z očakávaného release a že kontrolný súčet sedí; overiť, či je firmvér pripravený (Secure Boot vypnutý pre nainštalovaný systém).
2. **Disky** – potvrdiť, že inštalátor našiel všetky určené disky a že sa z nich stala jedna skupina `persist-vg`; skontrolovať, že sa neprepísal disk s testovacím systémom.
3. **Odomknutie** – na obrazovke inštalátora overiť hlásenie o TPM; ak sa zobrazí `keyfile in the initrd`, je jasné, že stroj nemá použitý čip a kľúč je na ESP.
4. **Prvý štart** – po reštarte overiť, že sa zobrazí IP adresa a `<hostname>.local`, že sa načítala administrátorská stránka a že sprievodca zobrazí odtlačok certifikátu zhodný s hodnotou v termináli.
5. **Prevzatie** – nastaviť heslo vlastníka, uložiť si náhradný kľúč mimo boxu a overiť, že sa trasa `/api/setup/claim` po prvom prevzatí už nedá použiť.
6. **Služby** – otvoriť `/cloud/`, `/git/` a `/handbook/` a skontrolovať, že všetky odpovedajú na tej istej adrese ako administrátorské stránky.
7. **Perzistencia** – urobiť zmenu nastavenia, reštartovať box a overiť, že zmena prežila a že sa zároveň vrátili prípadné ručné zmeny mimo zoznamu v `modules/impermanence.nix`.
8. **Testy** – spustiť `devenv test` a vybrané VM testy; poznačiť si, ktoré kontroly sú iba vyhodnotením a ktoré reálne bootujú systém.

Tento zoznam nie je náhradou za automatické testy, ale pomáha odhaliť chyby, ktoré test nevidí – napríklad už spomenuté chýbajúce moduly virtio v initrd.

---

## 5. Základná konfigurácia

### 5.1 Základy v `modules/configuration.nix`

Tento modul definuje hostiteľské meno cez voľbu `losos.hostName`, zapája NetworkManager a mDNS, takže box je v LAN dosiahnuteľný ako `<host>.local`. Voľba mena je krátka (odporúča sa najviac 15 znakov pre NetBIOS/mDNS). Systém zverejňuje `_losos._tcp` na porte 80 s textom obsahujúcim značku release a vlastný názov; zachovaná je aj staršia služba `_workstation._tcp` na porte 9 pre prehliadače siete. Časové pásmo je `Europe/Berlin`, predvolený locale `en_US.UTF-8` s nemeckými lokálnymi nastaveniami pre adresy, menu, telefón a čas.

Základná sada balíkov je malá: `curl`, `git`, `vim`, `htop`, `cryptsetup`. Žiadne overlays: jeden historický overlay pripínal Tahoe-LAFS na Python 3.12 a po prechode nixpkgs na 3.14 sa odstránil. Dôvod je prevádzkový – overlay vyvedie všetky od neho závislé cesty z binary cache a box sa každú noc zostavuje bez dohľadu. Grafika je voliteľná cez `losos.gpu.enable`; zapája `/dev/dri` a ovládače Mesa a VA-API pre hardvérové dekódovanie a kódovanie videa, pričom `enable32Bit = false`, lebo 32-bitová polovica grafického stacku bola na zariadení bez 32-bitových binárok nedosiahnuteľná a tvorila asi 992 MiB z 2,06 GiB uzáveru.

Používatelia sú deklarovaní a vytvárajú sa cez `services.userborn`, takže zmena sa prejaví bez reštartu. Všetci dátoví používatelia majú pevné UID/GID (1000, 1001, 1004), pretože `modules/impermanence.nix` ich pri tvorbe perzistentných adresárov používa číselne – počas `nixos-install` v chroot ešte neexistuje `/etc/passwd`. `system.stateVersion` je `26.11` a po inštalácii sa nemení.

### 5.2 Sprievodca prvým spustením

Prvá stránka po inštalácii je sprievodca (`modules/setup.nix`). Jeho prvý krok je dôveryhodnosť vlastného certifikátu boxu, aby zvyšok nastavenia a všetky neskoršie prihlásenia išli cez HTTPS a prehliadač mohol ponúknuť passkey. Sprievodca zobrazí jeden riadok na vloženie do terminálu, vybraný podľa operačného systému:

```sh
# macOS, Linux
curl -fsSL http://<adresa>/setup/trust.ts | node
# Windows
irm http://<adresa>/setup/trust.ps1 | iex
```

Skripty sú len textové zdroje, ktoré box poskytuje z `/setup/`; odporúča sa ich najprv otvoriť v záložke a prečítať. Skript pridá jeden certifikát do úložísk, ktoré čítajú prehliadače (kľúčenka na macOS, Trusted Root užívateľa na Windows, NSS úložiská pre Chrome a Firefox v Linuxe), len pre aktuálneho používateľa, neinštaluje nič ďalšie, nevyžaduje oprávnenie správcu a vypíše odtlačok SHA-256 certifikátu na porovnanie so stránkou. Telefóny dostanú rovnaký súbor `losos-ca.crt`.

Druhý krok je prevzatie boxu: `POST /api/setup/claim` nastaví heslo vlastníka, urobí z neho prvého administrátora a vydá token. Táto trasa nevyžaduje token, ale prestane fungovať po prvom prevzatí, preto sa box smie nastavovať iba v dôveryhodnej LAN. Kontroluje sa typ tela (`application/json`), `Host` (hostname, `<hostname>.local` alebo IP), `Origin` a konštantný čas porovnania tokenu. Ak ešte nie sú pripravené služby, trasa odpovie `503` s dôvodom a nič nezmení; okno zostáva otvorené.

Heslo musí mať najmenej 12 znakov a obsahovať malé a veľké písmeno, číslicu a symbol. Po prevzatí sa ďalší používatelia prihlasujú na LosOS Login na `/auth/`, každý s vlastným menom a heslom. Administrátor ich spravuje na stránke Používatelia; box odmieta zmeniť vlastníka, vlastný účet a posledného administrátora. Voliteľné pravidlá umožňujú vynútiť dvojfázové prihlásenie a vypršanie hesiel. Náhradný kľúč je vytlačený a slúži ako záloha, keď prihlasovanie nebeží.

### 5.3 Nastavenia a konfiguračný repozitár

Zmeny sa zapisujú do `modules/overrides.nix` a aplikujú sa zostavením. Stránka Advanced vypisuje všetky voľby `losos.*` vygenerované v `nix/options-doc.nix`, ich predvolené a aktuálne hodnoty a editor podľa typu (vypínač, číslo s medzami, výber, text, zoznam). Voľby, ktoré zapisujú iné stránky, sú zobrazené s odkazom na ne, aby existovalo jedno miesto zmeny. Tri voľby z inštalátora sú iba na čítanie. Riadok v `overrides.nix`, pre ktorý box nemá voľbu, sa zobrazí osobitne a blokuje Apply; `lososd` takýto obsah odmietne už na vstupe (`backend/src/options.rs`).

História je Git repozitár v `/etc/nixos`; posledných 40 zmien je viditeľných na stránke History. Ak je zapnutý `losos.configRepo.enable`, konfigurácia sa odosiela do súkromného repozitára `<owner>/losos-config` na LosOS Git. Zmena urobená priamo v klone sa po pushi do repozitára rozpozná, overí sa rovnako ako Apply a spustí sa zostavenie. Rozdielne histórie sa ignorujú s hlásením. Tento mechanizmus je užitočný najmä pre viacero boxov – konfigurácia je verziovaná a nie je viazaná na jeden stroj.

---

## 6. Mesh úložisko a prepojenie inštalácií

### 6.1 Koncept mesh siete

Mesh je sieť boxov za jedným edge serverom. Pripojenie je predvolene vypnuté a ovláda sa tromi prepínačmi: pripojenie do siete mesh, zdieľanie výpočtového výkonu a zdieľanie disku (to tretie je na stránke Market, pretože požičanie disku a jeho predaj sú jedno rozhodnutie). Box bez dosiahnuteľného edge servera nemôže nič zdieľať, bez ohľadu na prepínače.

`lososd` hľadá edge každých 20 sekúnd na dvoch miestach: v LAN cez DNS-SD (`_losos-edge._tcp`, voľba `losos.edge.lan.advertise`) a na nakonfigurovanej adrese `losos.proxy.registrarUrl`. Za kandidáta platí len ten, ktorého `/health` odpovedá. Na LAN bez internetu môže byť edgeom stále zapnutý počítač s modulom edge. Ak box zdieľa disk a desať minút nikto neodpovie, zdieľanie samo vypne a stránka ukáže „Sharing paused“; po minúte odpovedajúceho edge sa znova zapne, pokiaľ používateľ medzitým svojím prepínačom nezasiahol.

### 6.2 Dva klastre Kubernetes

Na jednom boxe bežia dva samostatné uzly Kubernetes, a to zámerne (`modules/cluster.nix`):

| | Lokálny (k3s) | Mesh (rke2 agent) |
|---|---|---|
| Čo beží | aplikácie nainštalované ako `shared` | úložisko Longhorn, zdieľaný výpočet |
| Server | tento box | edge VPS |
| Potrebuje sieť | nie | áno |

Dôvod oddelenia je prevádzkový: agent Kubernetes nemôže štartovať, kým je jeho server nedostupný, a box sa reštartuje každú noc. Keby vlastné služby bežali v klastri mesh, výpadok edge servera cez polnoc by ich odstavil. Preto lokálny k3s beží ako server so statickými podmi a natívnym containerd, kým rke2 agent používa vstavaný containerd na `/run/k3s`. Toto rozdelenie nie je samozrejmé: obe distribúcie pôvodne používali ten istý hardkódovaný socket, takže druhý spustený containerd prvý odpojil. Test `nix/tests/cluster-vm.nix` dnes overuje, že k3s nemá vstavaný containerd, že príznak `--container-runtime-endpoint` je na mieste a že obraz je importovaný do správneho namespace `k8s.io`.

Agent rke2 nesie navyše label `node.longhorn.io/create-default-disk=true`, vďaka ktorému mu chart na edge serveri priradí disk; edge server samotný žiadny taký label nemá a repliky neukladá. Kým je zdieľanie vypnuté, kľúč fscrypt pre adresár `shared` nie je načítaný a adresár je nečitateľný aj pre roota na bežiacom boxe. LUKS chráni disk, keď je box vypnutý; fscrypt ho chráni za behu.

### 6.3 Longhorn a overenie prepojenia

Edge server spúšťa Longhorn v klastri mesh z pripnutého chartu (`losos.edge.cluster.longhornChart`). Zákazky úložiska z trhu čerpajú z triedy úložiska `longhorn`. Longhorn na edge serveri nekontroluje aktualizácie, neodosiela štatistiky a jeho webové UI sa nenasadzuje.

Overenie prepojenia viacerých inštalácií v tomto projekte pozostáva z týchto krokov:

1. **Dva boxy a edge na jednej virtuálnej sieti.** Skript `nix/demo/edge-lan/run.ts` spustí dva boxy a edge; postup je v `nix/demo/edge-lan/CHECKLIST.md`. Prvá časť prebehne bez edge servera: nič sa nenájde, zdieľanie je odmietnuté, lokálne použitie funguje a reštart nič nezmení. Druhá časť s edge serverom: do jedného cyklu skenovania sú oba boxy nájdené, zdieľanie je povolené, po odpojení edge znova odmietnuté a po obnovení opäť povolené.
2. **Registrácia uzla v klastri.** `nix/tests/cluster-vm.nix` spustí VM edge (server rke2) a VM box (k3s server aj rke2 agent). Overuje, že agent sa autentizuje, že jeho kubelet beží na porte 10260 (lokálny kubelet drží 10250), že sa zachoval socket `/run/k3s` a že po odpojení edge servera vlastná aplikácia boxu ďalej slúži a prežije reštart. Test zámerne nečaká na stav `Ready` lokálneho uzla – s `--flannel-backend=none` je sieťovo `NotReady` legitímny stav.
3. **Konfigurácia a prihlásenie v sieti mesh.** `nix/tests/mesh-ci.nix` modeluje edge s frontou úloh a dvoma boxmi; overuje spoluprácu alokácie úloh, ale rke2 tam nie je importovaný – mesh je v tomto teste iba na úrovni brány.

Je nevyhnutné priznať aj hranice overenia. Hlavička `nix/tests/cluster-vm.nix` výslovne hovorí, že test **nepokrýva Longhorn**, taint pre výpočtové okno ani prichádzajúce mesh porty, a že `modules/cluster.nix` dnes žiadne porty pre Longhorn neotvára, hoci ich bude potrebovať niekoľko. Test tiež neoveruje modul `modules/edge.nix` v plnom rozsahu (server je ručný rke2 server) ani registráciu cez registrátor – tá je v `edge/registrar/tests/cluster_join.rs`. Príručka v `handbook/docs/start/what-is-losos.md` navyše hovorí, že **jedno úložiskové pole naprieč boxmi nie je dokončené**. Preto je výsledkom tejto práce overené prepojenie inštalácií na úrovni registrácie uzla a rozhodovania o zdieľaní; plnohodnotné spoločné úložisko naprieč boxmi zostáva rozpracované a nemožno ho v dokumentácii vyhlásiť za funkčné. Záloha kupujúceho na takomto zväzku sa navyše šifruje ešte na jeho boxe cez restic s jeho obnovovacím kódom, pretože požičiavajúci box môže čítať súbory, ktoré mu pristanú v zdieľanom adresári.

### 6.4 Prevádzkové obmedzenia zdieľania

* Výpočet sa prijíma iba vtedy, keď je splnené časové okno a box je nečinný; neznámy stav znamená zaneprázdnený.
* Vypnúť zdieľanie sa dá vždy; na pokus o zapnutie sieťovo závislého zdieľania počas výpadku edge box odpovie kódom 409 s dôvodom.
* Dôvera v edge server a dôvera v obchodovanie sú dve rôzne veci. Pre trh platí iba „oficiálny“ edge, ktorý prejde kontrolou pasu vlastníka, TPM s neporušeným obrazom brány a adries poplatkov LosOS.
* Identita uzla v `/etc/rancher/node/password` musí zostať v zozname perzistencie, inak server po reštarte uzol odmietne.

### 6.5 Príklad nastavenia zdieľania v laboratóriu

Nasledujúci postup zodpovedá laboratórnemu overeniu dvoch boxov a jedného edge servera podľa `nix/demo/edge-lan/CHECKLIST.md`:

1. Na oboch boxoch sa dokončí prvé spustenie a overí sa, že sú v jednej LAN a že každý z nich zobrazuje svoju IP adresu.
2. Na stránke Mesh sa najprv nič neaktivuje; stav „No edge proxy found“ je očakávaný, pretože edge server ešte nie je spustený. Pokus o zapnutie zdieľania musí byť odmietnutý kódom `409` s dôvodom.
3. Spustí sa edge na treťom stroji. Do jedného cyklu skenovania (20 sekúnd) by sa mal v zozname objaviť; `GET /api/edge` vypíše kandidátov, LAN má prednosť.
4. Na každom boxe sa nastaví časové okno (`losos.cluster.computeWindow.start` a `.end`) a prah nečinnosti (`losos.cluster.idleLoadThreshold`). Ak sa box používa, výkon sa nepožičia ani vnútri okna.
5. Zapne sa pripojenie do siete mesh a prípadne zdieľanie disku. Overí sa, že sa v klastri objavili uzly s labelom `node.longhorn.io/create-default-disk=true` a že na edge serveri sa neukladajú repliky.
6. Nasleduje skúška odolnosti: edge sa vypne, box po `losos.proxy.pauseSharingAfter` pozastaví zdieľanie a lokálne služby zostanú dostupné; po obnovení edge sa zdieľanie znova zapne.
7. Reštart boxu musí overiť, že identita uzla z `/etc/rancher` prežila a že sa box do klastra znova pripojil bez zásahu.

Pri tomto postupe sa overuje správanie brány a registrácie, nie plnohodnotné spoločné diskové pole. Posledný bod je kritický: ak by sa identita uzla strácala, box by sa po každom nočnom reštarte odpojil a nikto by to z administrátorských stránok nepoznal okrem hlásenia v histórii.

---

## 7. Zhrnutie cenovej ponuky

Podrobná cenová ponuka je samostatným súborom `maturita/cenova-ponuka.md`. Táto dokumentácia uvádza len jej rozsah, aby sa dala overiť konzistentnosť s technickým riešením:

* **Hardvér** – mini-PC (ideálne s TPM 2.0, 4 jadrá, 8 GiB RAM, 64 GiB disk pre laboratórny stroj; pre produkčné nasadenie podľa počtu služieb), sieťové pripojenie, USB kľúč pre inštalačné médium, prípadne náhradný disk.
* **Softvér** – LosOS je slobodný softvér pod licenciou AGPL-3.0-or-later; cena neobsahuje licenčné poplatky za operačný systém. Náklady predstavujú najmä prácu pri nasadení a prípadné cloudové služby.
* **Voliteľné položky** – edge VPS (ak sa má box sprístupniť z internetu bez otvorenia portu v domácej sieti), S3-kompatibilné úložisko pre zálohy, prípadne platené úložisko z trhu, ktorý zatiaľ nie je spustený.
* **Práca** – príprava média, inštalácia, prvé nastavenie, overenie VM testami, školenie používateľov a odovzdanie dokumentácie.

Cenová ponuka vychádza z konfigurácie `docs/vm/losos.conf`, ktorá je laboratórnym referenčným strojom; pri reálnom nasadení sa kapacity odvíjajú od počtu boxov a služieb.

---

## 8. Nasadenie a prevádzka

### 8.1 Od laboratória k hardvéru

Laboratórne nasadenie využíva quickemu alebo QEMU s emulovaným TPM a presmerovanými portmi. Na reálnom hardvéri sa postupuje podľa kapitoly 4: stiahnuť alebo zostaviť ISO, overiť podpis, zapísať na USB, nastaviť firmvér (Secure Boot vypnutý pre nainštalovaný box, prípadne zapísať certifikát pre ISO), pripojiť sieť, spustiť inštaláciu a otvoriť adresu zobrazenú na displeji. Ak má mini-PC TPM 2.0, inštalátor zapečatí kľúč do čipu a ďalšie štarty sú bez zásahu. Ak nemá, systém nabehne v režime kľúčového súboru s príslušným varovaním; pre produkčné nasadenie sa takýto stroj neodporúča.

Pri nasadení viacerých kusov je výhodnejší netboot s automatickým nasadením (autoprovision), pretože všetky boxy dostanú rovnakú konfiguráciu a nie je potrebný USB kľúč na každý stroj. Každý box má aj tak svoj vlastný token, heslo vlastníka a identitu v klastri.

### 8.2 Bežná prevádzka

Denný režim je automatický: o 00:07 reštart, o 03:00 aktualizácia. Používateľ pracuje cez prehliadač – súbory cez LosOS Cloud, kód cez LosOS Git, nastavenia cez administrátorské stránky. Príručka je dostupná priamo na boxe pod `/handbook/`, takže prevádzka nevyžaduje externé stránky. Pre terminálový prístup existuje klient `losos`, ktorý nepotrebuje SSH: prihlási sa cez LosOS Login a na základe udeleného oprávnenia volá API (`README.md`, `docs/terminal-access.md`).

Zálohy sa nastavujú na stránke Backup. Box ich ukladá do S3-kompatibilného bucketa cez `restic` a šifruje ešte pred odoslaním; heslo repozitára je obnovovací kód boxu. Záloha obsahuje dáta Cloudu a Gitu (databázy sa najprv kopírujú nástrojom SQLite, aby počas kopírovania nedošlo k roztrhaniu), zdieľaný adresár, `overrides.nix`, vzhľad stránok a súbor osôb. Posledných sedem záloh sa ponecháva. Obnova vezme najnovší snapshot, zastaví aplikácie, obnoví súbory a znova zostaví systém.

Ak je box zdieľaný a vypadne edge na dlhšie než nastavený limit, zdieľanie sa pozastaví; lokálne dáta a aplikácie zostávajú nedotknuté. Toto je dôležitý prevádzkový rozdiel oproti riešeniam, kde cloudový výpadok znamená výpadok domácich služieb.

### 8.3 Známe riziká a odporúčania

* **Strata hesla a náhradného kľúča** znamená reinštaláciu, ktorá zmaže disk. Náhradný kľúč treba vytlačiť a uložiť mimo boxu.
* **Zabudnutý kľúč v initrd** – na stroji bez TPM je nezašifrovaný na ESP. Odporúča sa TPM.
* **Nie je to záloha** – box drží jednu kópiu; záloha do externého bucketa je nevyhnutná.
* **Chýbajúce porty pre Longhorn** – podľa `nix/tests/cluster-vm.nix` modul `cluster.nix` dnes neotvára prichádzajúce porty, ktoré by Longhorn potreboval. Nasadenie zdieľania preto treba chápať ako experimentálne.
* **Nedokončené časti** – trh, jedno úložiskové pole naprieč boxmi a – podľa `what-is-losos.md` – podpísaný inštalátor. Pri konkrétnom vydaní treba overiť, čo už platí.
* **Nedostatok pamäte** – dva uzly Kubernetes, LosOS Cloud a Git potrebujú podľa `docs/vm/losos.conf` aspoň 4 GiB, v praxi skôr 8 GiB; test `cluster-vm.nix` počíta s asi 10 GiB RAM a 20 GiB dočasného disku pre dva VM.

### 8.4 Prehľad rizík a opatrení

| Riziko | Prejav | Opatrenie |
|---|---|---|
| Stroj bez TPM | Kľúč v nezašifrovanom initrd na ESP | Použiť mini-PC s TPM 2.0 alebo inštalovať s vedomím rizika |
| Strata náhradného kľúča a hesla | Box bez možnosti prihlásenia sa | Kľúč vytlačiť a uložiť mimo zariadenia |
| Zmena mimo zoznamu perzistencie | Zmena zmizne po nočnom reštarte | Všetky trvalé zmeny robiť cez nastavenia, nie priamo v súboroch |
| Chybná voľba v `overrides.nix` | Box sa po zostavení nepripojí k službám | Použiť stránku History a vrátiť sa k predchádzajúcemu commitu |
| Výpadok edge servera | Zdieľanie sa pozastaví | Lokálne služby bežia ďalej; po obnovení sa zdieľanie obnoví samo |
| Zaplnený ESP | Zostavenie zlyhá v kroku zavádzača | Limit piatich generácií a `nix.gc`, kontrola v `invariants.nix` |
| Nedostatok miesta v `/persist` | Zastavenie služieb a aktualizácií | `losos-ctl grow`, prípadne pridať disk do `persist-vg` |
| Neoverené porty Longhornu | Zdieľané úložisko nemusí byť dosiahnuteľné | Chápať ako experimentálne, sledovať vývoj modulu `cluster.nix` |

Tabuľka zhrnuje riziká uvedené v predchádzajúcich kapitolách a v príručke; neobsahuje nové tvrdenia o funkciách, ktoré by neboli overené v repozitári.

---

## Záver

Projekt ukázal, že NixOS je vhodným základom pre domáci appliance, ktorý sa má sám opravovať a aktualizovať. Kombinácia tmpfs koreňa, zašifrovaného `/persist`, deklarovaných modulov a nočného reštartu dáva systému vlastnosť, ktorú bežný NAS ani VPS neponúka: zmena, ktorá nie je výslovne uložená, neprežije do ďalšieho dňa. Administrácia cez web bez shellu zároveň znižuje plochu pre chyby, ale kladie nároky na dôslednosť pri zmene nastavení a na zálohovanie náhradného kľúča.

Inštalácia bola overená z ISO aj vo virtuálnom stroji s emulovaným TPM; zistil sa pritom konkrétny problém s modulmi virtio v initrd, ktorý bol vyriešený v `modules/boot.nix` a ktorý ilustruje rozdiel medzi testom končiacim pri zavádzači a reálnym reštartom. Základná konfigurácia pokrýva sieť, používateľov, prvé spustenie a správu nastavení cez `overrides.nix`. Prepojenie inštalácií je overené na úrovni objavenia edge servera, registrácie rke2 agenta a odolnosti lokálnych služieb pri výpadku siete mesh; úplné spoločné úložisko naprieč boxmi zostáva podľa príručky nedokončené a dokumentácia to explicitne uvádza.

Prínos práce je teda dvojí: jednak popisuje funkčný a reprodukovateľný postup nasadenia LosOS, jednak vymedzuje hranicu medzi overeným a plánovaným. Pri odovzdaní je potrebné text preniesť do predpísanej šablóny školy, doplniť presný názov školy na titulnej strane a dodržať normu STN 01 6910 a pravidlá jazykovej a administratívnej úpravy záverečnej práce. Elektronická prezentácia je v `maturita/prezentacia.md`, cenová ponuka v `maturita/cenova-ponuka.md`.

---

## Poznámka k úprave textu a odovzdaniu

Text v tomto súbore je technický podklad. Pri jeho prenesení do oficiálneho dokumentu sa musí použiť **predpísaná šablóna školy** a dodržať **STN 01 6910** (úprava písomností) spolu s pravidlami jazykovej a administratívnej úpravy záverečnej práce: jednotné písmo a veľkosti, radenie nadpisov, číslovanie strán, odseky, citácie, zoznam literatúry a požadovaný rozsah 20 – 25 strán bez príloh. Súčasťou kontroly je aj doplnenie presného názvu školy a prípadné doplnenie identifikačných údajov podľa pokynov konzultanta.

Nasledujúce úkony sú **fyzické a administratívne a nie sú súčasťou repozitára**: vypálenie elektronickej prezentácie a textu práce na CD alebo USB nosič, vytlačenie a zviazanie jedného exemplára práce, podpisy, odovzdanie nosiča a vytlačenej práce škole a príprava prezentácie na skúšku. Táto dokumentácia ani žiadny iný súbor v priečinku `maturita/` tieto kroky nenahrádza.

---

## Literatúra a odkazy

**Interné zdroje v repozitári `losos`:**

* `README.md` – prehľad projektu, inštalácia, vývoj.
* `AGENTS.md`, `docs/development.md` – vývojové prostredie, git háky, VM testy.
* `docs/vm/losos.conf` – referenčná konfigurácia VM pre quickemu.
* `docs/security-model.md`, `docs/baseline.md` – bezpečnostný model a hardening.
* `modules/boot.nix` (riadky 37 – 44) – voľba jadra; zavádzač a initrd.
* `modules/configuration.nix` – základná konfigurácia, používatelia.
* `modules/disko.nix`, `modules/impermanence.nix` – diskové rozloženie a perzistencia.
* `modules/cluster.nix` – lokálny k3s, mesh rke2, Longhorn.
* `modules/setup.nix`, `modules/updates.nix`, `modules/options.nix` – prvé spustenie, aktualizácie, voľby.
* `nix/tests/install.nix`, `nix/tests/iso-install.nix`, `nix/tests/tpm.nix`, `nix/tests/invariants.nix`, `nix/tests/impermanence.nix`, `nix/tests/cluster-vm.nix`, `nix/tests/mesh-ci.nix`, `nix/tests/resize.nix` – overovacie testy.
* `nix/demo/edge-lan/CHECKLIST.md`, `nix/demo/edge-lan/run.ts` – postup prepojenia dvoch boxov a edge servera.
* `handbook/docs/start/what-is-losos.md` – čo systém je a čo nie je (riadok 52).
* `handbook/docs/in-depth/index.md` – architektúra a porovnanie s alternatívami.
* `handbook/docs/in-depth/install.md`, `administration.md`, `mesh.md` – inštalácia, správa, mesh.

**Externé zdroje:**

* Príručka LosOS: <https://losos.dasmat.us>
* Repozitár a vydania: <https://github.com/dasmatus/losos/releases>
* NixOS – <https://nixos.org>
* Longhorn – <https://longhorn.io>
* restic – <https://restic.net>
* STN 01 6910 – Úprava písomností (požiadavky školy na úpravu záverečnej práce).
