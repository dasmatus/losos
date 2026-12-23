---
title: Virtuálne stroje
sidebar_position: 4.5
mdx:
  format: md
---

# Virtuálne stroje

:::note[Zatiaľ nedostupné]
Stroje sa zatiaľ nedajú ponúkať ani objednať, lebo ich v sieti mesh nemá čo
spustiť. Táto stránka opisuje, ako sa budú predávať a bežať. Zadržaná platba
za stroj sa vráti kupujúcemu.
:::

![Panel Mesh na zariadení bez edge; Stroje sú pod Mesh.](@site/docs/img/mesh-none-sk.png)

Zariadenie, ktoré zdieľa svoj disk so sieťou mesh, si v nej môže prenajať
virtuálne stroje a môže hosťovať stroje iných zariadení. Stroj sa predáva po
**replikách**: každá replika je jedna kópia stroja s vlastným diskom, ktorá
mesiac beží na zariadení, ktoré ju hosťuje. Platí sa cez [trh](/in-depth/market.md) a
každý predaj sa delí **na polovicu** medzi vlastníka hosťujúceho zariadenia a
LosOS.

Stroje bežia ako služby Docker Swarm na rootless Docker démone zariadenia,
s diskami importovanými do spoločného úložiska Hivemind mesi cez šifrovanú
overlay sieť `losos-mesh`. Repliky predáva a stroje vytvára `losos-registrar`
na okrajovom serveri; vlastník robí všetko na stránke **Stroje**
v administrácii (v bočnom paneli pod **Mesh**, na adrese `/machines`).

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
| `notOffered`     | Okrajový server nespúšťa stroje (`losos.edgeGateway.vms.enable`).      |

## Čo sa dá spustiť {#what-you-can-start}

| Zdroj             | Čo to je                                                          |
| ----------------- | ----------------------------------------------------------------- |
| LosOS             | Ukážkový disk LosOS, sťahovaný ako kontajnerový obraz a spúšťaný ako služba Swarmu |
| Cloudové obrazy   | Systémy podporované Quickemu, ktoré vydávajú hotový cloudový disk |
| Vlastný QCOW2     | Obraz, ktorý nahráte zo stránky Stroje                            |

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
spustí pri prvom štarte, napríklad na nastavenie kľúča SSH. Registrátor ho
nikdy nevracia späť, pretože môže obsahovať heslo.

### Vlastný QCOW2 {#your-own-qcow2}

Stránka Stroje nahrá súbor QCOW2 priamo na edge gateway a ukazuje priebeh.
lososd ho posiela ďalej bez ukladania do medzipamäte a bez držania svojho
zámku a edge gateway ho kontroluje už počas prenosu:

- musí začínať hlavičkou QCOW2, inak odpovie 415;
- musí sa zmestiť do limitu (`losos.edgeGateway.vms.uploadMaxGiB`, predvolene
  32 GiB), inak 413, a jeho virtuálny disk môže mať najviac 512 GiB;
- musí sa hýbať, pretože minúta bez jediného bajtu prenos ukončí.

Zariadenie si môže ponechať tri obrazy. Každý je uložený na okrajovom serveri
v `/var/lib/losos-registrar/vm-images/` s právami 0600 a každá replika, ktorá
z neho štartuje, ho importuje z jednoúčelovej adresy, ktorú dostanú len stroje
samotného kupujúceho. Replika obrazu dostane disk aspoň taký veľký, aká je
virtuálna veľkosť obrazu. Pri obraze, ktorý potrebuje firmvér UEFI, zaškrtnite
**Štartuje cez UEFI**; Secure Boot je v oboch prípadoch vypnutý.

## Repliky a cena {#replicas-and-the-price}

Hosťujúce zariadenie ponúka stroje s cenou **za repliku na mesiac** a s
počtom replík, ktoré je ochotné spustiť (najviac 50). Kupujúci vyberie systém,
názov, ponuku hostiteľa a počet replík (najviac 10 a nie viac, než má
hostiteľ voľných) a zaplatí faktúru v USDC z peňaženky na paneli Trh.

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

1. vytvorí v sieti mesh priestor štítkov kupujúceho `market-<buyer id>`, ak
   ešte neexistuje;
2. vytvorí jednu službu Docker Swarm na repliku s menom `vm-<order>-0`, `-1` a
   tak ďalej, pripnutú k hosťujúcemu zariadeniu cez jeho štítok uzla
   `losos.dev/appliance`, každú s vlastným diskom, ktorý prípravca zväzkov
   Swarmu naimportuje do spoločného úložiska Hivemind `losos-vm-local`;
3. vytvorí pred replikami jednu službu Docker Swarm na porte 80, publikovanú
   cez vstavaný routing mesh.

