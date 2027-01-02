---
title: Diagramy
sidebar_position: 7
mdx:
  format: md
---

# Diagramy

![Diagramy s vývojovým diagramom otvoreným z LosOS Cloud: vrstvy vľavo, plátno s kartami, šípkami a panelom nástrojov a vlastnosti vpravo.](@site/docs/img/diagrams-sk.png)

LosOS Diagrams je plátno pre vývojové diagramy, plány, myšlienkové mapy,
tabule a nákresy sietí, písané ako karty a šípky. Diagram ukladá ako jeden
zbalený súbor `.canvasx` aj s obrázkami. Otvára a ukladá aj `.canvas`,
súbory JSON Canvas, ktoré používa Obsidian Canvas. Je to obrazovka administračného rozhrania na
`/diagrams`, v bočnom paneli pod položkou **Diagramy**, a vyplní celé
okno: lišta hore, vrstvy vľavo, plátno v strede s nástrojmi pri jeho spodnom
okraji a vlastnosti vpravo. Ako zvyšok administračného rozhrania odpovedá iba
v miestnej sieti. Stará adresa `/lab/` vás pošle na novú.

## Plátno

- **Pohyb.** Plátno nemá okraje. Posúvajte ho kolieskom alebo ťahaním so
  stlačeným medzerníkom, približujte štipnutím alebo Ctrl a kolieskom.
  Shift+1 zobrazí celý diagram, Shift+2 výber, Shift+0 vráti 100 %. V
  hornej lište mínus a plus odďaľujú a približujú a percentá medzi nimi
  zobrazia celý diagram.
- **Nástroje.** Lišta pri spodku plátna určuje, čo urobí kliknutie:
  **Vybrať** (V), **Posúvať pohľad** (H), **Text** (T), **Poznámka** (N),
  **Tvary** (R), **Rám** (G) pre skupinu, **Webová stránka** (L), **Súbor z
  LosOS Cloud**, **Zariadenie**, **Stroj** a **Šablóna**. Nástroj ostane
  vybraný na jednu kartu; Escape jeho výber zruší. Dvojklik na prázdne plátno
  vytvorí textovú kartu.
- **Karty.** Text karty je Markdown: nadpisy, zoznamy a zoznamy úloh,
  citácie a upozornenia, kód, odkazy, `**tučné**`, `*kurzíva*`,
  `~~prečiarknuté~~` a `==zvýraznené==`. Do karty píšete po dvojkliku alebo
  klávese Enter; Escape alebo kliknutie mimo úpravu ukončí. Tvary sú
  pilulka, kosoštvorec, rovnobežník, kruh, proces, dokument, databáza,
  šesťuholník a oblak.
- **Značky @.** Napíšte do karty `@` a zobrazí sa zoznam ľudí na zariadení
  a súborov vo vašom LosOS Cloud. Človek sa vloží ako jeho prihlasovacie
  meno, `@eva`, a karta ho zobrazí s jeho obrázkom. Súbor sa vloží ako
  odkaz, ktorý otvorí diagram v Diagramoch a každý iný súbor v LosOS Cloud.
  Obsidian oboje číta ako obyčajný text a odkaz.
- **Výber a presun.** Kliknutím kartu vyberiete, Shift a kliknutím
  pridáte ďalšiu, ťahaním rámčeka vyberiete viac. Vybrané karty sa
  posúvajú spolu a ukážu osem úchytov na zmenu veľkosti. Počas presunu sa
  okraje a stred karty prichytia k ostatným kartám a čiara ukáže, ku
  ktorým; s Alt sa karta posúva voľne. Šípky na klávesnici posunú o jeden
  bod, so Shift o desať.
- **Šípky.** Prejdite nad kartu a ťahajte z bodu na ktorejkoľvek strane na
  inú kartu, alebo na prázdne plátno pre novú kartu tam. Šípka môže mať
  popis, farbu, trasu (oblúk, priamka alebo pravé uhly), plnú, bodkovanú
  alebo čiarkovanú čiaru a hrot na oboch koncoch. Obojsmernú šípku
  spravíte tak, že na ňu kliknete a v paneli nad ňou zvolíte **Smer** a
  **Oboma smermi**.
- **Vrstvy.** Ľavý panel uvádza každú kartu, najvyššiu prvú, a karty v
  skupine pod ňou. Kliknutie kartu vyberie, dvojklik do nej začne písať.
