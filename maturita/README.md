# Maturitný projekt – LINUX, MESH ÚLOŽISKO

Prílohy k maturitnej práci na tému LINUX, MESH ÚLOŽISKO (odbor 2561 M). Identifikačné údaje sú v šablónach ponechané ako zástupné symboly.

## Súbory

| Súbor | Čo to je |
| --- | --- |
| `dokumentacia.paper` | Technická dokumentácia projektu v natívnom formáte LosOS Office (MDX). Otvorí sa v administrácii LosOS Cloud → Office. |
| `dokumentacia.md` | Čitateľná zdrojová verzia tej istej dokumentácie. |
| `prezentacia.slides` | Elektronická prezentácia v natívnom formáte LosOS Office (MDX s komponentmi `<Slide>`). |
| `prezentacia.md` | Čitateľná zdrojová verzia prezentácie (Marp). |
| `cenova-ponuka.md` | Orientačná cenová ponuka hardvéru a softvéru pre reálne nasadenie. |
| `sablona-titulny-list.tmplt` | Šablóna titulného listu v natívnom formáte LosOS Office (MDX, A4 a pravidlá STN 01 6910). |
| `sablona-titulny-list.html` | CSS šablóna titulného listu dokumentácie (A4, pravidlá STN 01 6910). |
| `sablona-obalka-prezentacie.html` | CSS šablóna obalu elektronickej prezentácie (16:9). |

Identifikačné údaje sú v šablónach zástupné symboly; pred odovzdaním ich nahradíš podľa predpisu školy.

## Čo zostáva urobiť mimo repozitára

Repozitár nemôže nahradiť fyzické a administratívne kroky zadania:

1. Preniesť text dokumentácie do predpísanej šablóny školy a upraviť ho podľa STN 01 6910 (typografia, odseky, citácie, číslovanie).
2. Skontrolovať jazykovú a administratívnu úpravu podľa pravidiel školy pre záverečné práce.
3. Vyexportovať prezentáciu z `.slides` do podoby, ktorú škola požaduje na odovzdanie.
4. Vypáliť CD alebo USB s textom práce a príslušnými súbormi.
5. Nechať písomnú časť zviazáť, priložiť zadanie a odovzdať konzultantovi do 22. marca 2027 do 13:00 spolu s produktom.

## Poznámka k overeniu

Test `nix/tests/mesh-storage.nix` (check `losos-mesh-storage`) overuje registráciu dvoch boxov v jednom klastri a označenie ich diskov pre Longhorn. Overenie reálnej replikácie zväzku medzi uzlami v ňom nie je – projekt túto časť zatiaľ neimplementuje (pozri `handbook/docs/start/what-is-losos.md`).
