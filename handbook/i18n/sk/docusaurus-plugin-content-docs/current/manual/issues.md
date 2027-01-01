---
title: Úlohy v LosOS Repos
sidebar_position: 4.55
slug: /manual/issues
---

# Úlohy v LosOS Repos

![Projekt salmon-linux v LosOS Repos: jeho úlohy zoskupené podľa stavu, každá s kľúčom, prioritou, štítkami, termínom a riešiteľom, a v bočnom paneli Doručené, Moje úlohy a projekty.](@site/docs/img/git-issues-sk.png)

LosOS Repos drží úlohy zariadenia: chyby, práce a nápady, pre kód aj pre
čokoľvek iné. Nájdete ich pod **Úlohy** v bočnom paneli LosOS Repos, na adrese
`https://<box>.local/repos/issues`, v jednom zozname pre všetky projekty na
zariadení.

## Projekty a kľúče \{#projects-and-keys}

Každá úloha patrí do projektu a každý projekt má krátky kľúč. Úloha sa volá
kľúčom a číslom: `BT-12` je úloha 12 projektu s kľúčom `BT`. Toto meno sa
nikdy nezmení, takže ho môžete pokojne napísať do commitu, chatu alebo
e-mailu.

Repozitár dostane vlastný projekt, keď niekto prvýkrát otvorí jeho
**Úlohy**. Kľúč vznikne z mena repozitára a čísla úloh projektu sú čísla
repozitára: `BT-12` a `backup-tool#12` sú tá istá úloha. Projekt môže
existovať aj bez repozitára, pre prácu, ktorá nie je kód. Vytvorí ho **Nová
tabuľa** na stránke **Všetky úlohy** a v bočnom paneli. Potom sa otvorí jeho
tabuľa s novou úlohou pripravenou na vyplnenie. Kým na zariadení nie je žiadny
projekt, zoznamy úloh ukazujú **Nová tabuľa** namiesto **Nová úloha**, lebo
každá úloha patrí do projektu. Projekt je buď súkromný, otvorený len ľuďom,
ktorých doň pridáte, a tým, ktorí vidia jeho repozitár, alebo otvorený každému
s účtom na zariadení, ktorý potom môže jeho úlohy aj meniť.

## Stav, priorita a ostatné \{#status-priority-and-the-rest}

Úloha prechádza pracovným postupom projektu. Nový projekt má šesť stavov:
Backlog, Todo, In Progress, In Review, Done a Canceled. Každý stav je jedného
z piatich druhov: zásobník, na rade, rozpracované, hotové a zrušené.
Zoznamy, nástenka aj uzatváracie slová nižšie sa riadia druhom, takže
projekt môže stavy premenovať alebo pridať vlastné.

Okrem stavu má úloha:

- prioritu: naliehavá, vysoká, stredná, nízka alebo žiadna;
- jedného riešiteľa;
- štítky; keď napíšete nové meno, vytvorí sa nový;
- odhad v bodoch (1, 2, 3, 5, 8, 13 alebo 21);
- termín;
- cyklus (pozri nižšie);
- nadradenú úlohu, čím sa z nej stane podúloha. Nadradená úloha ukazuje,
  koľko jej podúloh je hotových.

Dve úlohy môžu súvisieť: jedna blokuje druhú, jedna je duplikátom druhej,
čím sa duplikát zruší, alebo jednoducho súvisia.

Každá úloha uchováva svoju históriu: kto ju vytvoril, každú zmenu stavu,
priority, riešiteľa, štítku či cyklu, každý komentár a commity a pull
requesty, ktoré ju spomenuli.

![Úloha SL-7 otvorená vedľa zoznamu: stav, priorita, riešiteľ, štítok, cyklus, odhad a repozitár, rozdelenie na menšie úlohy, podúlohy a pole na komentár.](@site/docs/img/git-issue-sk.png)

### Písanie komentára

Pole pod úlohou je rovnaké ako v [LosOS Chate](./chat.md). Napíšte text a
stlačením `Enter` ho odošlite, `Shift+Enter` začne nový riadok. Vedľa textu:

- spinka priloží súbory z vášho počítača, každý do 100 MiB. Súbory môžete do
  poľa aj presunúť myšou alebo prilepiť;
- oblak priloží súbory z LosOS Cloud a smajlík otvorí výber emoji;
- mikrofón nahrá hlasovú správu. Ďalším stlačením ju odošlete.

Súbory otvorí každý, kto vidí projekt. V rovnakom poli sa píše aj nová
úloha a popis, ukladá však `Ctrl+Enter`.

## Zoznamy, nástenka a pohľady \{#lists-the-board-and-views}

