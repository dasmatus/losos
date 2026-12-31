---
title: Aplikácie
sidebar_position: 4
slug: /manual/apps
---

# Aplikácie

## LosOS Cloud \{#losos-cloud}

Vaše súbory, fotky, kalendáre, kontakty a tabule, na
`https://<address>/cloud/`. Každý, kto sa môže prihlásiť cez LosOS Login
([Prihlásenie](sign-in-and-spare-key)), má vlastné. Aplikácia LosOS sa
s ním synchronizuje a kalendárové
aplikácie sa k nemu dostanú cez CalDAV a CardDAV. Podrobnosti sú v
[LosOS Cloud](losos-cloud). Na Prehľade ho otvoria dlaždice **Súbory** a
**Fotky**.

## LosOS Repos \{#losos-repos}

Vaše repozitáre, na `http://<address>/git/<účet>/<repozitár>.git`. LosOS
Git je vlastný Git server zariadenia. Človek, ktorého pozná LosOS Login, v
ňom má účet od prvej návštevy, pod tým istým menom. Počítač klonuje a
pushuje s vlastným tokenom, ktorý si git pýta ako heslo: vyrobí ho
`losos repos setup` ([Terminálový klient](terminal)). Vlastná konfigurácia
zariadenia je súkromný repozitár `notshared/losos-config`
([Správa](../in-depth/administration)). Adresy na klonovanie používajú adresu,
na ktorej ste zariadenie otvorili. Ak zariadenie nie je na kód, vypnite LosOS
Repos na paneli **Obchod**.

## LosOS Sheets

Tabuľka, ktorá je zároveň databázou, na `https://<adresa>/sheets`. Stĺpec
`mdx` sa vykresľuje so sanitizérom zariadenia. Excel súbory sa dajú importovať
a zošit sa exportuje ako súbor `.sheets` (tar.xz). Viac v časti [LosOS
Sheets](sheets).

## Panel Obchod \{#the-apps-pane}

**Obchod** v bočnom paneli sa otvorí na vašich vlastných aplikáciách,
aplikáciách, ktoré na boxe bežia, niekoľkých veciach, ktoré môžete pridať, a
nastaveniach LosOS Cloud a LosOS Repos. **Vytvoriť aplikáciu** je hore. Všetko
ostatné má vlastnú stránku pod položkou Obchod v bočnom paneli:

- **Nainštalované** uvádza všetko, čo prišlo z obchodu, kam a kedy.
- **MCP / asistenti** obsahuje doplnky pre asistentov.
- **Systémové služby**, **Automatizácia**, **Súbory** a **Médiá** obsahujú
  služby, ktoré box dokáže spustiť. **Systémové služby** obsahujú všetky,
  zoskupené podľa toho, na čo slúžia.
- **Zručnosti** a **Šablóny** obsahujú pokyny pre asistentov a dokumenty pre
  LosOS Office.
- **Zdieľanie** obsahuje zručnosti a nastavenia, ktoré zdieľali ľudia na boxe.

Naprieč všetkým hľadáte cez vyhľadávanie boxu (`Ctrl` + `Shift` + `P`).
Zoznam služieb je súčasťou LosOS a je k dispozícii aj bez internetu. Zoznamy
doplnkov a zručností pochádzajú z internetu a box si ich uchováva. Ak niektorý zdroj
neodpovie, stránka hneď ukáže zvyšok a pomenuje zdroj, ktorý sa nepodarilo
prečítať, s tlačidlom **Skúsiť znova**.

![Obchod: vaše aplikácie, aplikácie na boxe, ďalšie na pridanie a stránky pod položkou Obchod v bočnom paneli.](@site/docs/img/apps-sk.png)

## Doplnky a služby \{#add-ons-and-services}

