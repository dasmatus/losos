---
title: Do hĺbky
sidebar_position: 0
sidebar_label: Prehľad
slug: /in-depth
mdx:
  format: md
---

# Do hĺbky

![Prehľad pre Juraja s poslednými súbormi tímu.](@site/docs/img/overview-sk.png)

Zvyšok tejto príručky je pre vlastníka zariadenia. Táto kapitola je pre ľudí,
ktorí LosOS vyvíjajú, prevádzkujú edge alebo pripravujú vydanie: ako časti
spolupracujú, prečo je každá tam, kde je, a ako ich meniť.

LosOS je NixOS appliance pre mini-PC. Beží na ňom LosOS Cloud pre vaše vlastné
súbory a voľné miesto na disku a výkon CPU môže požičiavať do mesh siete
ďalších LosOS zariadení. Nemá SSH ani prihlasovací shell. Spravujete ho
z webovej stránky a aktualizuje sa sám.

Koreňový súborový systém je tmpfs, ktorý sa pri každom štarte vytvorí nanovo.
Prežijú iba adresáre uvedené v `modules/impermanence.nix`, a to na šifrovanom
oddiele `/persist`.

## Stránky {#pages}

- [Inštalácia podrobne](/in-depth/install.md). Inštalačné ISO, Secure Boot, TPM, demo obraz,
  zväčšenie disku.
- [Správa](/in-depth/administration.md). Admin UI, nastavenia, aktualizácie a nočný
  reštart.
- [Mesh](/in-depth/mesh.md). Poskytovanie úložiska a výpočtového výkonu iným
  zariadeniam.
- [Trh](/in-depth/market.md). Predaj disku a CPU, ktoré zariadenie už poskytuje.
- [Virtuálne stroje](/in-depth/virtual-machines.md). Prenájom strojov v mesh
  a hosťovanie strojov iných zariadení.
- [Modely AI](/in-depth/ai-models.md). Požičiavanie pamäte modelom rozdeleným
  medzi zariadenia a platba za ich odpovede po tokenoch.
- [Formát aplikácií](/in-depth/app-format.md). Jeden súbor Compose na
  aplikáciu, spustený ako stack na Dockeri účtu notshared: čo s ním zariadenie
  urobí a ako ho nainštalovať.
- [Docker pre každý účet](/in-depth/docker.md). Docker bez roota pre každý
  účet, spustený vlastným používateľom, ku ktorému sa dostane len lososd, a
  Swarm medzi zariadeniami.
- [Zväzky Dockera na viacerých boxoch](/in-depth/docker-volumes.md). Dáta
  služby v kópiách na spárovaných boxoch, takže sú tam, aj keď je box vypnutý.
- [Vytvoriť s AI](/in-depth/widget-builder.md). Jazykový model na zariadení
  napíše widget alebo aplikáciu podľa opisu a zariadenie ich skontroluje a
  vyskúša.
- [Edge gateway](/in-depth/master-proxy.md). Prístup k zariadeniu z internetu bez
  otvorenia portu.
- [Federácia edge](/in-depth/edge-federation.md). Vlastný edge v LAN, preposielaný cez oficiálne.
- [Webová stránka edge](/in-depth/edge-web-ui.md). Stránka na `/manage/`, z ktorej firemný edge spravuje svoje zariadenia.
- [Jedna adresa na prihlásenie pre všetky zariadenia](/in-depth/edge-sign-in.md). Stránka `/sign-in` na edge, ktorá človeka presmeruje na zariadenie s jeho účtom.
- [Diagramy](/in-depth/diagrams.md). Editor diagramov na `/diagrams/`: nekonečné
  plátno kariet a šípok v súboroch JSON Canvas, upravované spolu, s LosOS
  Cloud a kartami strojov.
- [Hardening](/in-depth/hardening.md). Predvolený základ zabezpečenia a voliteľné
  prepínače.
- [Hodnotenie štartu](/in-depth/boot-assessment.md). GRUB počíta pokusy novej
  generácie a sám sa vráti k poslednej dobrej.
- [Binárna cache](/in-depth/binary-cache.md). Kde sú zostavené balíky a čo si
  cache LosOS kam ukladá.
- [TPM a kľúč disku](/reference/tpm.md). Čo čip robí a čo chýba zariadeniu,
  ktoré ho nemá.
- [Bezpečnostný model](/reference/security-model.md). Čo je a čo nie je chránené.
- [Architektúra](/in-depth/architecture.md). Ako jednotlivé časti spolupracujú.

## Porovnanie s alternatívami {#compared-with-alternatives}

LosOS je NixOS appliance pre mini-PC, nie univerzálny server. Tabuľka ho
porovnáva so systémami, ktoré si ľudia
na to isté najčastejšie vyberajú. Stĺpec LosOS
vychádza výlučne z tohto repozitára: koreňový `README.md`, [Čo je
LosOS](/start/what-is-losos.md), [bezpečnostný
model](/reference/security-model.md) a `modules/cluster.nix`. Ostatné stĺpce
popisujú všeobecný dizajn jednotlivých produktov, nie konkrétnu verziu. **Ide o
kvalitatívne porovnanie dizajnu, nie o benchmark**: nič sa
nemeralo a alternatívam sa nepripisujú vlastnosti ani čísla viazané na
konkrétnu verziu.