**Moje úlohy** ukazuje, čo riešite vy, naprieč všetkými projektmi.
**Všetky úlohy** ukazuje všetko, čo smiete vidieť. Projekt má svoje úlohy,
svoj **Zásobník** s úlohami, ktoré nikto nezačal, a svoje **Cykly**.

Každý zoznam môžete zobraziť ako zoznam zoskupený podľa stavu alebo ako
nástenku so stĺpcom pre každý stav. Na nástenke kartu potiahnete do iného
stĺpca, aby ste zmenili jej stav, alebo hore a dole, aby ste zmenili
poradie. **Filter** zúži zoznam podľa stavu, priority, riešiteľa, štítku,
cyklu a ďalšieho a **Zobrazenie** vyberie, ako sa zoskupuje a zoraďuje.
**Uložiť pohľad** uloží filter a rozloženie pod menom v bočnom paneli;
pohľad si môžete nechať pre seba alebo ho zdieľať s každým, kto vidí
projekt.

Tváre nad zoznamom patria ľuďom, ktorí jeho úlohy riešia. V otvorenej úlohe
sú pri nadpise **Aktivita** tváre všetkých, ktorí sa do nej zapojili. Keď na
ne ukážete, prečítate si mená.

Keď označíte úlohy zaškrtávacími políčkami alebo klávesom `X`, otvorí sa
lišta, ktorá zmení stav, prioritu, riešiteľa alebo štítky všetkým naraz.

![Ten istý projekt ako nástenka: stĺpec pre každý stav, úlohy ako karty a uloženie pohľadu.](@site/docs/img/git-issues-board-sk.png)

## Cykly \{#cycles}

Cyklus je úsek času, zvyčajne týždeň alebo dva, s úlohami, ktoré doň
patria. **Cykly** projektu ich vypíšu aj s tým, koľko ich úloh je hotových,
a **Tento cyklus** ukáže úlohy cyklu, ktorý beží dnes.

## Doručené \{#the-inbox}

**Doručené** vypíše, čo sa stalo s úlohami, ktoré sledujete: niekto vám
úlohu pridelil, spomenul vás cez `@`, napísal komentár, zmenil stav alebo
ju spomenul commit či pull request. Sledujete úlohu, ktorú ste vytvorili,
ktorú riešite, kde ste komentovali alebo vás niekto spomenul, a každú, pri
ktorej zapnete zvonček. Číslo pri **Doručené** počíta, čo ste ešte nečítali.

## Klávesnica \{#the-keyboard}

Všetko ide aj bez myši. Na stránkach úloh stlačte `?` a uvidíte zoznam.
Najčastejšie:

