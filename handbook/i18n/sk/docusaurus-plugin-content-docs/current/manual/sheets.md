---
title: LosOS Sheets
sidebar_position: 4.7
slug: /manual/sheets
---

# LosOS Sheets

LosOS Sheets je tabuľka, ktorá je zároveň databázou. V LosOS Cloude
na `https://<adresa>/cloud/files` vyberte v ponuke **Nové** položku **Nový zošit**; otvorí sa na
`/sheets` s novým zošitom vybratým. Vyhľadávanie v boxe nájde LosOS Sheets a
vaše zošity podľa mena. Úprava v tabuľke je zápis do databázy a ostatní
ju uvidia, keď tabuľku nabudúce načítajú.

![LosOS Sheets s otvoreným zošitom "Household budget" na liste "Costs"; karty pásu Súbor, Domov, Upraviť, Vložiť, Formát, Dáta, Zobrazenie a Pomoc sú nad mriežkou so stĺpcami Item (text), Qty (number), Price (number) a Subtotal (formula), šiestimi riadkami nákladov a riadkom Total, vedľa sú prázdne stĺpce E a F. Vybraná je bunka Subtotal prvého riadku a Formulačný riadok ukazuje =Qty*Price.](@site/docs/img/sheets-grid-sk.png)

## Zošity, listy a stĺpce

Zošit je jeden databázový súbor vo formáte SQLite, uložený v
`/var/lib/losos-sheets`. Každý list v ňom je skutočná SQL tabuľka: stĺpce sú
typované polia a riadky sú záznamy. Pole môže byť `text`, `number`,
`boolean`, `date`, `formula`, `mdx` alebo `any`. Názvy, ktoré poliam dáte, sú len
dáta; SQL stĺpce mají vygenerované názvy, aby sa z názvu nemohol stať príkaz.

Zošity na zariadení číta a zapisuje databázový engine od firmy Turso. Beží
priamo v LosOS Sheets a firme Turso nič neposiela. Zošit, ktorý staršia
verzia vytvorila pomocou SQLite, sa prevezme, keď ho LosOS Sheets prvýkrát
načíta. Starý súbor zostane vedľa neho ako `<workbook-id>.db.before-turso`.

Použite **New workbook**, **Add sheet** a **Add column**. Bunka sa uloží,
keď opustíte jej pole.

## Prázdne stĺpce a riadky

List ukazuje stĺpce A až Z a sto riadkov, aj keď v nich nič nie je. Prázdne
sú len na vašej obrazovke: otvorenie listu, posúvanie ani výber bunky na
zariadenie nič nezapíšu a export ich vynechá. Stĺpec vznikne až s prvou
hodnotou, štýlom, zlúčením alebo názvom, ktorý doň dáte, a má druh `any`,
ktorý prijme čísla, text aj vzorce. Keď v ňom po vrátení zmien nič nezostane,
zase zmizne. Ak dvaja ľudia naraz píšu do toho istého prázdneho stĺpca, obe
hodnoty skončia v jednom stĺpci.

Za Z pribúdajú ďalšie stĺpce a riadky, keď sa posuniete alebo vložíte údaje
ďalej, najviac 256 stĺpcov. Stránka kreslí len bunky, ktoré vidíte, takže dlhý
list sa posúva ako krátky. Zmena je na stránke hneď a potom ide na zariadenie.
Ak ju zariadenie odmietne, stránka povie prečo a napísaný text zostane v
bunke.

## Vzorce

Vzorec začína `=`, napríklad `=Qty*2`, `=SUM(Qty2:Qty9)` alebo
`=IF(Qty>10;"veľa";"málo")`. Stĺpec sa píše názvom alebo písmenom, napríklad
`=B2*2`. Rovnakú malú gramatiku používa zariadenie aj
prehliadač: prehliadač vzorec vyhodnotí vo WebAssembly, aby tabuľka ukázala
hodnotu počas písania, a služba pred uložením overí, že sa dá previesť na
jediný SQL výraz. Existujú len `SUM`, `AVG`, `MIN`, `MAX`, `COUNT`, `ABS`,
`ROUND`, `POWER`, `LEN`, `UPPER`, `LOWER`, `COALESCE` a `IF`, plus aritmetika,
porovnania a `&` na spájanie textu. Vzorec, ktorý nemožno vyjadriť, sa odmietne;
nikdy sa nespustí ako SQL ani JavaScript.