| Rozmer | LosOS | Neupravený NixOS | TrueNAS SCALE | Proxmox VE | OpenMediaVault | Synology / QNAP | Ubuntu Server |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Základ a model aktualizácií** | NixOS appliance zostavený z flake; aktualizuje sa sám, každú noc reštartuje o 00:07 a aktualizuje sa o 03:00. Nočný reštart je jeho spôsob samoopravy. | Deklaratívny systém NixOS; appliance by ste si museli zostaviť sami a spúšťať `nixos-rebuild`. | NAS distribúcia založená na Debiane s vlastným modelom vydaní a aktualizácií. | Virtualizačná platforma založená na Debiane s vlastným modelom vydaní a aktualizácií. | NAS distribúcia založená na Debiane s vlastným mechanizmom aktualizácií. | Appliance OS spravovaná dodávateľom, aktualizovaná cez jeho rozhranie. | Univerzálna distribúcia Ubuntu aktualizovaná bežnými balíčkovými nástrojmi. |
| **Koreňový súborový systém** | tmpfs, pri každom štarte zostavený úplne nanovo; prežijú iba uvedené adresáre na šifrovanom oddiele `/persist`. | Predvolene perzistentný koreň; bezstavovosť by ste museli vybudovať. | Predvolene perzistentná inštalácia na disku. | Predvolene perzistentná inštalácia na disku. | Predvolene perzistentná inštalácia na disku. | Predvolene perzistentná inštalácia vo vnútornom úložisku. | Predvolene perzistentná inštalácia na disku. |
| **Správa** | Webové admin stránky na `<host>.local`, dostupné iba z LAN. | Predvolene žiadne rozhranie; nastavuje sa zo shellu. | Webové rozhranie. | Webové rozhranie. | Webové rozhranie. | Webové rozhranie dodávateľa. | Príkazový riadok; predvolene žiadne webové admin rozhranie. |
| **SSH / prihlasovací shell** | Žiadny, zámerne: nič na zariadení ho nepotrebuje. | Dostupné, podľa potreby zapnuté. | Dostupné (SSH je voliteľná služba). | Shell a SSH na hostiteľovi. | Dostupné (SSH je voliteľná služba). | Voliteľné SSH; bežná správa ide cez rozhranie dodávateľa. | Shell je hlavné rozhranie; SSH je zvyčajne zapnuté. |
| **Zdieľané alebo replikované úložisko** | LosOS Cloud (synchronizuje ho aplikácia LosOS) a LosOS Repos na hostiteľovi; voliteľný disk pre mesh od používateľa `shared`, replikovaný cez Hivemind cez šifrovanú overlay sieť Docker Swarmu `losos-mesh`. | Čokoľvek nainštalujete; predvolene nič. | Úložisko NAS založené na ZFS. | Úložisko pre obrazy VM; zdieľanie je voliteľné. | Zdieľané priečinky NAS. | Zdieľané priečinky NAS. | Predvolene žiadna služba úložiska; pridáte si ju sami. |
| **Voľná kapacita pre mesh** | Áno, voliteľné a obmedzené: voľný disk a CPU sa požičiavajú iba v časovom okne, ktoré určí vlastník, a iba keď je zariadenie nečinné; Docker Swarm mesh sa pripája k edge alebo beží v LAN kvôli spoločnému úložisku Hivemind a výpočtovému výkonu. | Nie je to zabudované; mohli by ste si to napísať sami. | Nie. | Nie. | Nie. | Nie. | Nie. |
| **Cieľový hardvér** | Malý alebo už používaný mini-PC; UEFI; uprednostňuje sa TPM 2.0, ale funguje aj bez neho, so slabšou ochranou kľúča. | Akýkoľvek stroj podporovaný NixOS. | Hardvér triedy server/NAS (x86). | Serverový hardvér x86 s podporou virtualizácie. | Malý hardvér x86 alebo ARM. | Zariadenia dodávateľa (appliance). | Univerzálne servery a cloudové inštancie. |
| **Licencia / náklady** | AGPL-3.0-or-later; slobodný softvér, hardvér dodáte vy. | Open source; bez licenčného poplatku. | Open source; bez licenčného poplatku. | Open-source jadro; voliteľná platená podpora. | Open source; bez licenčného poplatku. | Komerčné zariadenie; OS sa dodáva s hardvérom. | Open source a slobodné; voliteľná platená podpora. |

## Čo to nie je {#what-it-is-not}

- Nie je to univerzálny server. Shell zámerne chýba.
- Nie je to záloha. Kópie `/persist` uchovávajte inde.
- Nie je to hotové.
