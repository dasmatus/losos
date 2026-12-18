---
marp: true
theme: default
paginate: true
title: LINUX, MESH ÚLOŽISKO
description: Maturitná prezentácia – LosOS, NixOS, mesh úložisko
---

# LINUX, MESH ÚLOŽISKO

Maturitná práca – elektronická prezentácia

LosOS · NixOS · mesh úložisko · 29. 11. 2026

---

## Zadanie a cieľ

- Cieľ: navrhnúť, nasadiť a overiť appliance postavený na NixOS (LosOS), ktorý vie požičať voľný disk a CPU v meshi.
- Čo treba ukázať: pochopenie architektúry, inštalácia, základná konfigurácia, overenie funkčnosti.
- Povinné prílohy: cenová ponuka hardvéru a softvéru (`cenova-ponuka.md`) a táto prezentácia.
- Výstup: funkčný box + zdokumentovaný postup + obhájenie riešenia.

---

## Prehľad LosOS

- LosOS mení malý počítač, typicky mini-PC, na **appliance**: pripojíš sieť a napájanie, raz nainštaluješ z USB, ďalej iba prehliadač.
- Čo na ňom beží: **LosOS Cloud** (súbory, fotky, kalendáre, kontakty), **LosOS Git**, admin stránky, voliteľný mesh a vzdialený prístup cez edge.
- Správa cez webové rozhranie; po inštalácii box nepotrebuje obrazovku ani klávesnicu.
- Beží výlučne na **x86_64** – nie ARM, nie Apple Silicon.

---

## Prehľad LosOS – čím sa líši od NAS

- **Zabúda, čo nepotrebuje:** koreň systému je tmpfs, pri každom boote sa systém zostaví nanovo; prežijú len dáta, nastavenia a vybrané adresáre na šifrovanom zväzku.
- **Samooprava:** nočný reštart o 00:07, aktualizácia o 03:00; box nemá shell, takže ho nie je možné „rozladiť“.
- **Šifrovanie:** kľúč disku je v čipe TPM 2.0; disk vyňatý z boxu je nečitateľný.
- **Vlastné prihlásenie** (LosOS Login) a náhradný kľúč vytlačený na papieri.

---

## Architektúra NixOS

- Projekt je **flake** s dvoma systémami zo spoločnej sady modulov: `iso` (live inštalátor) a `install` (nainštalovaný appliance); tretí výstup `nixosModules.edge` je pre VPS.
- Všetky voľby žijú v priestore `losos.*` v `modules/options.nix`, predvolené hodnoty v `defaults.nix`; moduly čítajú `config.losos.*`.
- **Impermanence:** `/` je tmpfs, `/persist` je LUKS-šifrovaný ext4; bind-mountuje sa `/nix`, `/var`, `/etc/ssh`, `/etc/keys`, dáta a `machine-id`.
- Čo nie je na zozname pretrvávajúcich adresárov, sa po reboote stratí bez chyby.

---

## Architektúra – riadiaca rovina a záťaže

- `lososd`: root démon v Ruste, jediný zapisovateľ `state.json`, D-Bus `org.losos1` a JSON API na `127.0.0.1:8082`.
- `losos-ctl`: tenká fasáda CLI cez D-Bus; `losos-admin-ui`: React/Tailwind SPA (Bun), nginx jej proxyuje `/api/*`.
- Záťaže: LosOS Cloud a LosOS Git bežia na hostiteľovi; lokálny klaster k3s len pre apky inštalované ako `shared`.
- nginx drží porty 80/443 a smeruje podľa ciest; Traefik otvára LAN porty nainštalovaných apiek.

---

## Kernel a hardening

- `linuxPackages_latest`: nový kernel takmer každú noc do `/nix`; limit 5 generácií a GC bránia zaplneniu disku.
- `hardening.nix` stavia na KSPP: parametre kernela, sysctly, blacklist modulov, sandboxing pre nginx a `lososd`.
- Voliteľné prísnejšie voľby: AppArmor, malloc, nosmt, usbguard; inštalátor ich zapína len tam, kde nič nerozbijú.
- **Secure Boot:** vypnúť alebo pridať certifikát LosOS; TPM2 zapečatí kľúč disku (bez PCR binding, lebo box nemá shell na obnovu).

---

## Inštalácia

- Minimum: x86_64, UEFI/BIOS, **aspoň 4 GiB RAM**, disk **≥ 40 GiB**, TPM 2.0, USB kľúč **≥ 2 GiB**, káblový internet.
- Stiahnuť ISO a `.sha256`, zapísať na USB (balenaEtcher, Rufus v režime DD alebo `dd`).
- Boot z USB → ponuka BIOS / UEFI / autodetekcia (automaticky po 30 s); inštalátor založí šifrovaný zväzok, stiahne systém a uloží kľúč do TPM.
- Po reboote obrazovka zobrazí adresu boxu; tú otvoríš v prehliadači. **Varovanie: inštalácia vymaže všetky pevné disky.**

