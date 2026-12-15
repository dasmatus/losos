---
title: AI na tomto zariadení
sidebar_position: 3.2
slug: /manual/ai
---

# AI na tomto zariadení

LosOS vie na samotnom zariadení spúšťať jazykové modely. Nič, čo im
napíšete, zariadenie neopustí a nič sa neúčtuje. **Hlavný vypínač** v
**Nastavenia → AI** vypne každú funkciu AI. Je **predvolene zapnutý**,
takže nové zariadenie nenaťahuje žiadny model, nespúšťa žiadny a skryje
tlačidlá Spýtať sa AI.

Vypnite hlavný vypínač, aby každá funkcia nasledovala svoj vlastný
prepínač.

## Čo dnes funguje \{#what-works-today}

**Spýtať sa AI v LosOS Office** je funkcia, ktorá funguje. Keď je hlavný
vypínač vypnutý, je predvolene zapnutá. Vybraný text v dokumente alebo
prezentácii môže ísť vlastnému modelu zariadenia a odpoveď môže nahradiť
výber.

## Experimentálne \{#experimental}

Každá iná funkcia AI je experimentálna. Zostane vypnutá, kým ju
nezapnete, a nemusí fungovať. Každá má na tom istom paneli vlastný
prepínač:

| Funkcia | Voľba | Čo to je |
|---|---|---|
| Spýtať sa AI v ostatných aplikáciách | `losos.assistant.enable` | Cloud, Mail, Poznámky, Diagramy, Chat a Git |
| Stavať s AI | `losos.builder.enable` | Editor widgetov a Vaše aplikácie |
| LosOS Tag | `losos.tag.enable` | Asistent `@LosOS` v chate |
| LosOS Reviewer | `losos.ai.review.enable` | Komentáre k pull requestom v LosOS Repos |
| Rozdelenie úloh | `losos.ai.issues.enable` | Rozdeliť a zhrnúť úlohy v LosOS Repos |
| Hlasový agent v hovoroch | `losos.calls.agent.enable` | Pridať LosOS do hovoru v prehliadači; zapne aj LosOS Tag |
| Zoskupovanie tvárí na fotkách | `losos.cloud.photos.faces` | Zoskupiť tváre na fotkách v LosOS Cloud |

Požičiavanie pamäte tohto zariadenia rozdeleným modelom je v
**Nastavenia → Trh** (`losos.inference.lend.enable`). Tiež je
experimentálne a predvolene vypnuté.

Zariadenie stiahne a spustí model len vtedy, keď je skutočne zapnutá
funkcia, ktorá ho potrebuje. Keď je hlavný vypínač zapnutý, nič sa
nenaťahuje.

Z terminálu tie isté prepínače:

```sh
losos options get ai.disable
losos options set ai.disable false
losos options set ai.office.enable true
losos options set builder.enable true   # experimentálne
```

`losos options set ai.builder.enable` je to isté ako `builder.enable`.

## Jeden model pre každú funkciu \{#one-model-for-every-feature}

Každá AI funkcia na zariadení sa pýta toho istého modelu, nastaveného v
`losos.ai.model`. Predvolene (`auto`) si ho zariadenie vyberie podľa svojej
pamäte pri každom štarte:

| Pamäť | Model | V pamäti |
| --- | --- | --- |
| Menej ako 8 GiB | Qwen 3.5 0.8B (`qwen3.5:0.8b`) | asi 0,9 GB |
| 8 GiB a viac | Qwen 3.5 2B v 4 bitoch (`qwen3.5:2b-q4_K_M`) | asi 2,1 GB |

Oba majú licenciu Apache License 2.0, čítajú obrázky a volajú nástroje.
Malý sa zmestí na zariadenie so 4 GiB popri LosOS Cloud a LosOS Repos,
ale viac sa mýli; model 2B odpovedá správne oveľa častejšie. Zariadenie si
svoj model stiahne raz a po načítaní zostane v pamäti, takže žiadna
funkcia nečaká, kým sa načíta model inej. Keď model pomenujete, zostane
pevný na akomkoľvek zariadení. Spoločné je aj kontextové okno,
`losos.ai.contextTokens`.

```sh
losos options set ai.model qwen3.5:4b
```
