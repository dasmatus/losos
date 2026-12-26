---
title: Virtuálne stroje
sidebar_position: 4.5
mdx:
  format: md
---

# Virtuálne stroje

![Panel Mesh na zariadení bez edge; Stroje sú pod Mesh.](@site/docs/img/mesh-none-sk.png)

Zariadenie, ktoré zdieľa svoj disk so sieťou mesh, si v nej môže prenajať
virtuálne stroje a môže hosťovať stroje iných zariadení. Stroj sa predáva po
**replikách**: každá replika je jedna kópia stroja s vlastným diskom, ktorá
mesiac beží na zariadení, ktoré ju hosťuje. Platí sa cez [trh](/in-depth/market.md) a
každý predaj sa delí **na polovicu** medzi vlastníka hosťujúceho zariadenia a
LosOS.

Každá replika je jedna služba Docker Swarm na hosťujúcom zariadení: kontajner,
v ktorom beží QEMU s KVM zariadenia a nič iné. Jej disk je zväzok Dockeru na
tomto zariadení. Repliky predáva a služby vytvára `losos-registrar` na
okrajovom serveri; vlastník robí všetko na stránke **Stroje** v administrácii
(v bočnom paneli pod **Mesh**, na adrese `/machines`).

Na tej istej stránke je aj stroj, ktorý zariadenie spúšťa pre svojho vlastníka
a v ktorom bežia agenti [T3 Code](/in-depth/t3-code.md).

## Kto to môže používať {#who-can-use-it}

Stroje, na prenájom aj na hosťovanie, sa ponúkajú len zariadeniu, ktoré
zdieľa svoj disk (`losos.sharingMyStorage`). lososd to kontroluje pri každej
požiadavke: zariadenie, ktoré nezdieľa, dostane z `GET /api/vms` odpoveď
`{available: false, reason: "notSharing"}`, každá akcia sa odmietne s kódom
409 a stránka namiesto formulára ukáže jednu sivú vetu.

Prepínač zdieľania disku je na paneli Trh (pozri [Trh](/in-depth/market.md)).
Zapnite ho tam a stránka Stroje ponúkne formulár, len čo sa zmena použije.

Stránka môže uviesť ešte dva dôvody:

| Dôvod            | Význam                                                          |
| ---------------- | --------------------------------------------------------------- |
| `noOfficialEdge` | Žiadny dosiahnuteľný edge gateway neprevádzkuje LosOS, nič sa nepredá. |
| `notOffered`     | Okrajový server nepredáva stroje (`losos.edgeGateway.vms.enable`).     |

## Čo sa dá spustiť {#what-you-can-start}

| Zdroj             | Čo to je                                                          |
| ----------------- | ----------------------------------------------------------------- |
| LosOS             | Ukážkový disk LosOS, sťahovaný ako kontajnerový obraz a spúšťaný ako služba Swarmu |
| Cloudové obrazy   | Systémy podporované Quickemu, ktoré vydávajú hotový cloudový disk |
| Vlastný QCOW2     | Obraz, ktorý nahráte zo stránky Stroje alebo vyberiete zo svojich súborov v LosOS Cloud |

Katalóg je `edge/registrar/vm-images.json`, zabudovaný do registrátora;
prevádzkovateľ ho môže nahradiť cez `--vm-catalogue`. Obsahuje Ubuntu Server
26.04 a 24.04, Debian 13 a 12, Fedora 43 Cloud, AlmaLinux 10, Rocky Linux 10,
CentOS Stream 10, Arch Linux, openSUSE Tumbleweed, Alpine Linux a FreeBSD,
každý z adresy vlastného projektu.

:::note[Nie nainštalované zariadenie]
**Obraz LosOS je ukážkový disk, nie zariadenie.** Je to ten istý
`losos-disk-qcow2`, ktorý vydanie zverejňuje, bez šifrovania disku a bez
bezstavového koreňa (pozri `nix/disk-images.nix`). Štartuje cez UEFI a
potrebuje 4 GiB pamäte, pretože spúšťa služby zariadenia a LosOS Cloud. Úloha
vydania ho zverejní ako kontajnerový obraz a posunie jeho značku `stable`, na
ktorú sa katalóg odvoláva.
:::

**Väčšina zoznamu Quickemu v ponuke nie je.** Tieto systémy existujú len ako
inštalačné ISO a ich inštalácia potrebuje konzolu v prehliadači, ktorú stránka
zatiaľ nemá. Stránka ich vypisuje pod "systémy zatiaľ nie sú v ponuke" spolu s
niekoľkými vynechanými z iného dôvodu (macOS, ktorého licencia povoľuje len
hardvér Apple; Windows, ktoré potrebujú licenciu a konzolu; a niekoľko
systémov, ktorých cloudové obrazy nemajú stálu adresu alebo sú v archíve, ktorý
importér neprečíta).

