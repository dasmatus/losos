---
title: Vzhľad a widgety
sidebar_position: 5
slug: /manual/look-and-widgets
---

# Vzhľad a widgety

## Vaša nástenka \{#your-board}

Nástenka na Prehľade pojme najviac 12 widgetov. **Pridať widget** otvorí galériu
s tromi [typmi widgetov](../types/widget-types). Každú dlaždicu môžete
posunúť dopredu alebo dozadu, prípadne ju odstrániť. Widget, ktorý zlyhá,
ukáže chybu vo svojej dlaždici spolu s tlačidlom **Skúsiť znova**. Nástenka
patrí prehliadaču, v ktorom ste ju usporiadali. Iný počítač zobrazuje vlastnú
nástenku. Pridanie vstavaného widgetu alebo widgetu zostaveného z hodnôt
zariadenia na zariadení nič nemení a nič nespúšťa.

![Prehľad s pozadím Príliv a ručne písaným widgetom Greeting na vrchu nástenky.](@site/docs/img/overview-tide-sk.png)

## Nastavenia → Vzhľad \{#settings--look}

Tento panel má každý prihlásený. Pozadie na ňom je len vaše: každý na
zariadení si vyberá vlastné a vaše sa zobrazí v každom prehliadači, kde
sa prihlásite, vrátane LosOS Cloud a LosOS Repos. Zmena platí hneď, ako ju
uložíte, bez nového zostavenia.

![Nastavenia, Vzhľad: pozadia Bez obrázka, Príliv, Mriežka, Súmrak, Pixely a váš vlastný obrázok alebo GIF, posuvník závoja a ručne písané widgety uložené na tomto zariadení.](@site/docs/img/settings-look-sk.png)

- **Vaše pozadie**: každý začína s pozadím Pixely, poľom pomaly sa
  pohybujúcich štvorčekov vo vašej farbe. Môžete si vybrať jeden z troch
  dodaných obrázkov (Príliv, Mriežka, Súmrak), nahrať vlastný GIF, PNG, JPEG
  alebo WebP do 24 MiB, alebo zvoliť Bez obrázka. GIF sa za vašimi stránkami
  prehráva. Ak vaše zariadenie žiada menej pohybu, Pixely aj GIF stoja.
- **Závoj**: kladie farbu stránky cez obrázok, od 20 % do 90 %, aby text
  zostal čitateľný vo svetlej aj tmavej téme.
- **Widgety napísané ručne**: ručne písané widgety uložené na tomto
  zariadení, ktoré vidia ľudia, čo smú meniť vzhľad zariadenia. Každý môžete
  upraviť alebo odstrániť.

## Červená čiara pod ošúchanými frázami \{#the-red-line-under-stock-phrases}

Webové rozhranie používa písmo Slop Sans. Rozpoznáva anglické ošúchané frázy,
napríklad „let that sink in“, a podčiarkne ich načerveno všade, kde sa
objavia: v tom, čo píšete, v správach a pošte od iných aj na stránkach wiki a
fóra, ktoré zverejníte. Robí to samo písmo, takže sa žiadny text nikam
neposiela. Čiara je rada k štýlu, nie pravopisná chyba ani dôkaz o tom, kto
text napísal. Na vytlačených stránkach nie je.

## Písanie widgetu \{#writing-a-widget}

**Napísať**, v galérii alebo na paneli Vzhľad, otvorí editor so súbormi
widgetu, živým náhľadom a kartou Ako to funguje. Náhľad je skutočný
sandboxovaný rámec. Widget dostáva hodnoty a farby zariadenia cez objekt
`losos` opísaný na stránke [Typy widgetov](../types/widget-types#written-by-hand)
a nič iné. Nemá admin kľúč, API ani prístup k stránke okolo seba. Môže
sťahovať z internetu.

Nový widget začína tromi súbormi: `index.html`, ktorý prepája `style.css`
a `app.js`. **Pridať súbor** pridá ďalší, napríklad `data.json`, ktorý
skript načíta cez `fetch`, alebo `dot.svg` pre `<img>`. Editor počas písania
dopĺňa: objekt `losos`, mená hodnôt, farebné premenné zariadenia po `var(--`
a mená vlastných súborov widgetu. Ctrl+Medzerník ponúkne návrhy kdekoľvek
a chyba v skripte dostane červenú čiaru
([Pomoc pri písaní kódu](../reference/code-editors.md)).

![Editor widgetov: súbory a ich kód vľavo, živý náhľad v skutočnom sandboxovanom rámci vpravo a karta Ako to funguje.](@site/docs/img/widget-write-one-sk.png)

:::warning[Vložený kód si najprv prečítajte]
Ručne písaný widget beží v každom prehliadači, ktorý zariadenie otvorí.
Všetko, čo vložíte z internetu, si pred uložením prečítajte, ako hovorí aj
poznámka nad editorom.
:::
