---
title: AI na tomto zariadení
sidebar_position: 3.2
slug: /manual/ai
---

# AI na tomto zariadení

LosOS vie na samotnom zariadení spúšťať jazykové modely. Nič, čo im
napíšete, zariadenie neopustí a nič sa neúčtuje. Jedinou výnimkou, ktorá na
zariadení nebeží a má vlastný prepínač, sú
[opravy pomocou OpenCode](repairs.md). **Hlavný vypínač** v
**Nastavenia → AI** vypne každú funkciu AI. Je **predvolene zapnutý**,
takže nové zariadenie nenaťahuje žiadny model, nespúšťa žiadny a skryje
tlačidlá Spýtať sa AI.

Vypnite hlavný vypínač, aby každú funkciu ovládal jej vlastný prepínač.

![Nastavenia AI so zapnutým hlavným prepínačom vypnutia všetkej AI a zosivenými prepínačmi pre AI v LosOS Office aj experimentálne funkcie pod ním.](@site/docs/img/settings-ai-sk.png)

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
| [Opravy pomocou OpenCode](repairs.md) | `losos.repair.enable` | Zistiť, prečo sa aplikácia alebo služba nespustí; model prevádzkuje OpenCode |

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

Každá AI funkcia na zariadení používa ten istý model, nastavený v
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

## Každú odpoveď dáva zariadenie \{#every-answer-comes-from-the-box}

Spýtať sa AI v LosOS Office, Spýtať sa AI v ostatných aplikáciách aj
pomocníci pre úlohy v LosOS Repos dostávajú odpoveď od vlastného modelu
zariadenia. V prehliadači nič nebeží a do vášho zariadenia sa nič
nesťahuje. Prehliadač, v ktorom ešte zostal malý model zo staršej verzie,
ho zmaže pri ďalšom otvorení LosOS. Pod každou odpoveďou dialóg uvádza
**Odpovedalo sa na boxe**.

## Otázky o LosOS \{#questions-about-losos}

Keď sa pýtate na LosOS alebo na svoje zariadenie, Opýtať sa AI a LosOS Tag
otázku najprv vyhľadajú v tejto príručke. Zariadenie má vlastnú kópiu, takže
to funguje aj bez internetu. Model si prečíta najviac tri krátke časti,
ktoré k otázke patria, a pod odpoveďou sú na ne odkazy v časti **Z
príručky**. V chate sú odkazy v poslednom riadku odpovede.

Zariadenie hľadá najprv v jazyku stránky, potom v ostatných dvoch. Keď v
príručke nič zodpovedajúce nie je, model dostane iba vašu otázku a to, čo
ste mu ukázali.

Model sa môže v niektorom kroku pomýliť. Pred krokom, ktorý sa nedá vrátiť,
napríklad pred vymazaním zariadenia, si prečítajte stránku, na ktorú vedie
odkaz.

## Bez opakovania, a premýšľanie, ak ho chcete \{#no-loops-and-thinking-if-you-want-it}

Taký malý model ako Qwen 3.5 0.8B môže bez prestania opakovať tú istú vetu.
Zariadenie preto kontroluje každú odpoveď, kým sa píše:

- Penalizácia opakovaných slov a zastavovacie značky bránia tomu, aby
  odpoveď len zopakovala otázku.
- Ak sa odpoveď predsa začne opakovať, odreže sa tesne pred opakovanou vetou
  a dialóg to oznámi.

**Premýšľať pred odpoveďou** v Nastaveniach › AI nechá model najprv
premýšľať, s nastavením vzorkovania, ktoré na to odporúča Qwen. Predvolene
je zapnuté. Na malom zariadení je pomalé, preto má premýšľanie strop 512
tokenov, na dvoch jadrách bez grafickej karty asi minútu a pol na odpoveď;
vypnite ho, ak chcete odpovede za pár sekúnd.
Kým premýšľa, dialóg ukazuje **Premýšľa nad tým…**. Ak sa premýšľanie
opakuje alebo prekročí strop, zariadenie ho zastaví a položí tú istú otázku
znova bez premýšľania, takže odpoveď aj tak dostanete.
