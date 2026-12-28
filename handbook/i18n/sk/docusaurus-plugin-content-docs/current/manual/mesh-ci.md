---
title: Mesh CI
sidebar_position: 4.65
slug: /manual/mesh-ci
---

# Mesh CI

![Mesh CI: runner tohto boxu a kedy berie úlohy iných boxov, potom behy, jeden zrušený, jeden zlyhal a dva prešli, a hore Spustiť workflow.](@site/docs/img/mesh-ci-sk.png)

Mesh CI je služba siete na zostavovanie. Zostaví, čo pushnete do svojich
repozitárov v [LosOS Repos](losos-repos), podľa workflowov GitHub Actions v
priečinku `.github/workflows/` daného commitu, a boxy vašej siete si úlohy
rozdelia. **Mesh CI** v bočnom paneli ho otvorí na `/ci`.

Mesh CI nerobí kontroly. LosOS Repos kontroluje každý push samo, takže
Mesh CI nič nezapisuje pri commite ani do kontrol pull requestu a workflowy
`pull_request` nespúšťa.

## Kedy je Mesh CI k dispozícii \{#when-mesh-ci-is-there}

Mesh CI existuje len vtedy, keď box zdieľa svoje úložisko so sieťou, do
ktorej sa pripojil (pozrite [režimy úložiska](../types/storage-modes)). So
zdieľaním vypnutým alebo mimo siete nie je v bočnom paneli **Mesh CI** a
žiadny workflow sa nespustí. Behy, ktoré už prebehli, zostávajú na disku a
zobrazia sa znova, keď je Mesh CI opäť zapnuté.

## Behy \{#runs}

Stránka ukazuje najnovšie behy ako prvé: workflow, jeho číslo, čo ho
spustilo (push alebo **Spustiť workflow**), repozitár, commit a
ako dlho trval. Otvorte beh a uvidíte jeho úlohy. Pri každej úlohe je
napísané, kde bežala: **Tento box**, alebo **Sieť** s menom boxu, ktorý ju
prevzal. Vyberte úlohu a prečítate si jej log krok po kroku, s návratovým
kódom každého kroku a výstupmi úlohy.

**Zrušiť beh** zastaví úlohy behu a ich kontajnery sa odstránia.
**Spustiť znova** spustí tie isté workflowy na tom istom commite.

**Spustiť workflow** spustí workflow, ktorý má medzi spúšťačmi
`workflow_dispatch`. Zadajte repozitár ako `vlastník/názov`, vetvu
(predvolenú, ak pole necháte prázdne), stlačte **Nájsť workflowy** a jeden
vyberte.