Kliknutím na bunku so vzorcom uvidíte jej vzorec namiesto výsledku. Počas
písania stránka navrhuje stĺpce a funkcie a označí, čo je zle
([Pomoc pri písaní kódu](../reference/code-editors.md)). Enter uloží vzorec a
prejde nadol, Escape nechá starý. Vzorec číta iba to, čo bolo napísané do
bunky, takže výsledok iného vzorca použiť nemôže.

## Bunky MDX

Bunka `mdx` obsahuje zdroj MDX. Stránka ho vykreslí rovnakým balíkom
`losos-mdx`, ktorý používa zariadenie, skompilovaným do WebAssembly: pevná
sada komponentov, bez výrazov a importov, a povolený zoznam značiek,
atribútov a URL schém. `<script>`, obslužný atribút ani `javascript:` sa na
stránku nedostanú. Zdroj zmeníte voľbou **Edit MDX**.

## Import tabuliek

Na stránke **Import Excel** prijme `.xlsx`, `.xlsm` alebo `.xls`. Názvy
listov, hlavičky, typované stĺpce, hodnoty a vzorce sa prevedú; vzorec, ktorý
gramatika nevie vyjadriť, zostane ako text a objaví sa v **Import notes**.
Vzorec `.xls` sa importuje ako uložená hodnota, lebo tento formát ukladá
tokeny namiesto zdroja; uložte ako `.xlsx`, aby sa vzorce previedli. Súbor
s viac ako 2 000 000 bunkami alebo s viac ako 256 MB po rozbalení sa odmietne.

Rovnaký import je aj príkaz na zariadení:

```sh
losos-sheets import-excel budget.xlsx --root /var/lib/losos-sheets --name Budget
```

Vypíše id nového zošita a poznámky. Služba ponúka ten istý prevod na
`POST /sheets/api/import/excel`.

## Exportovanie do Excelu a OpenDocument

**Exportovať Excel (.xlsx)** a **Exportovať OpenDocument (.ods)** na páse
kariet stiahnu celý zošit, jeden list na kartu, s názvami polí v prvom
riadku. Vzorce sa exportujú ako vypočítané hodnoty; bunky MDX ako ich
zdrojový text. Grafy, zlúčenia a štýly sa neexportujú.

V exporte CSV sa text, ktorý by iný program mohol spustiť ako vzorec,
napríklad `=1+1`, začína apostrofom. Čísla zostávajú, ako sú.

Na zariadení:

```sh
losos-sheets export-xlsx <workbook-id> --root /var/lib/losos-sheets --out budget.xlsx
losos-sheets export-ods <workbook-id> --root /var/lib/losos-sheets --out budget.ods
```

Služba ponúka rovnaké sťahovania na
`GET /sheets/api/workbooks/<id>/export.xlsx` a
`GET /sheets/api/workbooks/<id>/export.ods`.

## Natívny súbor `.sheets`

**Export .sheets** stiahne zošit ako `<id>.sheets`, **Import .sheets** ho
načíta späť. Súbor `.sheets` je archív `tar.xz` s tromi položkami:

| Položka | Obsah |
| ------- | ----- |
| `manifest.json` | verzia formátu, názov zošita a id listov |
| `workbook.db` | databáza, ktorú otvorí aj SQLite |
| `document.mdx` | všetky bunky MDX s listom, stĺpcom a riadkom |

Na zariadení:

```sh
losos-sheets export <id-zošita> --root /var/lib/losos-sheets --out budget.sheets
losos-sheets import-sheets budget.sheets --root /var/lib/losos-sheets
```

Import zámerne prijíma len archívy v tejto podobe. Archív sa odmietne, ak
položka nemá jedno z troch mien, je absolútna alebo obsahuje `..`, nie je
bežný súbor alebo prekročí limity veľkosti a počtu položiek. Databáza sa pred
zápisom skontroluje na hlavičku SQLite a každá bunka MDX prejde sanitizérom.
Nič zo súboru sa nespustí. Poškodená databáza alebo databáza, ktorú iný
program vytvoril s `auto_vacuum`, sa odmietne a žiadny zošit z nej nevznikne.

Bunku MDX skontrolujete v termináli takto:

```sh
losos-sheets render-mdx cell.mdx
```

Modul je predvolene zapnutý (`losos.sheets.enable`). Beží ako neprivilegovaný
používateľ `losos-sheets` na Unix sokete, ktorý vie otvoriť len skupina nginx,
za LosOS Login. Stav je v `/var/lib/losos-sheets` na zašifrovanom trvalom
zväzku.