- **Vlastnosti.** Pravý panel ukazuje, čo je vybrané: polohu a veľkosť
  karty, farbu výplne, tvar, okraj a zarovnanie textu, vzhľad šípky, alebo,
  keď nie je vybrané nič, názov diagramu. Šesť farieb sa riadi svetlou a
  tmavou témou, alebo vyberte ľubovoľnú farbu. Panel tiež zarovná a
  rozostúpi viac kariet a presunie ich dopredu alebo dozadu.
- **Skupiny.** Skupina je pomenovaný rám; karty v nej sa posúvajú s ňou.
  Ctrl+G zoskupí vybrané a Ctrl+Shift+G skupinu zruší. Skupinu premenujete
  dvojitým kliknutím na jej názov, alebo ju vyberte a zmeňte **Názov**
  v pravom paneli.
- **Klávesy a schránka.** Ctrl+Z a Ctrl+Shift+Z vrátia a zopakujú každú
  zmenu, Ctrl+A vyberie všetko, Ctrl+C, Ctrl+X a Ctrl+V kopírujú,
  vystrihujú a vkladajú ako JSON Canvas (karty sa teda vložia aj do
  Obsidianu), Ctrl+D duplikuje a Delete odstráni. Lišta nad výberom
  ponúka najpravdepodobnejšie ďalšie kroky (pozri
  [lištu nad výberom](../manual/admin-pages#the-bar-over-a-selection)).
- **Šablóny.** Vývojový diagram, architektúra služieb, myšlienková mapa,
  tabuľa a domáca sieť, položené tam, kam kliknete.

Tvary, okraje, zarovnanie textu, štýly čiar a hroty šípok sa zapisujú ako
`styleAttributes` s názvami, ktoré používa doplnok Advanced Canvas pre
Obsidian. Kľúče, ktoré Diagramy nepoznajú, na dokumente, karte alebo
šípke, ostanú pri ďalšom uložení tak, ako boli. Rovnako ostane celá karta
alebo šípka, ktorú Diagramy nevedia nakresliť: povedia, koľko ich
nezobrazujú.

## Súbory {#files}

**Súbor** v hornej lište začne nový diagram, otvára a ukladá diagramy vo
vašom počítači a exportuje obrázok ako SVG alebo PNG. S LosOS Cloud na
zariadení ich otvára a ukladá aj tam. V LosOS Cloud vytvorí **Nové** a potom
**Nový diagram** súbor `Diagram bez názvu.canvasx` v otvorenom priečinku a
kliknutie na diagram ho otvorí v Diagramoch. Uloženie späť uvádza verziu,
ktorú prečítalo, takže ak sa súbor medzitým zmenil, uloženie sa odmietne a
nič sa neprepíše. Ctrl+S uloží tam, odkiaľ diagram prišiel. Diagram, ktorý
nie je v LosOS Cloud, uchováva prehliadač, kým nezačnete alebo neotvoríte
iný, a tlačidlo **Vrátiť predošlý** sa k nemu ešte niekoľko sekúnd vie vrátiť.
Obrázky zo súboru `.canvasx` otvoreného z vášho počítača prehliadač
neuchováva. Taký diagram uložte skôr, ako stránku zatvoríte.

Diagram je jeden z dvoch druhov súboru:

- **`.canvasx`** ukladajú Diagramy, ak si nevyberiete inak: jeden zbalený
  súbor, zostavený ako [zbalené dokumenty v
  Office](../manual/office#packed-documents). Obsahuje diagram ako JSON
  Canvas (`document.canvas`), `manifest.json`, súbor `mimetype` a v `media/`
  obrázky z kariet a z pozadia skupín. Keď súbor presuniete, zdieľate alebo
  zálohujete, obrázky idú s ním.
- **`.canvas`** je samotný diagram, ako ho číta Obsidian. Jeho obrázky ostanú
  samostatnými súbormi. Vytvorí ho **Stiahnuť ako .canvas** v ponuke
  **Súbor** a súbor `.canvas`, ktorý otvoríte, sa znova uloží ako `.canvas`.

Balia sa iba obrázky. Karta s poznámkou alebo iným súborom si ponechá odkaz
na ten súbor v LosOS Cloud. Zariadenie zbalí do jedného diagramu najviac
48 MiB obrázkov z LosOS Cloud; ďalšie ostanú odkazmi. Balenie a otváranie
`.canvasx` robí LosOS Cloud, takže na zariadení bez neho sťahujú Diagramy
`.canvas`.

Na zariadení vytvorí `losos-office --pack plan.canvas` vedľa neho
`plan.canvasx` a `losos-office --unpack plan.canvasx` z neho spraví znova
súbor `.canvas` s obrázkami v priečinku `media`. Nič neprepíšu.

Ak sa súbor nedá prečítať, Diagramy to povedia namiesto plátna a nič doň
nezapíšu.

## Spoločná úprava

Diagram otvorený z LosOS Cloud je živý: otvorte ten istý súbor v inej
karte alebo na inom počítači a všetci upravujú jeden diagram. LosOS Cloud
ho drží v tej istej živej miestnosti ako textový súbor a každú zmenu o
chvíľu zapíše do súboru, takže nie je čo ukladať. Obrázok pridaný do
`.canvasx` ide do súboru hneď. Profilové obrázky všetkých,
ktorí ho majú otvorený, sú v hornej lište. Ukazovateľ každého človeka sa hýbe
na plátne ostatných s jeho profilovým obrázkom a menom vedľa a jeho výber je
orámovaný jeho farbou. Človek z iného zariadenia má namiesto obrázka iniciály,
pretože stránka načítava obrázky iba zo svojho zariadenia. Späť vráti vaše
vlastné zmeny, nie zmeny niekoho iného.

Zdieľajte diagram s niekým na inom zariadení a otvorí sa mu v
Diagramoch z **Zdieľané s vami**, v tej istej miestnosti. Zdieľanie iba na
čítanie ukáže diagram a neprijme zmenu. Keď dvaja zmenia súbor v tej
istej chvíli, ostanú obe zmeny.

## Zariadenia a stroje

- **Zariadenia.** Zariadenie, miestny alebo oficiálny edge, notebook,
  router, switch, prístupový bod Wi-Fi alebo internet: karta s ikonou a
  názvom zariadenia, zapísaná ako textová karta s `losos.device`, takže
  Obsidian ukáže jej slová. Šípky medzi zariadeniami sú obyčajné šípky.
- **Stroje.** **Stroj** uvádza virtuálne stroje, ktoré si toto zariadenie
  objednalo v sieti mesh. Položte jeden a jeho karta ukáže každú kópiu a
  čo robí, znova načítané každých 20 sekúnd; panel vlastností odkazuje na
  stránku Stroje. Karta môže tiež naplánovať stroj z obrazu. Zariadeniu,
  ktoré nezdieľa svoj disk so sieťou mesh, sa stroje neponúkajú.

## Ako je postavený

Diagramy sú súčasťou administračného rozhrania: `src/lab/app.tsx` je
obrazovka, samostatný súbor kódu, stiahnutý pri prvom otvorení, a postavený z
tých istých komponentov, paliet, ikon a jazykov ako každý panel. Dokument,
jeho úpravy, Späť a šablóny sú Rust crate `admin-ui/lab/core`
(`losos-lab-core`), ktorý nix zostaví pre wasm32 pred zostavením samotného
rozhrania. Bezpečnostná politika obsahu administračnej stránky obsahuje
`'wasm-unsafe-eval'`, aby ho prehliadač mohol skompilovať; stránka tak
smie skompilovať WebAssembly a nič viac a skripty stále prichádzajú iba z
vlastných súborov zariadenia. Stránka kreslí plátno ako SVG.

## Ako ho meniť

- Stránka je v `admin-ui/app/src/lab/`: `stage/` kreslí plátno a spracúva
  ukazovateľ a klávesy, `panels/` obsahuje lišty a panely, `ops/` to, čo
  robí každá akcia, a `live/` spoločnú miestnosť a ukazovatele.
  `bun run lab:core` zostaví jadro do `src/lab/core-pkg/` (v gitignore;
  potrebuje cargo s cieľom `wasm32-unknown-unknown` a `wasm-bindgen`
  0.2.127) a potom `bun run dev` obslúži stránku na `/diagrams`.
- `tests/diagrams.browser.ts` skontroluje plátno pod vlastnou politikou
  stránky (karty, šípky, prichytávanie, skupiny, Späť, súbor z Obsidianu,
  obrázky), `tests/diagrams-files.browser.ts` súbory a LosOS Cloud,
  `tests/diagrams-address.browser.ts` súbor vybraný v LosOS Cloud a súbor,
  ktorý sa nedá prečítať, a `tests/diagrams-live.browser.ts` dvoch ľudí v jednej miestnosti.
  `nix/tests/diagrams.nix` spustí zariadenie a urobí snímky obrazovky a
  `nix/tests/diagrams-together.nix` spustí dve zariadenia, zdieľa diagram z
  jedného na druhé a nechá oboch ľudí v ňom kresliť.
- Rozhranie jadra opisuje `admin-ui/lab/core/README.md`.
