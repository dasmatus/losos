---
title: Kancelárske dokumenty
sidebar_position: 4.6
slug: /manual/office
---

# Kancelárske dokumenty

![Dokumenty, zoznam LosOS Office: dokumenty v priečinku LosOS Office na zariadení, s tým, kedy sa každý zmenil, a jeho veľkosťou.](@site/docs/img/office-sk.png)

LosOS Office otvára dokumenty v prehliadači a ukladá ich späť na zariadenie.
Dokumenty sa píšu vo vlastných formátoch zariadenia: Markdown (`.md`),
dokumenty LosOS Office (`.paper`) a prezentácie (`.slides`). Na jednom
dokumente môže naraz pracovať viac ľudí a každý vidí, kde práve píšu
ostatní. Editormi sú vlastné editory LosOS a bežia priamo na zariadení.
Dokumenty ho nikdy neopustia.

Na mieste upravuje tieto typy:

| Druh | Typy |
|---|---|
| Text | `.md`, `.markdown`, `.paper` |
| Prezentácie | `.slides` |

Staršie formáty Microsoftu a OpenDocument sa na mieste neupravujú. Pri
otvorení ponúkne ich import do natívnej kópie: `.odt`, `.docx`, `.docm`,
`.dotx`, `.txt`, `.ods`, `.xlsx`, `.xlsm`, `.xlsb`
a `.csv` sa stanú dokumentom `.paper` a `.odp`, `.pptx`, `.pptm`, `.ppsx`
a `.odg` prezentáciou `.slides`. Import zachová text, nadpisy,
zoznamy, tabuľky a obrázky, ktoré vie prečítať; pôvodný súbor zostane tak,
ako je.

Súbory PDF zobrazí bez zmeny; kresby z Visia a súbory Pages, Numbers a
Keynote od Apple Office neotvorí.

Makrá v súboroch `.docm`, `.xlsm` a `.pptm` sa nikdy nespustia: import číta
iba text a štruktúru dokumentu a zariadenie nemá starý office engine, ktorý
by ich spustil.

## Zapnutie \{#turning-it-on}

Netreba nič zapínať: natívne editory sú súčasťou webovej aplikácie zariadenia
a bežia vždy, keď sa prihlásite. Samostatná služba `losos-office` existuje len
pre samostatné zobrazenie priečinka nižšie: nastavte `losos.office.folder` a
zapnite `losos.office.enable` v **Nastavenia → Rozšírené**, aby sa spustila.

## Otvorenie dokumentu \{#opening-a-document}

V LosOS Cloud kliknite na názov dokumentu. Otvorí sa v LosOS Office na celú
šírku stránky, pod hornou lištou zariadenia, na adrese `/cloud/office/`
s číslom súboru, takže si ju môžete uložiť medzi záložky alebo poslať
niekomu, kto súbor tiež smie otvoriť.

Nad dokumentom sú dve lišty, nakreslené ako zvyšok LosOS. Na prvej je tlačidlo
späť, názov dokumentu a či sú vaše zmeny už uložené v zariadení, ľudia, ktorí
sú v dokumente s vami, priblíženie, **Stiahnuť ako PDF** a **Uložiť**. Na
druhej sú najčastejšie používané nástroje: späť a znova, štýl odseku a veľkosť
písma, tučné, kurzíva, podčiarknuté, zoznamy, zarovnanie, odkazy, tabuľky a
komentáre. Prezentácia má nové snímky a **Prezentovať**. Všetko ostatné je v
ponuke po kliknutí pravým tlačidlom v dokumente.

Lišty sa riadia svetlou alebo tmavou témou zariadenia. Strany dokumentu
zostávajú v oboch biele, tak ako sa vytlačia. Dokument, ktorý smiete iba
čítať, sa otvorí so štítkom **Len na čítanie** a bez lišty formátovania.
Editor funguje na adrese https zariadenia, tej istej, ktorú používa LosOS
Login; stránka otvorená cez http na ňu najprv sama prejde.

Editor ukladá priebežne a aj keď odídete, a **Uložiť** zapíše vaše zmeny
hneď. V LosOS Cloud každé uloženie zachová predchádzajúci obsah ako verziu
súboru a aplikácie na synchronizáciu vo vašich počítačoch stiahnu nový.