Cloudový obraz číta **cloud-init**, takže objednávkový formulár prijme
nepovinný dokument `#cloud-config` alebo skript (najviac 16 KiB), ktorý stroj
spustí pri prvom štarte, napríklad na nastavenie kľúča SSH. Formulár navrhuje kľúče
cloud-init [už pri písaní](../reference/code-editors.md). Registrátor ho
nikdy nevracia späť, pretože môže obsahovať heslo.

### Vlastný QCOW2 {#your-own-qcow2}

Stránka Stroje nahrá súbor QCOW2 priamo na edge gateway a ukazuje priebeh.
lososd ho posiela ďalej bez ukladania do medzipamäte a bez držania svojho
zámku a edge gateway ho kontroluje už počas prenosu:

- musí začínať hlavičkou QCOW2, inak odpovie 415;
- musí sa zmestiť do limitu (`losos.edgeGateway.vms.uploadMaxGiB`, predvolene
  32 GiB), inak 413, a jeho virtuálny disk môže mať najviac 512 GiB;
- údaje musia stále prichádzať: po minúte bez jediného bajtu sa prenos zruší.

Zariadenie si môže ponechať tri obrazy. Každý je uložený na okrajovom serveri
v `/var/lib/losos-registrar/vm-images/` s právami 0600 a každá replika, ktorá
z neho štartuje, ho importuje z jednoúčelovej adresy, ktorú dostanú len stroje
samotného kupujúceho. Replika obrazu dostane disk aspoň taký veľký, aká je
virtuálna veľkosť obrazu. Pri obraze, ktorý potrebuje firmvér UEFI, zaškrtnite
**Štartuje cez UEFI**; Secure Boot je v oboch prípadoch vypnutý.

### Obraz z LosOS Cloud {#an-image-from-losos-cloud}

**Z LosOS Cloud** na stránke Stroje vyberie súbor QCOW2 spomedzi vašich
vlastných súborov. Stránka povie, kto bude môcť obraz čítať, a keď súhlasíte,
zariadenie pošle na okrajový server kópiu, pre ktorú platia kontroly uvedené
vyššie. Zariadenie kopíruje vždy jeden obraz a robí to samo, takže stránku
môžete zavrieť. **Zastaviť** kopírovanie zruší a okrajový server zmaže časť,
ktorú už prijal. Hotová kópia sa objaví medzi vašimi ostatnými obrazmi. Súbor v
LosOS Cloud zostane, aký bol, a jeho neskoršie zmeny sa do kópie nedostanú.
Reštart zariadenia alebo prestavba systému, napríklad nočná aktualizácia,
kopírovanie ukončí: potom ho spustite znova.

## Repliky a cena {#replicas-and-the-price}

Hosťujúce zariadenie ponúka stroje s cenou **za repliku na mesiac** a s počtom
replík, ktoré ponúka (najviac 16). Kupujúci vyberie systém, názov, ponuku
hostiteľa a počet replík (najviac 10 a nie viac, než má hostiteľ voľných) a
zaplatí faktúru v USDC z peňaženky na paneli Trh.

Všetky repliky na jednom okrajovom serveri majú rovnakú veľkosť:
`losos.edgeGateway.vms.cpu` vCPU, `memoryMiB` pamäte a `diskGiB` disku (predvolene 1,
2048 a 20), alebo viac, ak to obraz vyžaduje.