Ak je nastavené `losos.edgeGateway.vms.domain`, Traefik na okrajovom serveri
sprístupní túto službu na `https://vm-<order>.<domain>`, rozloženú medzi
repliky, s certifikátom od Let's Encrypt. Bez neho stroje verejnú adresu
nemajú.

Stránka Stroje ukazuje každý stroj so stavom každej repliky (beží, štartuje,
kopíruje disk, pozastavený, zastavený alebo zlyhal) a jeho adresu a kým sa
niektorá replika ešte rozbieha, pýta sa znova každých 15 sekúnd.

**Keď mesiac uplynie**, každá replika sa škáluje na nulu (`replicas: 0`) a jej
miesto sa vráti do ponuky hostiteľa. Disky zostávajú. Obsahujú dáta
kupujúceho a ich odstránenie je rozhodnutím prevádzkovateľa, rovnako ako pri
zväzku objednávky úložiska.

## Hosťovanie strojov {#hosting-machines}

Zariadenie hosťuje stroje, kým je zapojené do siete mesh, zdieľa svoj disk a
má zapnuté `losos.vms.host` (predvolené). Vtedy sa pripája s
`--host-vms true` a edge gateway mu dovolí ponúkať stroje. Na takom
zariadení sa načítajú moduly jadra `kvm-intel`, `kvm-amd`, `tun` a `vhost_net`
a disky replík sú v `losos.edgeGateway.vms.hostPath` (predvolene `/home/shared/vms`),
teda v domovskom priečinku zdieľaného používateľa a vnútri zdieľanej dátovej
domény.

:::warning[Stroje ignorujú výpočtové okno]
Stroje bežia nepretržite. Docker Swarm obmedzenia umiestnenia a prípravca
diskov tolerujú štítok výpočtového okna, pretože stroj kúpený na mesiac sa
nemôže každé ráno zastaviť. Ponúknite len toľko replík, koľko zariadenie unesie popri vlastnej
práci.
:::

### Vnorená virtualizácia {#nested-virtualisation}

Služby strojov potrebujú na hosťujúcom zariadení `/dev/kvm`. Na skutočnom mini-PC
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

`modules/edge-vms.nix` nasadí runtime strojov na Docker Swarm mesh
okrajového servera: obraz QEMU/KVM spúšťaný ako služba Swarmu a importér
diskov, ktorý každý nahraný QCOW2 premení na zväzok v spoločnom úložisku
Hivemind `losos-vm-local`, ktorý disk zviaže až vtedy, keď je jeho služba
umiestnená, a nikdy žiadny nezmaže. Registrátor dostane právo čítať, vytvárať
a meniť služby a zväzky Swarmu.

Pre `domain` nasmerujte na edge gateway záznam DNS so zástupným znakom
(`*.vms.example.net`). Kým sú stroje zapnuté, časový limit čítania na verejnom
vstupnom bode Traefiku je zvýšený na šesť hodín, aby sa veľké nahrávanie
neprerušilo.

## API {#api}

Na zariadení (s Bearer tokenom, za ochranou len pre LAN):

| Cesta                              | Robí                                           |
| ---------------------------------- | ---------------------------------------------- |
| `GET /api/vms`                     | Katalóg, ponuky, účet, stavy strojov           |
| `POST /api/vms/orders`             | `{listing_id, quantity, image, name, user_data?}` |
| `POST /api/vms/listings`           | `{unit_price, capacity}`, za repliku na mesiac |
| `POST /api/vms/listings/close`     | `{listing_id}`                                 |
| `PUT /api/vms/images?name=&efi=1`  | Nahrá QCOW2 (telo je súbor)                    |
| `POST /api/vms/images/remove`      | `{upload_id}`                                  |

Na okrajovom serveri vedľa zvyšku `/market/*`: `GET /market/vm-images`
(verejné, ako ponuka), `POST /market/vms/status`,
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
- Lístok na nahranie sa do curl dostane v dočasnom súbore, nie v príkazovom
  riadku.
- Nič, čo registrátor robí, nezmaže disk kupujúceho.

## Čo nie je pokryté {#not-covered}

- Žiadna konzola v prehliadači, teda žiadne inštalačné ISO a žiadne
  prihlásenie okrem toho, čo nastaví cloud-init.
- Žiadna živá migrácia: replika beží na zariadení, na ktorom bola predaná.
- Žiadne snímky, žiadna zmena veľkosti bežiaceho stroja, žiadna voľba veľkosti
  pri objednávke.
- Testy vo VM nespúšťajú skutočný stroj; testy registrátora prechádzajú
  objednávkou, nahrávaním a vytvorením strojov proti falošnému správcovi
  Swarmu a blockchainu.