![Textový dokument otvorený v LosOS Office: nad ním lišty zariadenia s tlačidlom späť, názvom, priblížením, stiahnutím ako PDF a uložením, pod nimi lišta formátovania.](@site/docs/img/office-document-sk.png)

### Vlastné dokumenty a prezentácie

Vlastné súbory `.paper` a `.slides` sa otvoria v editore, ktorý kreslí zariadenie. Jedna lišta nad stranou má každý nástroj raz: späť, znova a hľadanie, štýl odseku, tučné, kurzívu a ostatné formáty, zoznamy, ponuku **Vložiť** (tabuľka, obrázok, graf, rovnica, zvýraznený blok, zalomenie strany, poznámka pod čiarou, komentár alebo poznámky rečníka), nastavenie strany alebo rozloženie snímky, panely komentárov a snímok a lupu. Tlač, export do PDF a prezentácia sú pri názve dokumentu. Kým je dokument otvorený, paleta príkazov (**Ctrl Shift P**) ponúka tie isté akcie aj niekoľko ďalších, ktoré lišta vynecháva, napríklad hľadanie a nahrádzanie alebo presun snímky.

Ak chcete okomentovať časť textu, označte ju, v lište nad ňou stlačte **Komentár**, napíšte komentár a stlačte Enter. V dokumente sa komentár pošle aj do miestnosti dokumentu v LosOS Chat s odkazom späť na označený text. Panel **Komentáre** vedľa strany ukazuje všetky komentáre; **Vyriešiť** komentár odstráni, keď je vybavený.

**Zverejniť** pri názve dokumentu dá dokument na váš blog alebo s ním založí tému vo fóre. Prvý nadpis sa stane názvom, ktorý pred zverejnením môžete zmeniť.

**Ctrl F** hľadá slová na strane. Lišta spočíta výsledky, prejde na predchádzajúci alebo ďalší a nahradí jeden alebo všetky. Výsledky sú na strane zvýraznené, ale nezapisujú sa do súboru. Lišta dole počíta slová, znaky a strany alebo snímky a ukazuje aktuálne priblíženie. Priblíženie je od 50 % do 200 % a strana si zachová rozmery.

