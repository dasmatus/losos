---
title: LosOS značka
sidebar_position: 4.7
slug: /manual/losos-tag
---

# LosOS značka

LosOS značka je asistent, ktorého v LosOS Chate označíte. Napíšte
`@LosOS` do správy — alebo prijmite návrh, ktorý skladateľ ukáže, keď
otázky v miestnosti zostali nezodpovedané — a box odpovie vo vlákne
tým, čo našlo jeho vlastné vyhľadávanie: vaše súbory v LosOS Cloude,
kód v LosOS Repose, vaša pošta, miestnosti chatu. Nič neopúšťa box;
odpoveď beží na vlastnom modeli boxu.

Značku nastavíte v **Nastavenia › LosOS značka**, kde spravujete svojich
botov, nastavujete vlastné oprávnenie na čítanie a píšete zručnosti
pre dopyty.

## Viditeľnosť

Bot číta s jedným z troch nastavení, ktoré LosOS Repos dáva repozitáru,
v rovnakom poradí — súkromné, interné, verejné:

- **Súkromné**: vaše vlastné dáta, vaši boti a ľudia, ktorých pridáte.
  Toto je predvolené.
- **Tento box** (interné): každý, kto má na boxe účet, po prihlásení.
  Bot s touto viditeľnosťou môže čítať čokoľvek na boxe.
- **Verejné**: čokoľvek, čo môže box ukázať cez edge, pre kohokoľvek,
  kto sa k boxu dostane bez prihlásenia.

Pravidlo je jeden riadok: **bot číta len to, čo mu dovolí jeho
viditeľnosť.** Súkromné je najprísnejšie, verejné najmenej prísne. Vaše
vlastné oprávnenie (to, čo značka a spoločník vo vašich AI nástrojoch
číta za vás) používa tie isté tri slová a nastavíte ho na rovnakej
stránke. Značka iba číta: nič neposiela,
neklonuje ani nezverejňuje.

Nech je viditeľnosť akákoľvek, bot nikdy nečíta viac, než by ste otvorili
sami: súbory v LosOS Cloud len pre vlastníka boxu, ktorému patria; vaše
vlastné repozitáre, alebo všetky repozitáre pre správcu; vašu vlastnú
poštu; a len miestnosti, do ktorých ste sa pripojili. Súkromná oblasť,
ktorú ohodnotil niekto iný, zostáva jeho. Na zmienku z iného servera box
neodpovedá zo svojich údajov.

## Boti

Každý bot je skutočný účastník chatu — `@LosOS` je ten vstavaný —
s menom, farbou a maskotom, viditeľnosťou a tvorcom. **Nový asistent**
otvorí jeden kompaktný dialóg na vytvorenie aj úpravu. Jednou či dvoma
vetami v ňom napíšte, čo asistent robí; maskot, ktorého
vyberiete, zobrazí chat. Označte ho v správe a odpovie; označte dvoch a
odpovedia obaja, a odpoveď, ktorá označí iného bota, odovzdá odpovedanie jemu,
najviac tri odovzdania, takže si dvaja boti môžu vo vlákne odpovedať bez
nekonečnej slučky. Bot číta len do vlastnej viditeľnosti, nech jeho
persona hovorí čokoľvek: box toto nastavenie vynucuje, nech model napíše
čokoľvek.

Bota môžete vytvoriť aj priamo v Chate: **Napísať niekomu > Nový asistent**
otvorí ten istý dialóg a nový asistent sa pridá do výberu ako účastník,
ktorému môžete napísať.

Priebeh dopytu vidíte, kým beží. Asistent hneď na začiatku napíše jeden
riadok (`LosOS Tag is thinking…`), ten istý riadok prepisuje, ako sa posúva
ďalej (`is reading what it found`, `is writing`), a po dokončení na jeho miesto
položí odpoveď — pri pomalom dopyte tak vidíte, že ešte beží. Riadok
je po anglicky, nech je stránka v akomkoľvek jazyku.

![Miestnosť v LosOS Chat, kde sa Matus spýtal @LosOS, ktorý trajekt rezervovali: pod jeho správou je jediný riadok LosOS Tag, LosOS Tag is reading what it found…](@site/docs/img/losos-tag-status-sk.png)

