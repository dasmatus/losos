---
title: Šablóny dokumentov
sidebar_position: 4.65
slug: /manual/office-templates
---

# Šablóny dokumentov

Obchod v časti **Aplikácie › Šablóny** ponúka šablóny LosOS Office pre
listy a odborné práce, každú upravenú podľa národnej normy alebo podľa
príručky, ktorú v danej krajine od pisateľov vyžadujú. **Inštalovať** uloží
kópiu (`.tmplt`) do priečinka **Templates/&lt;krajina&gt;** vo vašom LosOS
Cloud, kde ju otvorí LosOS Office. Opätovná inštalácia ponechá vašu kópiu,
takže vaše úpravy šablóny sa nikdy neprepíšu. Šablóny sú súčasťou boxu;
zoznam ani inštalácia nesiahajú nikam mimo neho.

## Listy a žiadosti

| Šablóna | Krajina | Úprava |
|---|---|---|
| Business letter, DIN 5008 Form B | Nemecko | A4; hlavička 45 mm; adresové pole 85 × 45 mm, 20 mm zľava a 45 mm zhora, s poznámkovou zónou 17,7 mm; informačný blok od 125 mm; okraje 25 mm vľavo a 20 mm vpravo; značky na skladanie na 105 a 210 mm, značka na dierovanie na 148,5 mm; vec tučne bez slova „Betreff“; dátum 2026-12-14. |
| Business letter, DIN 5008 Form A | Nemecko | Ako forma B s hlavičkou 27 mm: všetko pod ňou o 18 mm vyššie, značky na skladanie na 87 a 192 mm. |
| Letter, ÖNORM A 1080 | Rakúsko | Hlavička 25 mm; ľavý okraj 24 mm; miesto a dátum vpravo, mesiac slovom; vec bez označenia o dva riadky nižšie; medzera medzi odsekmi asi polovica veľkosti písma; čísla strán v tvare „- 2 -“. |
| Úradný list, STN 01 6910 | Slovensko | Okraje 25 mm vľavo, aspoň 15 mm vpravo, aspoň 25 mm hore; stojaté písmo 12 bodov, jednoduché riadkovanie, do bloku; odvolávacie údaje s tabulátormi na 5, 9 a 13,5 cm; dátum 14. 12. 2026; vec tučne; podpis v pravej polovici; prílohy a rozdeľovník pod ním. |
| Žiadosť občana, STN 01 6910 | Slovensko | List osoby úradu: odosielateľ hore, adresa úradu, miesto a dátum, vec, podpis. |
| Obchodní dopis, ČSN 01 6910 | Česko | Ľavý a pravý okraj 25 mm; jednoduché riadkovanie, do bloku; odvolacie údaje; vec tučne bez bodky; oslovenie ukončené čiarkou. |
| Business letter, block format | USA | US Letter; okraje jeden palec; každý riadok od ľavého okraja; jednoduché riadkovanie s prázdnym riadkom medzi odsekmi; miesto na podpis. |
| Memo | USA | US Letter; riadky To, From, Date a Subject; bez oslovenia a pozdravu. |
| Business letter, UK | Spojené kráľovstvo | A4; všetko od ľavého okraja; otvorená interpunkcia; dlhý dátum (14 December 2026); „Yours sincerely“ alebo „Yours faithfully“. |

## Odborné práce

| Šablóna | Krajina | Úprava |
|---|---|---|
| Záverečná práca, STN ISO 7144 | Slovensko | A4; vľavo 35 mm (25 mm a 10 mm na väzbu), inde 25 mm; 12 bodov, riadkovanie 1,5, do bloku; titulný list sa počíta, ale nečísluje; kapitoly 1, 1.1, 1.1.1, každá kapitola prvej úrovne na novej strane; literatúra podľa STN ISO 690. |
| Závěrečná práce, ČSN ISO 7144 | Česko | A4; okraj na väzbu 35 mm, vonkajší 15 mm, horný 25 mm, dolný 20 mm; 12 bodov, riadkovanie 1,5; literatúra podľa ČSN ISO 690. |
| Student paper, APA 7 | USA | US Letter; okraje jeden palec; dvojité riadkovanie; Times New Roman 12 bodov; číslo strany vpravo hore na každej strane; tučná titulná strana na stred; zarážka pol palca; References. |
| Paper, MLA 9 | USA | US Letter; okraje jeden palec; dvojité riadkovanie; priezvisko a číslo strany vpravo hore; namiesto titulnej strany hlavička na prvej strane; Works Cited. |

Univerzita alebo úrad môže mať k norme vlastné pravidlá; ak sa líšia,
platia tie ich. Čísla v tabuľkách sú súčasťou úvodných údajov každej
šablóny (`page:`, `headings:` a pri listoch `letter:`), takže kópiu možno
upraviť.

## Bloky listu

Šablóna listu umiestňuje adresové okienko, informačný blok a riadok
odosielateľa blokmi `<LetterPart part="…">`. Kde je ktorý, určuje kľúč
`letter:` šablóny, meraný od okraja papiera, takže adresa pri tlači v
mierke 100 % padne do okienka obálky DL alebo C6/5. Značky na skladanie a
dierovanie sú na strane nakreslené a tlačia sa pri ľavom okraji.

## Zdroje

Samotné normy predávajú národné inštitúcie (DIN, Austrian Standards,
ÚNMS SR, ÚNMZ/ČAS). Rozmery vyššie vychádzajú z týchto verejných zhrnutí:

- DIN 5008 a DIN 676: Haufe Akademie, *DIN 5008*; Forum Wirtschaftsdeutsch,
  *Die Anschrift gemäß DIN 676*; bavorský AGO, príloha 2 (forma A a B).
- ÖNORM A 1080: OMC, *Layoutgestaltung nach ÖNORM A 1080*.
- STN 01 6910: *STN 01 6910 Pravidlá písania a úpravy písomností* (zhrnutie
  zmien normy); *Normalizovaná úprava písomností*, učebný text k revízii z
  roku 2023.
- ČSN 01 6910: Ústav pro jazyk český AV ČR, *Otázky a odpovědi k ČSN 01 6910
  (2014)*; *Formální úprava dopisu dle normy*, učebný text.
- Listy a memá v USA: Purdue OWL, *Basic Business Letters*.
- Listy v Spojenom kráľovstve: UsingEnglish, *Business letter format*;
  University of Twente, *English style guide: closing lines*.
- APA 7: APA Style, *Student paper setup*. MLA 9: MLA Handbook, 9. vydanie,
  podľa zhrnutí univerzitných písacích centier.
- Záverečné práce: STN ISO 7144 a ČSN ISO 7144; smernica Masarykovej
  univerzity 9/2014; pokyny slovenských univerzít k záverečným prácam
  (Žilina, Prešov).