Označený text dostane malú lištu ako v Poznámkach: formátovanie, odkazy, zmienky, kopírovanie a **Opýtať sa AI** v zariadení, ktorého odpoveď môže výber nahradiť. Opýtať sa AI v LosOS Office je funkcia AI, ktorá funguje; zobrazí sa, keď je hlavný vypínač v [Nastavenia → AI](./ai.md) vypnutý. Kliknutie pravým tlačidlom na strane ponúkne tie isté akcie, plus hľadanie, nastavenie strany a tlač. **Ctrl /** otvorí prehľad skratiek. **Ctrl Alt 1** až **Ctrl Alt 4** vytvoria nadpisy, **Ctrl 0** bežný text, **Ctrl Shift 7** a **Ctrl Shift 8** zoznamy, **Ctrl H** hľadanie a nahrádzanie, **Ctrl M** novú snímku, **Ctrl Shift D** jej duplikát a **F** v páse snímok spustí prezentáciu.

V prezentácii kliknite pravým tlačidlom na snímku v páse a vytvoríte novú, duplikujete ju, presuniete nahoru alebo nadol, alebo odstránite. Výber rozloženia pod Formátom zmení snímku, v ktorej je kurzor. **Prezentovať** ukáže na celej obrazovke aktuálnu snímku a nič iné.

Pri druhej obrazovke idú snímky na tú väčšiu a zobrazenie pre prezentujúceho zostane na druhej: táto a ďalšia snímka, vaše poznámky a čas. Prvý raz sa prehliadač spýta, či LosOS smie vidieť vaše obrazovky; zvoľte **Povoliť**. Po kliknutí do zobrazenia pre prezentujúceho posúvate snímky z jeho okna. Na niektorých linuxových pracovných plochách (na Waylande, napríklad v Hyprlande) prehliadač nesmie obrazovku vybrať. Tam sa snímky otvoria vo vlastnom okne: presuňte ho na druhú obrazovku a raz naň kliknite. Vo Firefoxe a Safari toto okno otvoríte počas prezentácie klávesom **P**. Aplikácia LosOS v počítači nič z toho nepotrebuje: snímky dá na druhú obrazovku sama.

Pri jednej obrazovke stlačte **N** a uvidíte ďalšiu snímku, poznámky a čas; ďalším **N** ich skryjete.

### Grafy

**Vložiť → Graf** vloží na stranu stĺpcový graf s ukážkovými hodnotami. Označte ho a lišta pod pásom ho upravuje: **Hodnoty** sú jedna položka na označenie, `Jan: 4; Feb: 7; Mar: 5`, s viacerými číslami na označenie pre viac radov (`Jan: 4 6`) a ich mená v **Názvy radov** (`Obchod; Web`). **Graf** vyberie stĺpce, čiaru, plochu, koláč alebo prstenec. Desatinná čiarka funguje ako bodka.

Graf sa zobrazí s animáciou, keď sa dostane na obrazovku, a v prezentácii vždy, keď sa ukáže jeho snímka. Keď zmeníte jeho hodnoty, animácia ukáže prechod na nové. Ak je vo vašom systéme nastavený obmedzený pohyb, graf sa ukáže hotový a nič sa nehýbe. HTML dokumentu zo zariadenia obsahuje hotový graf, takže sa ukáže aj bez skriptov a v exporte.

V súbore je to jeden riadok:

```mdx
<Chart type="bar" data="Jan: 4 3; Feb: 7 5" series="Obchod; Web" title="Predaj po mesiacoch" />
```

### Číslované obrázky a krížové odkazy

Obrázok, graf alebo tabuľka s popisom dostane číslo: **Obr. 1**, **Tabuľka 1** a pri kóde **Výpis 1**. Čísla idú v poradí na strane a zmenia sa samy, keď sa niečo presunie. V anglickom dokumente sú to **Figure 1** a **Table 1**, v nemeckom **Abbildung 1** a **Tabelle 1** (jazyk dokumentu je `lang` v jeho vlastnostiach).

**Vložiť → Číslovaný obrázok** dá popis okolo tabuľky alebo bloku kódu, v ktorom je kurzor, alebo okolo vybraných odsekov. Popis je pod obrázkom a nad tabuľkou či kódom. V lište pod hlavnou lištou mu dajte **Názov pre odkazy** a **Vložiť → Krížový odkaz** napíše jeho číslo do textu ako odkaz, ktorý sa sám aktualizuje. **Vložiť → Zoznam obrázkov** a **Zoznam tabuliek** vypíšu všetky číslované položky s popismi.

V súbore sú to komponenty:

```mdx
Pozri <Ref to="ports" />.

<Figure caption="Porty, ktoré box otvára" id="ports">

| Port | Služba |
| --- | --- |
| 443 | nginx |

</Figure>

<ListOfFigures kind="table" title="Tabuľky" />
```

Markdown z GitHubu funguje tak, ako je napísaný: tabuľky, zoznamy úloh (políčko sa zaškrtne kliknutím), ~~prečiarknutie~~, poznámky pod čiarou, bloky kódu a adresy ako `https://…` alebo `meno@server`, z ktorých sa pri písaní stanú odkazy.

### Poznámky pod čiarou a PDF

**Vložiť → Poznámka pod čiarou** cituje zdroj. Citácia je malé číslo nad riadkom a text poznámky ide na spodok strany pod krátku čiaru, ako ich sádzajú slovenské práce („pod čiarou“). Poznámky sú číslované v celom dokumente v poradí, v akom sú citované. Zdroj citovaný dvakrát dostane dve čísla a jeho poznámka sa pod druhým vytlačí znova, takže každá strana má poznámky svojich vlastných citácií. Na obrazovke sú poznámky na konci dokumentu pod tou istou čiarou a s tými istými číslami; každá poznámka uvádza čísla, ktoré ju citujú.

V súbore je citácia poznámka pod čiarou z GitHubu:

```mdx
LosOS drží koreňový systém v pamäti.[^prirucka]

[^prirucka]: Príručka LosOS. Impermanence. https://losos.dasmat.us/
```

**Exportovať do PDF** vedľa **Tlačiť** rozloží dokument na zariadení na skutočné strany: veľkosť strany a okraje z **Nastavenia strany**, každú poznámku na spodok strany, ktorá ju cituje, a obsah s číslom strany pri každom nadpise. Obrázky vedľa dokumentu alebo v zbalenom dokumente sa doň dostanú; obrázky z iných stránok sa vynechajú. PDF vytvára na zariadení WeasyPrint bez siete a stiahne sa pod názvom dokumentu s príponou `.pdf`. **Tlačiť** zostáva tlačou prehliadača s poznámkami na konci.

### Šablóny a vzhľad strany

Vzhľad dokumentu je vo vlastnostiach na začiatku súboru: okraje na každej strane, písmo a jeho veľkosť, riadkovanie, text do bloku alebo zarovnaný doľava, odsadenie odseku, miesto čísla strany, titulná strana a číslované kapitoly. **Nová šablóna** vytvorí súbor `.tmplt` s titulnou stranou, zlomom strany a prvou kapitolou. Všetko pred prvým zlomom strany je titulná strana: na stred, jej nadpis je najväčší riadok a nemá číslo strany, nech má riadkov koľkokoľvek.

```mdx
---
template: stn-01-6910
headings:
  numbered: true
---
```

`template` pomenúva vzhľad zabudovaný v LosOS Office (`stn-01-6910`, slovenské pravidlá písania písomností) alebo súbor šablóny v LosOS Cloud, cestou z priečinka dokumentu alebo, s úvodným `/`, od začiatku. Vlastnosti šablóny platia prvé a vlastnosti dokumentu majú prednosť, takže dokument si môže nechať okraje šablóny a zmeniť len písmo. Pravým klikom na šablónu a voľbou **Nový dokument zo šablóny** vznikne vedľa nej dokument, ktorý ju pomenúva. Rovnaká položka je aj v lište, ktorá sa ukáže pri vybranej šablóne, otvorená šablóna má **Nový dokument z tejto šablóny** v paneli nástrojov aj v palete príkazov a ponuka **Nové** v LosOS Cloud ukáže šablóny v otvorenom priečinku a v priečinku `Templates` na najvyššej úrovni. Nový dokument je zbalený (`.paperx`), začína textom šablóny a preberá jej ostatné vlastnosti, napríklad jazyk, kým jeho vzhľad sa naďalej riadi šablónou. Zo šablóny sa čítajú len tieto vlastnosti; šablóna nemôže pridať štýly ani skript.

| Vlastnosť | Hodnoty |
| --- | --- |
| `page.margins` | `top`, `right`, `bottom`, `left` v mm, napríklad `25mm` |
| `page.font`, `page.fontSize`, `page.lineSpacing` | názov písma, `12pt`, `1`, `1.5` alebo `2` |
| `page.align` | `left` alebo `justify` |
| `page.paragraph` | `indent` a `spacing`, napríklad `12.5mm` a `6pt` |
| `page.numbers` | `none`, `bottom-center`, `bottom-center-dashed`, `bottom-right`, `top-center` alebo `top-right` |
| `page.titlePage`, `page.firstPageNumber` | `true` alebo `false` |
| `headings` | `numbered`, `sizes` (napríklad `[16pt, 14pt, 12pt]`), `center`, `bold` a `pageBreakBefore`, posledná úroveň, na ktorú platia |

Obsah vynechá titulnú stranu a začína kapitolami, s ich číslami, ak sú číslované.

### Úlohy a tabule z Repos

Dokument aj prezentácia môžu ukázať úlohy z [LosOS Repos](issues.md) tak, ako práve sú. **Vložiť → Úloha** otvorí hľadanie v úlohách, ktoré smiete vidieť: napíšte pár slov alebo kľúč, zúžte ho podľa projektu, stavu, človeka alebo štítku a jednu vyberte. **Vložiť → Tabuľa úloh** vezme tie isté filtre a pridá všetky úlohy, ktoré im zodpovedajú, ako zoznam alebo ako stĺpec pre každý stav, s vlastným názvom. Keď ju na stránke vyberiete, **Zmeniť…** v lište pod hlavnou lištou otvorí hľadanie znova.

Obe sa priebežne aktualizujú. Stránka ich načíta znova každú pol minútu a vždy, keď sa k nej vrátite, takže stav, názov alebo štítok zmenený v Repos sa ukáže bez znovuotvorenia dokumentu. Každý ich vidí tak, ako mu to Repos dovolí: úloha, ktorú nesmiete vidieť, ukáže svoj kľúč a **Nedostupné** a nič viac, a tabuľa také úlohy vynechá. Kópia bez skriptu, napríklad výtlačok alebo export, má namiesto nich odkaz na úlohu alebo na vyfiltrovaný zoznam.

V súbore sú to samouzatváracie prvky:

```mdx
Čakáme na <Issue id="LOS-12" />.

<Board project="LOS" state="open" assignee="me" label="bug" layout="board" title="Moje chyby" />
```

`state` berie `open`, `closed`, `backlog`, `unstarted`, `started`, `done` a `canceled`; `assignee` berie prihlasovacie mená, `me` a `none`; `project`, `state`, `assignee` a `label` berú viac hodnôt oddelených čiarkami. `q` uchová hľadané slová a `limit` určí najvyšší počet úloh v tabuli (predvolene 50).

## Spoločná práca \{#working-together}

Keď ten istý dokument otvorí druhý človek, ste obaja v tej istej kópii.
Každý vidí kurzor a meno toho druhého a každá zmena sa na druhej obrazovke
objaví hneď, ako vznikne. Tváre hore ukazujú, kto má dokument otvorený,
a okraj každej má farbu kurzora toho človeka. Nikto nečaká, kým druhý skončí, a jedno uloženie
zachová zmeny všetkých.

## Dokumenty a prezentácie v Markdowne \{#markdown-documents-and-presentations}

**Nový dokument** a **Nová prezentácia** v ponuke **Nové** v LosOS Cloud
vytvoria v priečinku, v ktorom ste, súbor Markdown s názvom *Dokument bez
názvu* alebo *Prezentácia bez názvu* a otvoria ho v LosOS Office. Názov
zmeníte kliknutím naň hore. Súbory Markdown sú vlastné LosOS, takže sa
otvoria ako každý iný dokument, a každý súbor `.md` ponúka v
ponuke pravého tlačidla **Otvoriť v LosOS Office**. **Nový zošit** v tej istej
ponuke otvorí zošit v LosOS Sheets.

Lišta nad textom má tlačidlo na všetko, čo Markdown vie zapísať, v podobe,
ktorú čítajú GitHub aj Obsidian: nadpisy, tučné písmo, kurzívu,
prečiarknutie, zvýraznenie, kód, dolný a horný index, klávesy, skryté
komentáre, odrážkové, číslované a úlohové zoznamy, citácie, bloky kódu,
vzorce v riadku aj samostatne, tabuľky, zbalené časti, vodorovné čiary,
upozornenia, odkazy, obrázky, odkazy na poznámky a vložené poznámky,
štítky, ciele odkazov na blok, poznámky pod čiarou a vlastnosti. Najprv
označte text a tlačidlo ho naformátuje; ďalším stlačením formát zmizne.
Fungujú aj **Ctrl B**, **Ctrl I**, **Ctrl K** a **Ctrl E**.
Nad označeným textom sa objaví aj malá lišta s najčastejšími formátmi,
odkazmi, zmienkami a **Opýtať sa AI**; pozrite
[lištu nad výberom](admin-pages#the-bar-over-a-selection).

Dokument sa píše vľavo a číta vpravo, vykreslený tak ako v Poznámkach.
**Písať** a **Čítať** dajú jednej strane celú šírku. Odkazy na iné poznámky
a obrázky sa hľadajú v tom istom priečinku alebo v trezore Obsidianu, v
ktorom súbor je. Písanie je spoločné ako v každom textovom súbore LosOS
Cloud: všetci v súbore píšu naraz a box uloží text chvíľu po tom, ako
písanie prestane.

![Editor Markdownu s otvorenou poznámkou Garden notes: hore panel formátovania, vľavo napísaný text v Markdowne a vpravo tá istá poznámka tak, ako sa bude čítať, nad nimi tlačidlá Písať, Oboje a Čítať.](@site/docs/img/office-markdown-sk.png)

Prezentácia je súbor Markdown s `slides: true` vo vlastnostiach. Každý
riadok `---` začína novú snímku. Každá snímka má rovnaké rozloženie: text v
strede, vycentrovaný, a obrázky vpravo. Snímky sú vypísané vľavo a snímka,
v ktorej je kurzor, sa vpravo ukazuje tak, ako bude vyzerať. **Prezentovať** ju
zobrazí na celú obrazovku; šípky, medzerník a Page Down ňou posúvajú a Escape
ju ukončí. Tlačidlo PDF vytlačí dokument ako strany a prezentáciu po jednej
snímke na stranu.

![Prezentácia v Office: vľavo snímky, v strede Markdown, vpravo aktuálna snímka a tlačidlo Prezentovať](@site/docs/img/office-slides-sk.png)

## Zbalené dokumenty \{#packed-documents}

Dokument, prezentáciu alebo šablónu možno uložiť aj ako **jeden zbalený
súbor**: `.paperx`, `.slidesx` alebo `.tmpltx`. Je to ten istý dokument ako
obyčajný `.paper`, `.slides` alebo `.tmplt`, skomprimovaný pomocou `xz`
v archíve `tar`, a obsahuje všetko: text (`document.mdx`), súbory
`manifest.json` a `mimetype`, ktoré hovoria, o čo ide, a každý obrázok
v `media/`. Keď súbor presuniete, zdieľate alebo zálohujete, obrázky sú v ňom.

- **Nový**: Nový dokument, Nová prezentácia a Nová šablóna v LosOS Cloud
  vytvoria zbalený súbor, `Dokument bez názvu.paperx` a podobne. Box zbalí
  úvodný text a každý neskôr pridaný obrázok ide dovnútra súboru.
- **Import** súboru PowerPoint, Word alebo OpenDocument z LosOS Cloud
  vytvorí zbalený súbor. Vedľa neho sa nezapíše nič ďalšie, takže dva
  importy s rovnakým `image1.png` si obrázky navzájom neprepíšu.
- **Otvorenie** zbaleného súboru funguje ako pri obyčajnom: rovnaký editor,
  Prezentovať aj tlačidlo PDF a ľudia spolu píšu naraz.
- **Prevod**: v ponuke stránky obyčajného dokumentu **Uložiť zbalenú kópiu**
  vytvorí vedľa neho zbalený súbor a skopíruje doň obrázky z rovnakého
  priečinka. Originál ostane nezmenený. Na zariadení to isté urobí
  `losos-office --pack Trip.paper` a `losos-office --unpack Trip.paperx`
  zbalený súbor vráti na obyčajný aj s obrázkami vedľa. Nič neprepíšu.
- **Bezpečnosť**: zbalený súbor sa otvorí, len ak obsahuje iba tieto členy
  ako obyčajné súbory s bezpečnými názvami a vojde sa do limitov (64 MiB
  zbalený, 160 MiB rozbalený, 32 MiB obrázok). Všetko ostatné sa odmietne.

Rovnako sa balia diagramy, ako `.canvasx`: pozrite [Diagramy](../in-depth/diagrams#files).

Obyčajné formáty fungujú ďalej; nič sa nepreberá, kým o to nepožiadate.

## Čo zostáva súkromné \{#what-stays-private}

Editor beží na zariadení a dokument číta priamo z jeho disku. Nič sa
neposiela nikomu inému: žiadne kontroly aktualizácií, žiadne služby na
pravopis či preklad, žiadne písma z internetu.

Otvorenie dokumentu ide cez LosOS Login, takže sa do dokumentu dostanú len
ľudia, ktorí ho smú otvoriť sami.

## Priečinok dokumentov \{#a-folder-of-documents}

`losos.office.folder` určuje priečinok na zariadení, ktorého dokumenty
LosOS Office upravuje sám, namiesto dokumentov v LosOS Cloud. V bočnom paneli sa potom za
**Obchod** objaví **Dokumenty** pre každého, kto sa prihlási. Vypíše
dokumenty v priečinku aj v priečinkoch v ňom a každý otvorí v editore. Ako
ostatné stránky správy odpovedá iba vo vlastnej sieti zariadenia. Je
určený pre zariadenie, ktoré drží jeden priečinok dokumentov pre ľudí vo
svojej sieti. Inak ho nechajte prázdny.
