---
title: Nastavenia a voľby
sidebar_position: 3
---

# Nastavenia a voľby

Každé pole na paneloch nastavení zapisuje jednu voľbu v Nix opise
zariadenia (`losos.*`). Túto tabuľku použite, keď chcete niečo, čo panely
neponúkajú. Každá voľba z nej je v **Nastavenia → Rozšírené**, ktoré hodnotu
skontroluje pred použitím. Z terminálu tie isté voľby mení klient `losos`
cez zariadenie, s tými istými kontrolami:

```sh
losos options get cache.local.maxSize
losos options set cache.local.maxSize 16g
losos options unset cache.local.maxSize   # späť na predvolenú hodnotu
```

Žiadny súbor Nixu sa pre to needituje.
[Správa](/in-depth/administration.md#settings) ich opisuje úplne.

## Na paneloch \{#on-the-panes}

| Panel        | Pole                        | Voľba                                               | Predvolene              |
| ------------ | --------------------------- | --------------------------------------------------- | ----------------------- |
| Sieť         | Názov                       | `losos.hostName`                                    | `losos`                 |
| Sieť         | Šifrovať pripojenie         | `losos.tls.enable`                                  | zapnuté                 |
| Sieť         | Dostupné aj mimo domova     | `losos.edgeGateway.tunnel.enable`                                | vypnuté                 |
| Sieť         | Adresa edge                 | `losos.edgeGateway.registrarUrl`                    | nenastavené (mDNS)      |
| Obchod       | LosOS Repos                 | `losos.repos.enable`                                  | zapnuté                 |
| Obchod       | LosOS Cloud, dni v koši     | `losos.cloud.trashDays`                             | 30                      |
| Obchod       | LosOS Repos, nastavenia pre všetkých | `losos.repos.site.*` | ako ho dodáva LosOS Repos |
| Úložisko     | Použiť rezervu…             | zväčší disk do rezervy, rezerva je `losos.storage.fillPercent` | 90 %  |
| Mesh         | Pripojiť sa k sieti mesh    | `losos.cluster.enable`                              | vypnuté                 |
| Mesh         | Požičiavať toto zariadenie, kým spím | `losos.cluster.shareCompute`               | vypnuté                 |
| Mesh         | Hodiny                      | `losos.cluster.computeWindow.{start,end}`           | nenastavené             |
| Trh          | Zdieľať disk tohto zariadenia so sieťou mesh | `losos.sharingMyStorage`           | vypnuté                 |
| Hardvér      | Grafika                     | `losos.gpu.enable`                                  | vypnuté                 |
| Zabezpečenie | Obmedziť programy, ktoré komunikujú so sieťou (AppArmor) | `losos.hardening.apparmor` | zapnuté         |
| Zabezpečenie | Prísnejšia správa pamäte    | `losos.hardening.malloc`                            | vypnuté                 |
| Zabezpečenie | Polovičný procesor na uzavretie úniku medzi úlohami (bez SMT) | `losos.hardening.nosmt` | vypnuté         |
| Zabezpečenie | Ignorovať neskôr pripojené USB zariadenia (USBGuard) | `losos.hardening.usbguard` | vypnuté            |
| AI           | Vypnúť všetku AI            | `losos.ai.disable`                                  | zapnuté                 |
| AI           | Spýtať sa AI v LosOS Office | `losos.ai.office.enable`                            | zapnuté                 |
| AI           | Spýtať sa AI v ostatných aplikáciách | `losos.assistant.enable`                   | vypnuté, experimentálne |
| AI           | Stavať s AI                 | `losos.builder.enable`                              | vypnuté, experimentálne |
| AI           | LosOS Tag                   | `losos.tag.enable`                                  | vypnuté, experimentálne |
| AI           | LosOS Reviewer              | `losos.ai.review.enable`                            | vypnuté, experimentálne |
| AI           | Rozdelenie úloh             | `losos.ai.issues.enable`                            | vypnuté, experimentálne |
| AI           | Hlasový agent v hovoroch    | `losos.calls.agent.enable`                          | vypnuté, experimentálne |
| AI           | Zoskupovanie tvárí na fotkách | `losos.cloud.photos.faces`                        | vypnuté, experimentálne |

## Mimo panelov \{#not-on-the-panes}

| Čo                                   | Voľba                              | Predvolene                                 |
| ------------------------------------ | ---------------------------------- | ------------------------------------------ |
| Odkiaľ prichádzajú aktualizácie      | `losos.configRepo.upstream.url`, `.branch` | `https://github.com/dasmatus/losos.git`, `main` |
| Či sa zariadenie vôbec aktualizuje   | `losos.configRepo.upstream.enable` | zapnuté                                    |
| Čo zostavuje nočná prestavba         | `losos.upgradeFlakeUri`            | `git+file:///etc/nixos#install`, vlastný repozitár zariadenia |
| Základný hardening                   | `losos.hardening.enable`           | zapnuté                                    |
| Režim odomykania disku               | `losos.tpm.enable`                 | podľa toho, čo našiel inštalátor           |
| UEFI alebo BIOS                      | `losos.bios`                       | podľa toho, čo našiel inštalátor           |
| Disky                                | `losos.targetDrives`               | podľa toho, čo našiel inštalátor           |
| Platnosť certifikátu                 | `losos.tls.validityDays`           | 730                                        |
| Prah nečinnosti pre požičiavanie CPU | `losos.cluster.idleLoadThreshold`  | 0,25 na jadro                              |
| Binárna cache                        | `losos.cache.substituters`         | `http://127.0.0.1:8787` (proxy na požiadanie cez GHCR)         |
| Veľkosť lokálnej kópie cache         | `losos.cache.local.maxSize`        | `8g`                                        |
| Kto môže z webovej stránky čítať `/setup/state.json` | `losos.setup.finderOrigins` | stránka find na edge LosOS     |

![Panel Rozšírené, kde sa upravujú voľby, ktoré nie sú na iných paneloch, každá skontrolovaná pred stlačením Použiť.](@site/docs/img/settings-advanced-sk.png)

## Pravidlá, ktoré panely vynucujú \{#rules-the-panes-enforce}

- Názov tvoria písmená, číslice a pomlčky, na začiatku aj na konci je
  písmeno alebo číslica, najviac 63 znakov.
- Port je medzi 1024 a 65535.
- Hodiny sú dva časy v 24-hodinovom formáte, `HH:MM`, v časovom pásme
  zariadenia. Okno môže prechádzať cez polnoc.