| Kláves | Urobí |
| --- | --- |
| `C` | novú úlohu |
| `J`, `K` | posun v zozname nadol a nahor |
| `Enter` | otvorí úlohu |
| `X` | označí ju |
| `S`, `P`, `A`, `L` | zmení jej stav, prioritu, riešiteľa alebo štítky |
| `0` až `4` | nastaví jej prioritu |
| `B` | prepne medzi zoznamom a nástenkou |
| `/` | hľadá v zozname |
| `Ctrl+K` | otvorí [vyhľadávanie](./admin-pages.md#search): nájde úlohu, projekt či pohľad alebo zmení otvorenú úlohu |

## Commity a pull requesty \{#commits-and-pull-requests}

Meno úlohy v správe commitu alebo v pull requeste ich prepojí: úloha ukáže
commit alebo pull request a Doručené to oznámi tým, ktorí úlohu sledujú.
Fungujú `BT-12`, `#12` aj `owner/repo#12`.

Uzatváracie slovo pred menom úlohu aj dokončí: `close`, `closes`, `closed`,
`fix`, `fixes`, `fixed`, `fixing`, `resolve`, `resolves` alebo `resolved`.
Commit s `Fixes BT-12` presunie BT-12 do Done, keď sa dostane do hlavnej
vetvy repozitára. Pull request, ktorý úlohu spomenie, ju presunie do In
Review, ak ju nikto nezačal, a keď sa pull request zlúči, úlohy, ktoré
podľa neho uzatvára, prejdú do Done. Úlohu spomenie aj vetva pomenovaná po
nej, napríklad `bt-12-free-space`.

Uzatváracie slová sú aj `replace`, `replaces` a `replaced` a tie zatvoria aj
pull request. Keď sa zlúči pull request s textom `Replaces #12` alebo niekto
pošle commit s týmto textom do hlavnej vetvy, pull request 12 sa zatvorí bez
zlúčenia a pribudne v ňom komentár s odkazom na to, čo ho nahradilo. Ak LosOS
Repos pre pull request 12 vytvoril úlohu, prevezme ju nový pull request.

Takto môže úlohu uzavrieť len ten, kto ju smie meniť. Pull request môže
nahradiť len ten, kto ho otvoril, alebo
[vlastník kódu](./losos-repos.md#code-owners) všetkých súborov, ktoré mení.
`Replaces` od kohokoľvek iného ho nechá otvorený. Rozhoduje, kto slovo
napísal, nie kto pull request zlúči. Pri commite poslanom do hlavnej vetvy
rozhoduje, kto ho poslal.

## S ostatnými aplikáciami \{#with-the-other-apps}

Z ponuky **⋯** navrchu úlohy:

- **Poslať e-mailom** otvorí LosOS Mail s menom a odkazom úlohy;
- **Zdieľať v chate** ju otvorí v LosOS Chat;
- **Pridať termín do kalendára** dá termín ako súbor kalendára;
- **Kontakt riešiteľa** otvorí riešiteľa v Kontaktoch.

Pravým tlačidlom na úlohe v zozname alebo na nástenke dostanete **Otvoriť
na novej karte**, **Kopírovať odkaz**, **Kopírovať kľúč a názov**,
**Pripnúť na bočný panel** a tie isté položky pre Mail a Chat.

**Vytvoriť úlohu** začne úlohu z inej aplikácie. Otvorí novú kartu s už
vyplneným názvom a textom, ktoré pred vytvorením môžete zmeniť:

- v LosOS Mail tlačidlo navrchu správy správu zacituje;
- v LosOS Chat ju zacituje ponuka správy;
- v LosOS Cloud ponuka pravého tlačidla na súbore odkáže na súbor;
- v Office a Poznámkach lišta nad vybranými slovami ich zacituje.

Správca si môže úlohu alebo projekt pripnúť na bočný panel správcovských
stránok špendlíkom navrchu a [vyhľadávanie](./admin-pages.md#search) na
správcovských stránkach nájde úlohy podľa slov alebo kľúča. Dlaždica
**Úlohy** na Prehľade ukazuje, koľko otvorených úloh je pridelených vám.
Keď napíšete `@` v popise, komentári alebo karte v LosOS Diagrams, ponúknu
sa úlohy popri ľuďoch a súboroch, a rovnako aj v tlačidle odkazu nad
vybranými slovami v Office a Poznámkach.

![Prehľad s dvoma pripnutými úlohami v bočnom paneli a dlaždicou, ktorá počíta tri otvorené úlohy.](@site/docs/img/issues-pins.png)

![Vyhľadávanie správcovských stránok s napísaným "free space", ktoré nachádza úlohu SL-6 v skupine úloh LosOS Repos.](@site/docs/img/issues-search.png)

Chat a Kontakty sú tam na každom zariadení, na ktorom bežia; Mail, keď zariadenie zdieľa a je v sieti mesh.
Každá vaša úloha s termínom je aj v odbere kalendára na
`https://<box>.local/repos/api/v1/tracker/calendar.ics`. Kalendárová
aplikácia sa naň prihlási vaším menom a prístupovým tokenom LosOS Repos s
rozsahom pre úlohy ako heslom.

Keď je v [Nastavenia → AI](./ai.md) zapnuté **Rozdelenie úloh**, **AI
boxu** pri úlohe ju vie **Rozdeliť na kroky**, z ktorých zaškrtnutím
urobíte podúlohy, alebo **Zhrnúť**, čo sa povedalo. Ten prepínač je
experimentálny a zostane vypnutý, kým ho nezapnete. Model beží na zariadení
a nič sa nezmení, kým nevyberiete, čo si nechať.

## Kto smie čo \{#who-may-do-what}

Kto vidí repozitár projektu, vidí aj jeho úlohy, môže ich komentovať a
otvárať nové; nová úloha od niekoho, kto repozitár smie len čítať, si
nechá názov a popis a nič iné. Na zmenu úlohy treba právo zápisu do
repozitára alebo projektu. Pracovný postup, štítky, cykly a členov projektu
menia jeho správcovia.

## Zariadenie, ktoré malo nástenky LosOS Cloud \{#a-box-that-had-losos-cloud-boards}

Nástenky LosOS Cloud sa prevezmú raz, pri prvom štarte s úlohami: každá
nástenka sa stane projektom so stĺpcami ako pracovným postupom, jej karty
úlohami so štítkami, riešiteľmi, termínmi a komentármi a jej členovia
členmi projektu. Nástenka, ktorá patrila repozitáru, sa prevezme do projektu
toho repozitára, a karta, ktorá odkazovala na jeho úlohu, presunie tú úlohu
namiesto toho, aby vytvorila druhú. Kópia v LosOS Cloud zostane, ako bola. Čo
sa prenieslo, je vypísané v `/var/lib/losos-repos/boards/import.json`.