Obchod má doplnky pre asistentov (servery MCP) a pre správcu aj služby.
Uvádza sa len to, čo box dokáže spustiť
sám: balík z npm, PyPI alebo crates.io, alebo obraz. Každý beží vo vlastnom
kontajneri, predvolene ako účet `notshared`, bez ďalších oprávnení a s jedným vlastným
priečinkom.

Služby sú zo zoznamu na
[awesome-selfhosted.net](https://awesome-selfhosted.net), ktorého názvy a
popisy majú licenciu
[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). Stĺpec Autor
vedie na účet na GitHube alebo inej platforme, kde je zdrojový kód služby. Každá
bola
spustená tak, ako ju spúšťa box, a ponúkajú sa len tie, ktorých stránka
odpovedala. Služba sa vynechá, keď tú istú prácu robí aplikácia LosOS,
napríklad synchronizáciu súborov, chat, poštu, hosting Gitu, poznámky, fotky
alebo kancelárske dokumenty, a keď potrebuje port, ktorý používa LosOS.

Doplnok nainštalovaný do jedného asistenta je nástrojom tohto asistenta.
Doplnok nainštalovaný na celý box je nástrojom všetkých asistentov.

Služba sa pýta, pod ktorým účtom beží. **Vy** (`notshared`) je predvolený a
vždy k dispozícii: jej súbory sú vo vašom vlastnom šifrovanom priečinku.
**Mesh** (`shared`) sa ponúka, kým box zdieľa úložisko v sieti mesh, a
**Lokálne brány** (`kindashared`), kým zdieľa s bránami vlastnej siete;
súbory služby sú potom v priečinku tohto účtu. Stranu, ktorá je vypnutá,
nemôžete zvoliť a box ju tiež odmietne. Keď sa strana neskôr vypne, jej
služby sa zastavia a znova sa spustia, keď sa vráti. Služba beží na
vlastnom [Dockeri](../in-depth/docker.md) daného účtu. Doplnky bežia vždy ako
`notshared`. Služba s webovou stránkou dostane port z `losos.apps.ports` ako
aplikácia a otvoríte ju v časti [Aplikácie a služby](#installed-apps).

Doplnky pochádzajú od komunity, preto sa inštalujú a spúšťajú iba vtedy, keď
sa box priamo spojí s oficiálnym edge. Za lokálnou edge bránou alebo bez edge
si zoznam môžete prezrieť, ale inštalovať z neho nemôžete a asistenti už
nainštalované doplnky nevolajú. Služby a zručnosti edge nepotrebujú.

## Nastavenia pre všetkých \{#settings-for-everyone}

Na konci prvej stránky obchodu majú LosOS Cloud aj LosOS Repos rozbaľovaciu
sekciu s nastaveniami, ktoré platia pre každý účet v danej aplikácii.

Pre LosOS Cloud: koľko dní kôš drží vymazaný súbor. Prázdne pole ho drží
30 dní.

Pre LosOS Repos: či niečo vidia iba prihlásené účty, či nový repozitár
začína ako súkromný, verejný alebo ako posledný repozitár účtu a či push
do repozitára, ktorý ešte neexistuje, ho vytvorí.

![Obchod s nastaveniami pre všetkých v LosOS Cloud a LosOS Repos.](@site/docs/img/apps-site-settings-sk.png)

Ako každé iné nastavenie ich použijete tlačidlom **Použiť**. Zariadenie ich
nastaví znova pri každom štarte aplikácie, takže zmena urobená vnútri
aplikácie nevydrží. Vlastné nastavenia každého účtu zostávajú v aplikácii.

## Aplikácie a služby \{#installed-apps}

Každá aplikácia na zariadení beží ako stack na Dockeri účtu, ktorému patrí,
nikdy ako root. Aktualizácia, ktorá nefunguje, sa sama vráti na
predchádzajúcu verziu. Aplikácia vo formáte aplikácií LosOS
([Formát aplikácií](../in-depth/app-format)) beží ako `notshared`, na strane
disku vlastníka.

- Nedostane žiadne ďalšie práva ani prístup ku klastru.
- Jej úložisko sú priečinky pod `/home/<user>/data/apps/<name>`. Keď úložisko
  zdieľajú aspoň tri zariadenia, sú tieto priečinky
  [uložené na troch](../in-depth/docker-volumes.md#apps) a šifruje ich to vaše.
- Dostane jeden vlastný port z `losos.apps.ports`, predvolene 30000 až
  30099, a dosiahne ho len vaša lokálna sieť. Port sa otvorí hneď, ako
  aplikácia beží, a zavrie sa, keď sa zastaví.

**Aplikácie a služby** na prvej stránke obchodu uvádzajú každú aplikáciu a
každú službu z obchodu s jej stavom a účtom, pod ktorým beží.

- Stav je **Inštaluje sa**, **Spúšťa sa**, **Beží**, **Nefunguje** alebo
  **Zastavené** a zoznam ho sleduje bez obnovenia stránky. Keď ukážete na
  **Nefunguje**, prečítate si prečo.
- **Otvoriť** prejde na jej stránku, na vlastnom porte adresy, ktorú
  používate. Je tam, kým aplikácia alebo služba beží a má stránku.
- **Upraviť** otvorí jej [súbor Compose](#edit-a-compose-file). Službu môže
  upraviť iba správca.
- Špendlík ju dá v bočnom paneli pod **Pripnuté**
  ([Pripnuté položky](admin-pages#pins)).
- **Odstrániť** ju zo zariadenia odstráni. Pri aplikácii sa najprv opýta.
  Priečinok s dátami zostane, takže inštalácia pod rovnakým názvom dáta opäť
  nájde. Službu môže odstrániť iba správca.

Kým v zozname nič nie je, nezobrazuje sa. Rovnaký stav a stránku ukazuje aj
stránka **Nainštalované** a vyhľadávanie zariadenia.

### Úprava súboru Compose \{#edit-a-compose-file}

Súbor Compose určuje, ktorý obraz aplikácia alebo služba spúšťa, s akými
nastaveniami a s akými priečinkami. Keď niektorá ukazuje **Nefunguje**, môžete
súbor opraviť sami:

1. V jej riadku stlačte **Upraviť**. Stránka ukáže, prečo nefunguje, a pod tým
   súbor. Pri službe z obchodu, ktorú nikto nezmenil, je to súbor, z ktorého
   ju LosOS spúšťa.
2. Zmeňte súbor. Editor počas písania navrhuje kľúče
   ([Pomoc pri písaní kódu](../reference/code-editors.md)). Súbory, ktoré
   súbor Compose potrebuje vedľa seba, majú vlastné karty; nový pridáte cez
   **Pridať súbor**.
3. Zariadenie text počas písania kontroluje. Ak by ho nespustilo, stránka
   povie prečo a **Uložiť a reštartovať** sa nedá stlačiť.
4. Stlačte **Uložiť a reštartovať**.

Ak sa uložená verzia nespustí, beží ďalej tá predchádzajúca, ak nejaká bola.
**Načítať verziu, ktorá fungovala** potom vráti do editora posledný súbor,
ktorý bežal.

Zmenená služba používa váš súbor, kým nestlačíte **Použiť verziu z obchodu**.
Jej dáta zostanú v oboch prípadoch.

Vlastnú aplikáciu pridáte tak, že hore v obchode stlačíte **Pridať z Compose**,
pomenujete ju a napíšete jej súbor vo
[formáte aplikácií LosOS](../in-depth/app-format).

:::warning[Heslá v súbore]
Súbor služby môže obsahovať heslá, ktoré pre ňu zariadenie vytvorilo. Otvoriť
ho môžu iba správcovia.
:::

:::note[Aplikácie zo starších zariadení]
Zariadenie, ktoré kedysi inštalovalo Helm charty, ich tu tiež uvádza. Bežia
ďalej a **Odstrániť** ich odstráni; znova sa inštalujú cez obchod.
Ak chcete inštalovanie vypnúť, nastavte `losos.apps.enable` na false v
paneli **Rozšírené**.
:::

## Štatistiky \{#statistics}

**Nastavenia › Štatistiky** ukazujú, ako často niekto otvoril vaše
nainštalované aplikácie. Vidíte žiadosti za poslednú hodinu, minútu po
minúte, a koľko z nich skončilo chybou. Vidíte aj to, koľko zariadenie
odoslalo a ako dlho trvali najpomalšie odpovede. Každá aplikácia je
uvedená so svojím portom. Počítadlá začínajú odznova, keď sa zariadenie
reštartuje.

![Nastavenia › Štatistiky: požiadavky, chyby servera, odoslané dáta a otvorené spojenia za poslednú hodinu, stĺpec za každú minútu a odpovede podľa druhu.](@site/docs/img/statistics-sk.png)

Widget **Štatistiky** ukáže poslednú hodinu na Prehľade. Pridáte ho cez
**Pridať widget**. Kliknutím naň otvoríte celú stránku.

## Vaše aplikácie \{#your-apps}

Malé vlastné aplikácie, nákupný zoznam, rozpis domácich prác, zoznam kníh,
ktoré opíšete a AI na zariadení napíše
([Vytvoriť s AI](../in-depth/widget-builder)). Sú pod **Vaše aplikácie** na
stránke Obchod. **Vytvoriť aplikáciu** otvorí editor: aplikáciu opíšte na
karte **Vytvoriť s AI** alebo napíšte jej kód na karte **Kód**. Náhľad vedľa
je skutočná aplikácia, takže ju môžete používať ešte pred uložením. Čo do nej
zadáte, si neuloží; uložená aplikácia si údaje drží na zariadení. Karta **Kód**
počas písania navrhuje komponenty, ich vlastnosti a údaje zariadenia a vyznačuje
chyby ([Pomoc pri písaní kódu](../reference/code-editors.md)).

Každá uložená aplikácia má vlastnú stránku. Aplikácia je jeden komponent
React zložený z komponentov LosOS, ktorý zariadenie pri uložení skontroluje
a preloží. Beží len vo vašom prehliadači, v sandboxovanom rámci bez prístupu
k zariadeniu okrem vlastných údajov. **Upraviť** ju znova otvorí v editore a
**Odstrániť** ju zo zariadenia zmaže so všetkým, čo sa do nej zadalo.

Každá aplikácia má aj vlastný súkromný repozitár v LosOS Repos, pomenovaný
podľa nej (`app-chores` pre aplikáciu s názvom Chores), a každé uloženie je
v ňom commit. **Zdroj** na stránke aplikácie ho otvorí. Naklonujte ho,
upravte `app.jsx` a pošlite zmenu (push): do minúty ju zariadenie
skontroluje tak ako pri uložení a aplikácia ju spustí. Ak sa zmena nedá
preložiť, aplikácia zostane taká, aká bola, jej stránka povie prečo a
zariadenie pridá commit, ktorý aplikáciu vráti, takže to uvidíte aj pri
ďalšom `git pull`. Súbory, ktoré do repozitára pridáte, v ňom zostanú, a
údaje aplikácie v ňom nie sú. Keď aplikáciu odstránite, repozitár v LosOS
Git zostane; ak ho nechcete, zmažte ho tam. Keď je LosOS Repos vypnutý,
verzie si drží zariadenie samo.

## Aplikácie vytvorené pre zariadenie \{#apps-made-for-the-box}

Aplikácie môžu prísť aj ako súbor Compose vo
[formáte aplikácií LosOS](../in-depth/app-format), ktorý napíšete vy alebo
ktorý za vás pošle nejaký program. Bežia ako
`notshared`, zobrazia sa v **Aplikáciách a službách** a **Upraviť** otvorí
ich súbor ([Úprava súboru Compose](#edit-a-compose-file)).