---

## Základná konfigurácia

- Prvý beh v prehliadači: vytvoriť konto vlastníka, nastaviť sieť a prípadne pripojenie k edge.
- Admin rozhranie: Overview, Storage, Mesh, Settings; prepínač medzi lokálnym úložiskom a meshom.
- Každá zmena je commit v git repozitári `/etc/nixos` a prechádza kontrolou `POST /api/apply` (typy, zakázané `${`, len deklarované kľúče).
- Konfigurácia ide **iba cez admin UI** – na boxe nie je shell.

---

## Mesh úložisko

- Box môže požičať voľný disk a CPU iným boxom; predvolene je to **vypnuté**.
- **Dva klastre:** lokálny k3s (apky `shared`, nepotrebuje sieť) a mesh agent rke2 (Longhorn, zdieľaný výpočet, server na edge VPS). Držať ich oddelene – výpadok edge nesmie vypnúť vlastné služby.
- Longhorn vytvára replikovaný pool naprieč boxmi jedného edge; box z neho môže tiež čerpať priestor.
- Oddelené účty: `notshared` (vlastník), `shared` (mesh), `kindashared` (len lokálna sieť) – navzájom sa nevidia.

---

## Mesh – podmienky a edge

- Zdieľanie vyžaduje dosiahnuteľný **edge**: DNS-SD `_losos-edge._tcp` na LAN alebo adresa `losos.proxy.registrarUrl` na internete; kandidát platí až po odpovedi `/health`.
- CPU sa požičiava len v nastavenom časovom okne (napr. 23:00–00:07) a len keď je box nečinný; neznámy stav znamená „zaneprázdnený“.
- Ak edge 10 minút neodpovedá, box zdieľanie sám pozastaví; po minúte dostupnosti ho znova zapne.
- Voľba „Share with this network's gateways“ používa účet `kindashared`, bez marketu a len s lokálnym gatewayom.

---

## Overovanie

- Skúška v QEMU / virt-manager / VirtualBox alebo cez `quickemu`: 4 jadrá, 8 GiB RAM, 64 GiB disk, UEFI a emulovaný TPM (`swtpm`).
- quickemu presmeruje 8080 → 80 a 8443 → 443; overí sa banner s adresou, prihlásenie a panely Storage / Mesh.
- Automatické testy v `nix/tests`: `tpm.nix`, `impermanence.nix`, `hardening.nix`, `invariants.nix`, `resize.nix`, `plugins.nix`, `iso-boot.py`.
- Kontroly: po reboote prežijú len povolené adresáre; TPM uzamkne disk; sieťové úložisko funguje iba s dostupným edge.

---

## Cenová ponuka

- 3× mini PC (x86_64, 16 GB RAM, 1 TB SSD, TPM 2.0), USB kľúče, switch, káble.
- Voliteľný VPS pre edge; namiesto neho môže edge bežať lokálne na jednom PC.
- Softvér: **0 EUR** – open source, licencia **AGPL-3.0-or-later**; žiadne licenčné poplatky.
- Medzisúčet **1 489,00 EUR + DPH** (bez VPS 1 429,00 EUR + DPH).
- Ceny sú **orientačné odhady**, nie oficiálna kotácia dodávateľa; podrobný BOM v `cenova-ponuka.md`.

---

## Dokumentácia

- Príručka v `handbook/docs` (Docusaurus): inštalácia, prvý beh, storage modes, mesh, architektúra, referencia.
- Kapitoly vychádzajú z konkrétnych modulov a testov, takže tvrdenia je možné spätne dohľadať v kóde.
- Prílohy tejto práce: `maturita/cenova-ponuka.md` (rozpočet) a `maturita/prezentacia.md` (Marp).
- Zdroje použitých čísel: `install.md`, `options.nix`, `README.md`, mesh a storage dokumentácia.

---

## Záver

- NixOS + impermanence + TPM robia z mini-PC bezpečný, samoopravujúci sa appliance bez shellu.
- Mesh úložisko spája boxy cez edge do replikovaného poolu (Longhorn) s prísnym oddelením účtov a časovými oknami.
- Funkčnosť je overená vo VM a automatickými testami; nasadenie je financovateľné podľa orientačnej ponuky.
- Ďalej: trh, jeden storage pool naprieč boxmi, podpísaný inštalátor.
