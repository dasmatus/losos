# Cenová ponuka – nasadenie LosOS (Linux, mesh úložisko)

**Dátum:** 29. 11. 2026  
**Projekt:** Maturitná práca – Linux, mesh úložisko  
**Predmet:** Orientačný rozpočet hardvéru a softvéru pre reálne nasadenie appliance LosOS (2–3 boxy + voliteľný edge VPS)

## Úvod

Táto ponuka je **orientačný odhad nákladov**, nie oficiálna cenová ponuka dodávateľa ani záväzná kotácia. Ceny vychádzajú z bežných maloobchodných cien komponentov a z príkladu katalógu v repozitári (`modules/options.nix:3659`, mini PC x86_64, 16 GB RAM, 1 TB SSD). Skutočná cena sa môže líšiť podľa dodávateľa, regiónu a termínu nákupu.

Špecifikácie vychádzajú z dokumentovaných minimálnych požiadaviek (`handbook/docs/start/install.md:12-25` a `:92-94`): 64-bitový procesor x86_64, UEFI/BIOS, aspoň 4 GiB RAM, disk 40 GiB alebo väčší, TPM 2.0 (Intel PTT / AMD fTPM), USB kľúč 2 GiB alebo väčší a káblové pripojenie na internet. Katalógový príklad používa 16 GB RAM a 1 TB SSD; VM príklad má 4 jadrá, 8 GiB RAM a 64 GiB disk (hodnoty nad minimom, pretože na boxe beží LosOS Cloud a Git a každú noc sa znova zostavuje).

## Položky rozpočtu (BOM)

| Položka | Množstvo | Jednotková cena (EUR) | Zdroj / predpoklad | Celkom (EUR) |
| --- | --- | --- | --- | --- |
| Mini PC – box (x86_64, 16 GB RAM, 1 TB SSD, TPM 2.0, UEFI) | 3 ks | 450,00 | Orientačná cena podľa katalógového príkladu `modules/options.nix:3659`; spĺňa minimum z `install.md:14-19` | 1 350,00 |
| USB kľúč ≥ 2 GiB (inštalačné médium, rezerva) | 3 ks | 8,00 | Predpoklad: najlacnejší kľúč 8 GB v maloobchode; minimum 2 GiB podľa `install.md:21` | 24,00 |
| Sieťový switch 8 portov GbE | 1 ks | 40,00 | Predpoklad: nespravovaný LAN switch pre 3 boxy; káblové pripojenie podľa `install.md:22` | 40,00 |
| Ethernetový kábel Cat6 (cca 2 m) | 3 ks | 5,00 | Predpoklad: jeden kábel na box | 15,00 |
| VPS pre edge (voliteľný, na mesh a vzdialený prístup) | 1 ks (12 mes.) | 60,00 | Predpoklad: najlacnejší VPS s verejnou IP; bez neho možno použiť lokálny edge na jednom PC (`install.md`, mesh docs) | 60,00 |
| Monitor + klávesnica (len pri inštalácii) | 1 sada | 0,00 | Predpoklad: požičané existujúce periférie; po inštalácii box nepotrebuje obrazovku ani klávesnicu (`install.md:24-25`) | 0,00 |
| Softvér: LosOS (NixOS, modul `nixosModules.edge`) | 3 inštalácie | 0,00 | Open source, licencia **AGPL-3.0-or-later** (`README.md:99`, `flake.nix:25`) | 0,00 |
| Softvér: Linux kernel, nginx, systemd, k3s/rke2, Longhorn | 3 inštalácie | 0,00 | Open source, súčasť NixOS / balíčkov; žiadne licenčné poplatky | 0,00 |

## Súčet

| Položka | Suma (EUR) |
| --- | --- |
| **Medzisúčet (vrátane voliteľného VPS)** | **1 489,00** |
| Medzisúčet bez voliteľného VPS (lokálny edge) | 1 429,00 |
| DPH | podľa platnej sadzby a režimu zdanenia |
| **Celkom (vrátane VPS, bez DPH)** | **1 489,00 + DPH** |

Poznámka k DPH: uvedené ceny sú orientačné a **bez DPH**. DPH sa určí podľa platnej sadzby a daňového režimu kupujúceho; v tejto ponuke nie je zámerne vyčíslená.

## Vyhlásenie

Všetky ceny sú **orientačné odhady** zostavené na účely maturitnej práce. Nie sú to oficiálne ceny dodávateľa, nie sú výsledkom dopytu ani cenovou zárukou. Pred reálnym nákupom je potrebné ceny overiť u konkrétneho predajcu. Softvér je slobodný (AGPL-3.0-or-later), preto je jeho cena 0 EUR; náklady naň sa viažu prípadne len na vlastnú obsluhu a infraštruktúru (VPS).

## Zdroje a predpoklady

- `handbook/docs/start/install.md:12-25`, `:92-94` – minimálne hardvérové požiadavky a VM príklad.
- `modules/options.nix:3659` – katalógový príklad (x86_64 mini PC, 16 GB RAM, 1 TB SSD) a orientačná jednotková cena 449,00 EUR.
- `README.md:99`, `flake.nix:25` – licencia AGPL-3.0-or-later.
- `handbook/docs/in-depth/mesh.md`, `handbook/docs/types/storage-modes.md` – zdôvodnenie edge VPS a sieťového pripojenia pre mesh úložisko.