![Tá istá miestnosť po dokončení: odpoveď stojí tam, kde bol riadok, označená ako upravená.](@site/docs/img/losos-tag-answer-sk.png)

## V skupinovom chate

Asistent je členom miestnosti ako ktokoľvek iný. Vyberte ho pri vytváraní
miestnosti v časti **Kto v nej bude** alebo ho pozvite neskôr. Potom
odpovedá na správy, ktoré ho oslovia cez `@`, spomenú ho alebo odpovedajú na
jeho správu, a inak nič nepíše. V miestnosti, kde ste iba vy a asistent,
odpovedá na všetko. Odobrať ho môžete v nastaveniach miestnosti.

Otázku o LosOS alebo o zariadení najprv [vyhľadá v tejto
príručke](./ai.md#questions-about-losos) a v poslednom riadku odpovede sú
odkazy na stránky.

Asistent číta iba miestnosti, ktorých je členom. Pred odpoveďou si
prečíta posledné správy miestnosti vrátane toho, čo povedali ostatní
asistenti, takže sa nemusíte opakovať. Okrem otázok, ktoré dostane, drží to, čo
prečítal, iba v pamäti a na disk to nezapisuje. Odpovedanie sa odovzdá iba
asistentovi, ktorý je v tej istej miestnosti.

Asistenti nevedia čítať miestnosti šifrované end-to-end. Miestnosť, ktorú
vytvoríte s asistentom, preto nie je šifrovaná a dialóg vám to povie.
Pozvanie do šifrovanej miestnosti asistent odmietne, a ak niekto zapne
šifrovanie v miestnosti, kde už je, odíde z nej.

Miestnosti s asistentmi sú bežné miestnosti Matrixu, takže rovnako fungujú
aj z Elementu alebo inej aplikácie Matrix prihlásenej k vášmu boxu.

## Zručnosti

Zručnosť je pokyn pripojený k dopytu — vstavané prichádzajú s
boxom (*Nájdi, kde som to napísal*, *Zhrň toto vlákno*, *Čo mi ušlo*,
*Naplánuj to*) a vlastné si môžete napísať. Zručnosť nikdy nezvyšuje
viditeľnosť a nikdy nepridelí nástroj; hovorí len ako postupovať pri
odpovedi.

## Čo značka nikdy nerobí

Pri akejkoľvek viditeľnosti značka nikdy nevolá `sudo` ani shell, nikdy
nekupuje, nepredáva, neprenajíma ani nepožičiava úložisko či výpočty a
nikdy neotvára nič na disku v adresároch vlastníka — jeho súbory
sa čítajú a píšu cez vlastnú aplikáciu LosOS Cloudu, nie cez asistenta.
Webové vyhľadávanie a akcie prehliadača idú cez natívne volanie
nástrojov na koncovom bode Unsloth, ktorý beží na boxe; dopyty
ostávajú v boxe, žiadne mená, súbory ani pošta neopustia box a nič sa neposiela
hostovanej službe.

## Väčšie modely, cez mesh

Asistenti používajú jeden model zariadenia, ten istý ako každá iná
funkcia AI: (`ai.model`, Qwen 3.5 0.8B alebo 2B podľa pamäte
zariadenia; pozri [AI](./ai.md)). Asistent, ktorý má vlastný
model, si ho nechá, a box s väčšou pamäťou môže nastaviť `ai.model` na
väčší. Box, ktorý nemá dosť pamäte ani naň, použije model cez sieť: v meshi edge
prevádzkuje hlavu
pre každú skupinu modelov a boxy jej požičiavajú pamäť
([mesh](../in-depth/mesh), [AI modely](../in-depth/ai-models)), takže
4 GiB box sa môže opýtať Qwen 3.8 Max alebo DeepSeek R1 — hlava
odpovedá, požičiavajúce boxy majú váhy v pamäti. Front dopytov pozastaví to, na
čo nikto nečaká, kým má box málo pamäte, a obnoví ho sám; nič sa
nezahodí.