**Delenie je pevne 50 %.** Platba za stroj sa drží ako každý iný predaj na
trhu, kým mesiac kupujúceho neskončí, s poplatkom presne vo výške polovice
sumy; ak je hostiteľ príliš dlho offline, kupujúci dostane späť podiel,
ktorý nebol dodaný (pozri
[Zaplatené obdobia a vrátenie peňazí](market.md#paid-periods-and-refunds)).
Na stroje sa nevzťahuje `losos.edgeGateway.market.feeBps` prevádzkovateľa a edge
nevystaví faktúru za stroj s akýmkoľvek iným poplatkom. Pri cene
6,00 USD za repliku na mesiac stoja tri repliky 18,00 USD; vlastník
hosťujúceho zariadenia dostane 9,00 a LosOS si ponechá 9,00.

## Po zaplatení {#after-payment}

Keď edge potvrdí platbu na blockchaine, reconciler registrátora:

1. vyberie každej replike miesto: port na hosťujúcom zariadení a port na
   okrajovom serveri;
2. uloží cloud-init kupujúceho ako tajomstvo Docker Swarmu, ak ho zadal;
3. vytvorí jednu službu Swarmu na repliku s menom `vm-<order>-0`, `-1` a tak
   ďalej, pripnutú k hosťujúcemu zariadeniu cez štítok uzla
   `losos.appliance`. Ten zapisuje sám okrajový server na uzol, ktorého id
   zariadenie poslalo so svojím tokenom, takže žiadne iné zariadenie si
   nemôže privlastniť jeho meno ani jeho stroje.

Pri prvom štarte služba stiahne obraz do svojho zväzku, skontroluje ho,
vytvorí z neho disk stroja a stroj spustí. Stroj, ktorý sa zastaví, sa spustí
znova.

Stroj si na zariadení hneď zaberie celý svoj disk, takže keď ho hosť neskôr
zaplní, nezaberie viac. Predtým skontroluje, či po obraze a disku zostane na
zariadení voľných 8 GiB. Ak nie, stroj sa nespustí a kupujúci dostane peniaze
späť.

Ak je nastavené `losos.edgeGateway.vms.domain`, Traefik na okrajovom serveri
sprístupní port 80 strojov na `https://vm-<order>.<domain>`, rozložený medzi
repliky, s certifikátom od Let's Encrypt. Požiadavky idú vlastným tunelom
hosťujúceho zariadenia na okrajový server, takže zariadenie pre ne neotvára
žiadny port. Bez domény stroje adresu nemajú.

Stránka Stroje ukazuje každý stroj so stavom každej repliky (beží, pripravuje
sa, zastavený alebo zlyhal) a jeho adresu a kým sa
niektorá replika ešte spúšťa, pýta sa znova každých 15 sekúnd.

**Keď mesiac uplynie**, každá replika sa škáluje na nulu (hosťovi sa pošle
signál vypínača a čaká sa 80 sekúnd). Keď je hosť vypnutý, jej miesto sa vráti
do ponuky hostiteľa. Disky zostávajú. Obsahujú dáta kupujúceho a ich
odstránenie je rozhodnutím prevádzkovateľa, rovnako ako pri zväzku objednávky
úložiska.

## Hosťovanie strojov {#hosting-machines}

Zariadenie hosťuje stroje, kým je zapojené do siete mesh, zdieľa svoj disk a
má zapnuté `losos.vms.host` (predvolené). Vtedy sa pripája s
`--host-vms true` a edge gateway mu dovolí ponúkať stroje. Také
zariadenie si obraz, v ktorom stroje bežia, načíta z vlastného úložiska
a disky replík sú zväzky vlastného démona Dockeru siete mesh (`docker-mesh`,
v `/var/lib/losos-docker/mesh`), na šifrovanom dátovom oddiele a mimo súborov
všetkých účtov.

Vypnutie ktoréhokoľvek z týchto nastavení zastaví iba nové prenájmy. Už
prenajaté stroje bežia ďalej a zostanú dostupné, kým sa ich prenájom neskončí.

:::warning[Stroje ignorujú výpočtové okno]
Stroje bežia nepretržite. Ich služby nevyžadujú štítok uzla pre výpočtové okno,
pretože stroj kúpený na mesiac sa nemôže každé ráno zastaviť. Ponúknite len
toľko replík, koľko zariadenie dokáže spustiť popri vlastnej práci: Swarm
odmietne repliku, na ktorú zariadeniu nezostáva pamäť.
:::

### Vnorená virtualizácia {#nested-virtualisation}

Stroje potrebujú na hosťujúcom zariadení `/dev/kvm`. Na skutočnom mini-PC
je to VT-x alebo AMD-V procesora. Zariadenie, ktoré je samo virtuálnym
strojom, potrebuje od svojho hostiteľa **vnorenú virtualizáciu**
(`kvm_intel nested=1` alebo `kvm_amd nested=1` a `-cpu host` v QEMU). Bez nej
môže prevádzkovateľ nastaviť `losos.edgeGateway.vms.useEmulation`, pri ktorom repliky
bežia softvérovo. Naštartujú, ale pomaly, a je to určené na vyskúšanie, nie na
predaj.

## Nastavenie prevádzkovateľa {#operator-setup}

Na okrajovom serveri:

```nix
losos.edge = {
  market.enable = true;   # machines are sold on the market
  cluster.enable = true;  # and run on the mesh
  vms = {
    enable = true;
    domain = "vms.example.net"; # optional: https://vm-<order>.vms.example.net
    # cpu = 1; memoryMiB = 2048; diskGiB = 20; uploadMaxGiB = 32;
    # useEmulation = true;      # only without /dev/kvm on the hosts
  };
};
```

Samotný okrajový server žiadny stroj nespúšťa. Registrátor sa pripája k jeho
démonovi `docker-mesh`, správcovi Swarmu, cez jeho Unixový socket.

Pre `domain` nasmerujte na edge gateway záznam DNS so zástupným znakom
(`*.vms.example.net`). Kým sú stroje zapnuté, časový limit čítania na verejnom
vstupnom bode Traefiku je zvýšený na šesť hodín, aby sa veľké nahrávanie
neprerušilo.

## API {#api}

Na zariadení sú to polia [jeho API](../reference/api.md):

| Pole                               | Robí                                           |
| ---------------------------------- | ---------------------------------------------- |
| `vms`                              | Katalóg, ponuky, účet, stavy strojov           |
| `vmOrder(input: …)`                | `{listing_id, quantity, image, name, user_data?}` |
| `vmListingCreate(input: …)`        | `{unit_price, capacity}`, za repliku na mesiac |
| `vmListingClose(input: …)`         | `{listing_id}`                                 |
| `vmImageRemove(input: …)`          | `{upload_id}`                                  |
| `vmImageCopyStart(input: …)`       | `{path, name, efi?}`, skopíruje súbor volajúceho z LosOS Cloud |
| `vmImageCopy`                      | Ako ďaleko je kopírovanie na zariadení         |
| `vmImageCopyStop(id: …)`           | Zastaví toto kopírovanie alebo skryje skončené |

QCOW2 sa nahráva cez `PUT /api/vms/images?name=&efi=1`, telom požiadavky je
súbor. Prijíma ten istý token ako API.

Na okrajovom serveri vedľa zvyšku `/market/*`: `GET /market/vm-images`
(verejné, ako zoznam ponúk), `POST /market/vms/status`,
`POST /market/vm-images/ticket`, `POST /market/vm-images/remove` a dve cesty
na prenos `PUT /market/vm-images/upload/<ticket>` a
`GET /market/vm-images/fetch/<token>`, ktoré namiesto tokenu nájomníka
prijímajú oprávnenia a naraz zvládnu najviac štyri prenosy.

## Bezpečnostné vlastnosti {#safety-properties}

- Zariadenie, ktoré nezdieľa disk, si stroje nemôže prenajať ani ich
  hosťovať; lososd odmietne skôr, než sa spýta okrajového servera.
- Okrajový server prijme ponuku strojov len od zariadenia zapojeného do siete
  mesh, ktoré hlási, že stroje hosťuje.
- Poplatok z predaja stroja je polovica, zapísaná do faktúry escrow.
- Nahraný obraz je dostupný len cez 64-znakové oprávnenie, ktoré sa zapisuje
  len do diskov samotného kupujúceho; lístok na nahranie je jednorazový a
  platí hodinu.
- Okrajový server uchováva obraz nezašifrovaný. Môže ho čítať jeho
  prevádzkovateľ aj vlastník každého zariadenia, na ktorom beží stroj z neho
  vytvorený.
- Každý, kto smie na zariadení používať stránku Stroje, vidí názvy jeho obrazov
  a môže ich spustiť.
- Obraz z LosOS Cloud pochádza len zo súborov človeka, ktorý oň žiada.
  Okrajový server, ktorý zariadenie spravuje, oň požiadať nemôže. Počas
  kopírovania vidí jeho názov každý, kto smie používať stránku Stroje, a môže
  kopírovanie zastaviť.
- Obraz ide len na okrajový server, ktorý sa zariadeniu preukázal: zariadenie
  pri každom nahrávaní znova overí jeho kľúč TLS.
- Lístok na nahranie sa do curl dostane v dočasnom súbore, nie v príkazovom
  riadku.
- Nič, čo registrátor robí, nezmaže disk kupujúceho.
- Hosť je izolovaný dvakrát: cez KVM a cez kontajner s koreňom len na čítanie,
  v ktorom QEMU nemá žiadnu capability, má vlastný filter systémových volaní a
  používateľa, ktorého nemá žiadny iný proces.
- Hosť sa dostane na internet, ale nie na hosťujúce zariadenie, do jeho domácej
  siete ani k inému stroju. Firewall v sieťovom priestore démona odmietne tomuto
  používateľovi každú súkromnú adresu; prejde len DNS na menné servery
  zariadenia. Ak sa firewall nenačíta, démon sa nespustí.
- Port stroja firewall hosťujúceho zariadenia z miestnej siete neprepustí.
  Dostane sa k nemu len vlastný tunel zariadenia.
- Cloud-init kupujúceho sa na hosťujúce zariadenie dostane ako tajomstvo
  Swarmu, držané v pamäti. Pred vlastníkom zariadenia ho to neskryje, pretože
  ten má prístup k disku aj pamäti stroja: do prenajatého stroja nedávajte nič,
  čo jeho hostiteľ nesmie vidieť.

## Čo nie je pokryté {#not-covered}

- Žiadna konzola v prehliadači, teda žiadne inštalačné ISO a žiadne
  prihlásenie okrem toho, čo nastaví cloud-init.
- Žiadna živá migrácia: replika beží na zariadení, na ktorom bola predaná.
- Žiadne snímky, žiadna zmena veľkosti bežiaceho stroja, žiadna voľba veľkosti
  pri objednávke.
- Dve repliky jednej objednávky sa nemôžu spojiť medzi sebou.