[Váš vlastný editor](../reference/code-editors.md#in-your-own-editor) vie
navrhovať, čo do workflowu patrí, a označiť, čo Mesh CI nespustí.

![Beh, ktorý prešiel: jeho štyri úlohy, každá s boxom mesh siete, na ktorom bežala, a kroky jednej s výstupom a trvaním.](@site/docs/img/mesh-ci-run-sk.png)

## Kde úloha beží \{#where-a-job-runs}

Úloha ide do siete, kde ju môže prevziať ktorýkoľvek box, ktorý požičiava
svoj runner, okrem prípadov, keď:

- jej `runs-on` uvádza `self-hosted`;
- jej repozitár je súkromný, pokiaľ nie je zapnuté `losos.ci.privateOnMesh`.
  Iný box by videl kód;
- box nemá na dosah žiadny edge.

Vtedy beží na tomto boxe. Úloha, ktorej `runs-on` uvádza `losos-desktop`,
ide namiesto toho na firemný počítač: pozri [Firemné počítače](#company-computers).

## Firemné počítače \{#company-computers}

Počítač s LosOS Desktop pripojený k tomuto boxu (pozri
[Počítače s LosOS Desktop](../types/company-edge.md#losos-desktop-computers))
berie úlohy, ktorých `runs-on` uvádza `losos-desktop` a názov počítača.
Taká úloha čaká na tomto boxe, kým si ju počítač nevyžiada, čo robí každých pár
sekúnd, kým je vo firemnej sieti, a nikdy nejde do meshu.

Firemný počítač nespúšťa shell ani iné akcie. Jeho kroky sú iba tieto,
každý s uvedeným `with:`:

| Krok | `with:` | Čo počítač urobí |
|---|---|---|
| `losos/desktop-status` | | Vypíše svoju verziu, kanál aktualizácií a firemné účty |
| `losos/desktop-update` | | Hneď sa aktualizuje |
| `losos/desktop-reboot` | | Reštartuje sa minútu po skončení úlohy |
| `losos/desktop-channel` | `channel` | Prejde na iný kanál aktualizácií |
| `losos/desktop-lock` | `user` | Zamkne firemný účet |
| `losos/desktop-unlock` | `user` | Odomkne firemný účet |

Čokoľvek iné (`run:`, iná akcia, kontajner, `env:`) úlohu zlyhá skôr, než sa
dostane k počítaču, a počítač zoznam pred každým krokom skontroluje znova.
Výrazy `${{ }}` vo `with:` sa vyhodnotia na tomto boxe. Matica obslúži
viac počítačov:

```yaml
on: workflow_dispatch
jobs:
  update:
    strategy:
      matrix:
        computer: [reception, laptop-7]
    runs-on: [losos-desktop, '${{ matrix.computer }}']
    steps:
      - uses: losos/desktop-update
      - uses: losos/desktop-reboot
```

Úloha, ktorú si jej počítač za deň nevyžiadal, alebo ktorej počítač dve
minúty nič nehlási, skončí chybou.

## Požičiavanie runnera tohto boxu \{#lending-this-boxs-runner}

**Spúšťať úlohy iných boxov** v časti **Runner tohto boxu** určuje, kedy
tento box preberá úlohy od zvyšku siete:

- **Vždy**;
- **V okne výpočtov**, v hodinách nastavených na stránke Sieť (predvolené);
- **Nikdy**. Box naďalej spúšťa vlastné úlohy.

Box berie naraz jednu úlohu. Úloha beží pod účtom `shared` v kontajneri
bez roota, bez prístupu do vlastnej siete boxu či k čomukoľvek inému v LAN.
Dostane najviac `losos.ci.runner.memory` pamäte (predvolene 2 GB) a
`losos.ci.runner.cpus` procesorového času (1,5 jadra), s nízkou prioritou,
takže vlastná práca boxu má prednosť.

## Čo môže workflow používať \{#what-a-workflow-can-use}

Workflowy sa čítajú ako workflowy GitHub Actions, takže väčšina z nich
beží bez úprav:

- `on: push` a `workflow_dispatch`, s filtrami vetiev a značiek.
  Spúšťač `pull_request` nespustí nič;
- úlohy s `needs`, `if`, `strategy.matrix`, `outputs`, `env`, `defaults`
  a `timeout-minutes` a výrazy `${{ }}`;
- kroky s `run` a akcie z `uses`: akcie v JavaScripte, zložené a Docker
  akcie z GitHubu, akcie v repozitári (`./cesta`) a obrazy `docker://`;
- `container` a `services`. Služba je dostupná pod svojím menom aj na
  `localhost` a jej kontrola zdravia prejde skôr, než začnú kroky.

Úloha bez `container` beží vo vlastnom obraze LosOS: bash, bežné nástroje
príkazového riadka, git a curl. `losos.ci.runner.images` priraďuje štítkom
`runs-on` iné obrazy, napríklad
`ubuntu-latest=docker.io/library/ubuntu:24.04`.

Niektoré časti GitHub Actions potrebujú vlastné služby GitHubu a log to
povie tam, kde sa objavia:

- `actions/checkout` nerobí nič: súbory commitu už sú v pracovnom
  priečinku;
- `actions/cache` nič neuchová;
- `secrets` je prázdne, `schedule` sa nikdy nespustí a znovupoužiteľné
  workflowy (`jobs.<id>.uses`) sa odmietnu.

## Artefakty \{#artifacts}

`actions/upload-artifact` uchová súbory pri behu a
`actions/download-artifact` ich odovzdá neskoršej úlohe toho istého behu,
s `name` a `path` ako na GitHube. Súbory vždy skončia na boxe, ktorý beh
spustil, aj keď ich zostavil iný box siete: edge ich drží len dovtedy, kým
si ich ten box nevezme. Stránka behu ich vypíše a každý sa dá stiahnuť ako
`.tar.gz`. Artefakt môže mať najviac 24 MiB, úloha ich môže uchovať 16 a
vymažú sa spolu s behom.

## Zostavovanie s Nixom \{#building-with-nix}

Vlastný obraz LosOS má v sebe Nix so zapnutými flakes, takže krok môže
sám spustiť `nix build`. Krok `losos/nix-build` to urobí a výsledok
uchová ako artefakt behu:

```yaml
- uses: losos/nix-build@v1
  id: site
  with:
    flake: .#site       # predvolené je .#default
    name: site          # artefakt; predvolené je nix-build
- run: ls "${{ steps.site.outputs.path }}"
```

Priečinok sa vráti ako jeho súbory. Výsledok, ktorý je jeden súbor,
napríklad obraz z `dockerTools`, si nechá svoje meno, takže artefakt
obrazu je pripravený pre `podman load`. Na to, čo Nix zostavil, platia
limity artefaktu.

## Kontajnery a pm \{#containers-and-pm}

Box spúšťa a zastavuje kontajnery každej úlohy správcom balíkov
[pm](https://github.com/losos-project/pm), cez vlastný plugin Mesh CI pre
pm. Plugin je podpísaný a pm nenačíta žiadny plugin, ktorý podpísaný nie
je. Spravuje len kontajnery Mesh CI, ktorých mená začínajú na `lci-`, a
odmietne čokoľvek spustiť ako root.

Krok môže tiež zostaviť recept pm akciou `losos-project/pm`:

```yaml
- uses: losos-project/pm@v0
  id: pkg
  with:
    recipe: pkg/build.rhai
    trust: 3f0c…   # verejný kľúč v hex, ktorým je recept podpísaný
- run: ls -l ${{ steps.pkg.outputs.archive }}
```

pm zostaví recept vo vlastnom sandboxe, v pracovnom priečinku úlohy, a výstup
`archive` je balík, ktorý vyrobil. Recept musí byť podpísaný kľúčom z `trust`.
`command: explain` povie, čo by recept urobil, bez zostavenia, a
`permissive: true` odovzdá pm prepínač `--permissive`.

## Nastavenia \{#settings}

Na paneli **Rozšírené**:

- `losos.ci.enable` vypne Mesh CI;
- `losos.ci.privateOnMesh` dovolí úlohám súkromných repozitárov bežať na
  iných boxoch;
- `losos.ci.runner.memory`, `losos.ci.runner.cpus` a
  `losos.ci.runner.images` sú opísané vyššie.
