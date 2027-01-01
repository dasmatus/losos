---
title: Chat
sidebar_position: 4.6
slug: /manual/chat
---

# Chat

![Miestnosť repozitára v LosOS Chat s tým, čo tam napísal LosOS Repos.](@site/docs/img/chat-room.png)

LosOS Chat je komunikátor na zariadení pre každého, kto má účet v LosOS
Login.
Ľudia si píšu priame správy aj v miestnostiach, posielajú si obrázky a
súbory, odpovedajú vo vláknach a reagujú na správy. Priame správy a nové
miestnosti sú šifrované od konca po koniec, takže zariadenie ukladá len to,
čo samo nevie prečítať.

Chat používa Matrix, otvorený štandard na posielanie správ, a beží priamo na
zariadení. Nič neodchádza do cudzej služby. Server Matrix na zariadení je
Synapse. Zariadenie, ktoré malo chat ešte pred prechodom na Synapse, začína
s prázdnym chatom: staré konverzácie zostávajú v zdieľanom úložisku, ale chat
ich už nečíta.

## Kedy je chat k dispozícii

Chat je predvolene zapnutý na každom zariadení. Nepotrebuje sieť zariadení
(mesh), okrajový server ani zdieľané úložisko: má ho aj zariadenie, ktoré sa
používa samostatne. **Chat** je na bočnom paneli stránok správy hneď po
prevzatí zariadenia.

Chat patrí k účtu majiteľa na zariadení a všetko si ukladá do jeho
dátového priečinka, na šifrovanom disku zariadenia a v jeho zálohách.
Pripojenie k sieti, zdieľanie úložiska ani opätovné ukončenie zdieľania na
ňom nič nemení: miestnosti, správy a súbory zostávajú, kde sú. Zariadenie,
ktoré malo chat predtým na zdieľanej strane, presunie svoje správy do
priečinka majiteľa raz, pri prvom štarte po aktualizácii.

Rozprávať sa s ľuďmi na iných zariadeniach je samostatné nastavenie,
**Federácia** (`losos.chat.federation.enable`). S predvoleným názvom
`.local` dosiahne zariadenia vo vašej vlastnej sieti a nič iné.

Chat vypnete vypnutím `losos.chat.enable` v **Nastavenia** > **Rozšírené**.
Položka na bočnom paneli zmizne a adresa chatu vedie späť na stránky správy.

## Prihlásenie

Otvorte **Chat** na bočnom paneli alebo prejdite na
`https://<name>.local/chat/`. Chat je jedna zo [správcovských stránok](admin-pages), vedľa
rovnakého bočného panela. Konverzácie sa rozbalia pod položkou **Chat** na
tomto paneli a otvorená zaberá zvyšok okna. Na každej inej stránke ich podľa názvu ukáže šípka vedľa položky
**Chat**. V telefóne sa Chat otvorí na zozname.
Používa vaše prihlásenie do LosOS Login.
Samostatné heslo do chatu neexistuje.

Keď sa odhlásite z LosOS Login, odhlási sa aj chat. Keď správca niekoho
odstráni v **Nastavenia** > **Používatelia**, zariadenia tohto človeka sa z
chatu hneď odhlásia.

Adresa každého v chate je `@<prihlasovacie meno>:<name>.local`, napríklad
`@eva:mattbox.local`.

## Kľúče správ

Vaše šifrované správy potrebujú kľúče a chat ich za vás vytvorí a uloží.
Otvára ich prístupový kľúč (passkey), ktorým sa prihlasujete do LosOS Login.
Nemusíte si zapisovať žiadny kľúč.

Keď chat otvoríte prvýkrát, prehliadač vás požiada o tento prístupový kľúč.
Potvrďte ho tak, ako odomykáte tento počítač alebo telefón (odtlačkom prsta,
tvárou, PIN-om alebo bezpečnostným kľúčom). Chat potom vytvorí vaše kľúče,
zapečatí ich prístupovým kľúčom a zapečatenú kópiu uloží na box. Otvorí ju
iba váš prístupový kľúč: box, jeho správca ani ostatní ľudia na ňom nie.

Ak sa prihlasujete iba heslom, otvorte pod zoznamom konverzácií **Kľúče
správ** a kliknite na **Pridať prístupový kľúč**. LosOS Login si ešte raz
vypýta heslo a prístupový kľúč pridá do [vášho
účtu](sign-in-and-spare-key#your-account). Odvtedy si pri každom prihlásení
heslom vypýta aj prístupový kľúč, alebo overovaciu aplikáciu, ak ju máte.

Keď chat otvoríte v inom prehliadači alebo na inom počítači, prehliadač
raz požiada o prístupový kľúč a vaše staršie správy sa otvoria. Prístupový
kľúč sa musí dostať aj na to zariadenie: kľúč, ktorý synchronizuje váš
telefón alebo správca hesiel, funguje všade, kde ste doň prihlásení.
Bezpečnostný kľúč funguje tam, kam ho zapojíte.

Ak sa prehliadač nespýta sám alebo ste jeho výzvu zavreli, otvorte **Kľúče
správ**, kliknite na **Použiť váš prístupový kľúč** a potvrďte ho. Správa,
ktorú toto zariadenie ešte nevie prečítať, má pri sebe tlačidlo **Kľúče
správ**, ktoré otvorí to isté miesto.

Niektoré prístupové kľúče vás prihlásia, ale správy neotvoria, a **Kľúče
správ** to povedia. Často sú to kľúče pridané skôr, než to LosOS začal
vyžadovať. Odstráňte taký kľúč v časti **Nastavenia** > **Váš účet** a pridajte
ho znova.

Prístupový kľúč patrí jednej adrese boxu. Ak chat otvoríte na inej adrese,
napríklad pod iným menom boxu, žiadny prístupový kľúč tam zatiaľ vaše správy
neotvára. **Kľúče správ** vtedy ponúknu **Potvrdiť z iného zariadenia**:
porovnajte emoji, ktoré ukážu obe zariadenia, a potom kliknite na **Použiť
váš prístupový kľúč**. Na každej adrese to tak urobíte iba raz. IP adresa
prístupový kľúč mať nemôže, preto tam takto potvrdzujete každé nové
zariadenie.

Na zariadení, ktoré vaše správy číta, uvádzajú **Kľúče správ** vaše
zariadenia a každé z nich tam môžete overiť.

Ak prístupový kľúč stratíte, odstráňte ho v časti **Nastavenia** > **Váš účet** a
pridajte tam nový. Potom na zariadení, ktoré vaše správy stále číta, otvorte
**Kľúče správ** a kliknite na **Použiť váš prístupový kľúč**. Bez prístupového kľúča aj bez takého zariadenia neotvorí
staršie správy nikto, ani správca boxu. Prístupový kľúč, ktorý synchronizuje
váš správca hesiel, je bezpečnejší než kľúč uložený na jedinom zariadení.


## Super duper bezpečný režim správ

Super duper bezpečný režim správ pridáva samostatné SimpleX konverzácie,
jedna na jedného aj v skupinách, vedľa obyčajného Matrix chatu: žiadne
používateľské identifikátory, jednorazové pozvánky, Double-ratchet šifrovanie
od konca po koniec s postkvantovou ochranou, Tor; len text. Je predvolene zapnutý,
vypnúť sa dá v **Nastavenia** > **Funkcie**. Viac v časti [Super duper
bezpečný režim správ](super-duper-secure-messaging).

## Písanie ľuďom

- **Priama správa:** kliknite na **Napísať niekomu**, ikonu vedľa **Ľudia**, a vyberte človeka. V
  zozname je každý, kto má na zariadení účet v LosOS Login, aj každý z vašich
  [kontaktov](contacts), ktorý má adresu v chate. Tlačidlo **Chat** na
  stránke kontaktu otvorí tú istú konverzáciu. Tlačidlo značky pri človeku
  v tomto výbere mu pridá [značku](contacts#tags) do kontaktov; ak tam ešte
  nie je, pridá sa s ňou.
- **Asistent:** kliknite na **Nový asistent** vo výbere **Napísať niekomu**. Otvorí sa
  ten istý kompaktný dialóg ako v **Nastavenia > Asistenti**, kde nastavíte
  meno, farbu, maskota a viditeľnosť; po uložení sa asistent objaví v tomto výbere
  ako účastník, ktorému môžete napísať. Model asistenta nastavíte potom v nastaveniach.
- **Miestnosť:** kliknite na **Nová miestnosť**, plus vedľa **Miestnosti**, pomenujte ju a vyberte, či
  je na zariadení verejná, alebo len na pozvanie. Ľudí pozvete z hlavičky
  miestnosti.
- **Nájsť miestnosti**, ikona ľudí vedľa nadpisu **Miestnosti**, uvádza verejné miestnosti na zariadení.
- **Konverzáciu nájdete** vyhľadávaním hore na bočnom paneli (Ctrl+K).
  Hľadá konverzácie podľa názvu z každej stránky.

## V konverzácii

Keď podržíte ukazovateľ nad správou, môžete na ňu odpovedať, odpovedať vo
vlákne, upraviť ju alebo zmazať. Rýchle reakcie sa ukážu v lište pod ňou:
stlačením jednu pridáte a ďalším stlačením ju odstránite. To isté, a navyše
kopírovanie textu, ponúka kliknutie pravým tlačidlom na správu. Vlákna
miestnosti sú uvedené pod ňou na bočnom paneli, najnovšie prvé; kliknutím vlákno
otvoríte a šípkou hore sa vrátite.

Keď niekto píše, nad správami sa ukáže **Eva píše…** a vedľa názvu
konverzácie na bočnom paneli tri bodky; oboje zmizne, keď správu pošle
alebo prestane písať. V miestnosti sú pri oboch tváre ľudí, ktorí píšu,
a číslo počíta tých, čo sa nezmestili. Ukážte na konverzáciu na bočnom paneli a prečítate si
jej poslednú správu.

Obrázky, videá a súbory priložíte kancelárskou sponkou, vložením zo
schránky alebo pretiahnutím. V šifrovanej miestnosti sa zašifrujú skôr, ako
opustia váš prehliadač. Mikrofón nahrá hlasovú správu. Video alebo zvuk nad
4 MB sa načíta, až keď stlačíte prehrať.

Ak má zariadenie LosOS Cloud, tlačidlo s oblakom vedľa sponky pošle súbory
priamo z vášho Cloudu. Súbor, ktorý vám niekto pošle, má na svojej karte
tlačidlo s oblakom a v ponuke pravého tlačidla **Uložiť do LosOS Cloud**:
uloží sa dešifrovaný do priečinka **Chat** vo vašom Cloude a tlačidlo ho
potom otvorí tam. Keď v LosOS Cloud pošlete súbor do chatu, chat sa spýta,
do ktorej konverzácie má ísť.

## Formátovanie správy

Pole na písanie podporuje Markdown, rovnakú syntax ako Notes. Vidíte to
hneď počas písania: `**bold**`, `*italic*`, `~~strike~~`, `==highlight==`,
`` `code` ``, ohraničené bloky kódu, zoznamy, zoznamy úloh `- [ ]`, citáty
`>`, nadpisy, odkazy, tabuľky, matematika `$x^2$` a callouty `> [!tip]`.
Značky zostávajú v texte; sú stlmené, kým je kurzor vnútri, a zmiznú, keď
pokračujete ďalej. Žiadny panel nástrojov.

Enter odošle, Shift+Enter začne nový riadok (a pokračuje v zozname).

Správy prídu vykreslené rovnako: tučné, zoznamy, tabuľky, zoznamy úloh
(len na čítanie), matematika, callouty a farebný kód v jazykoch, ktoré
Notes farbí.

Čo Chat zámerne vynecháva z Notes a zobrazuje tak, ako je napísané:
`[[wikilinks]]` a `![[embeds]]` (chat nemá vault; pomocou @ prepojíte
osobu, súbor alebo issue), vlastnosti na začiatku, `%%comments%%` (skryli
by slová pred čitateľom), `#tags`, poznámky pod čiarou, komponenty MDX a
obrázky z webu (zobrazia sa ako odkaz).

Odoslaný je samotný Markdown, takže iné aplikácie pre Matrix ho zobrazia
ako obyčajný text.

Malý rad profilových obrázkov pod správou ukazuje, kto už čítal až potiaľto.

![Jurajova konverzácia s Evou Lipkovou v LosOS Chat: jej vlákno je riadok pod Eviným menom na bočnom paneli a vedľa je jeho upravená správa o časoch spúšťania, jej otázka s dvoma reakciami a odpoveďou vo vlákne, jeho odpoveď s obrázkom, a kancelárska spinka, tlačidlo cloudu a mikrofón.](@site/docs/img/chat-sk.png)

## GIFy

Správca môže ľuďom dovoliť posielať GIFy z GIPHY, z Tenoru alebo z oboch.
Dovtedy sú oba vypnuté, pretože GIF je obrázok od firmy mimo boxu a tá firma
vidí, kto si ho pozerá.

**GIPHY.** Získajte kľúč API na vývojárskom paneli GIPHY, potom v
Nastavenia › Rozšírené nastavte naň `chat.gifs.giphy.key` a v
`chat.gifs.giphy.rating` vyberte najsilnejšie hodnotenie, ktoré môže
vyhľadávanie ukázať (predvolene `g`). Potom GIPHY zapnite v Nastavenia ›
Funkcie; prepínač čaká na kľúč a bez neho ostáva GIPHY vypnuté. Tlačidlo GIF
vedľa tlačidla emoji v poli na písanie potom hľadá na GIPHY alebo ukáže, čo
je práve populárne, a kliknutím GIF pošlete. Podmienky GIPHY vyžadujú, aby
vyhľadávanie aj každý obrázok išli z prehliadača priamo do GIPHY, nikdy cez
box, takže GIPHY vidí, čo ľudia hľadajú a ktoré GIFy si pozerajú. Box si
nenechá žiadnu kópiu: správa obsahuje id GIFu a odkaz naň na GIPHY a iné
aplikácie pre Matrix ukážu tento odkaz. Značka GIPHY ostáva v spodnej časti
výberu; podržte ukazovateľ nad značkou vedľa nej a prečítate si, čo ide do
GIPHY, a kliknutím otvoríte podmienky a zásady ochrany súkromia GIPHY. Nový
kľúč GIPHY obmedzuje na 100 vyhľadávaní za hodinu pre celý box; GIPHY to
zruší, keď aplikáciu schváli.

**Tenor.** Google v júni 2026 zavrel vyhľadávanie Tenoru pre iné aplikácie,
preto karta Tenor vo výbere otvorí vlastnú stránku Tenoru na novej karte.
Skopírujte tam odkaz na GIF a vložte ho ako správu. So zapnutým
`chat.gifs.tenor.enable` ukáže LosOS Chat taký odkaz ako vlastné vloženie
GIFu od Tenoru. Toto vloženie načíta sledovače Googlu a Facebooku každému,
kto ho uvidí, a funguje len v prehliadačoch založených na Chromiu (Chrome,
Edge, Brave a aplikácia LosOS vo Windows); iné prehliadače ukážu odkaz.

V Super duper bezpečnom režime správ sa GIFy nikdy neponúkajú.

## Iné aplikácie pre Matrix

Iné aplikácie pre Matrix, napríklad Element v telefóne alebo v počítači,
sa do chatu na zariadení prihlasujú cez LosOS Login:

1. V aplikácii zvoľte prihlásenie na iný server a zadajte adresu
   zariadenia, napríklad `https://mattbox.local`.
2. Zvoľte **Continue with LosOS Login**. Aplikácia otvorí LosOS Login v
   prehliadači; prihláste sa tam rovnako ako na stránkach správy.
3. Späť v aplikácii ste v chate ako vy, s vašimi miestnosťami a ľuďmi.

Aplikácia musí dôverovať certifikátu zariadenia: najprv si na tom
zariadení nainštalujte certifikát zariadenia (ponúka ho sprievodca prvým
spustením), alebo sa k zariadeniu pripájajte cez edge, ktorého názvy majú
certifikáty, ktorým dôveruje každé zariadenie. Rovnako ako stránka chatu,
aj iné aplikácie sa k zariadeniu dostanú z jeho siete alebo cez edge.

Takáto aplikácia zostane prihlásená, kým sa v nej neodhlásite alebo kým
vás niekto neodstráni zo zariadenia, čo odhlási všetky vaše zariadenia v
chate. Odhlásenie z LosOS Login v prehliadači aplikáciu neodhlási. Kto je
obmedzený na vlastný účet alebo stlmený, je obmedzený či stlmený aj v
aplikácii.

Hovory začaté v LosOS Chat zvonia len v LosOS Chat.

Ak ťa prihlásená aplikácia zrazu znova žiada o prihlásenie,
prihlás sa ešte raz cez LosOS Login. Box si vedie zoznam, ktoré zariadenia
chatu patria stránke chatu; keď sa tento zoznam nedá prečítať, box ho
zostaví znova a aplikácia prihlásená predtým sa potom počíta ako stránka
chatu a musí sa prihlásiť znova. Samotný LosOS Chat sa to netýka.

## Iné LosOS boxy \{#other-losos-boxes}

Chat dosiahne LosOS boxy vo vašej sieti. Napíšte z `mattbox.local` na
`@eva:kitchenbox.local` a správa ide z jedného boxu na druhý bez toho, aby
opustila sieť. Box s menom `.local` odpovedá iným chatovým serverom len zo
siete, v ktorej je.

![Tá istá miestnosť v chate druhého boxu, pridaná z kitchenbox.local.](@site/docs/img/chat-other-box.png)

Aby sa dalo písať aj na servery Matrix na internete, zariadenie potrebuje
vlastnú doménu, ktorú dosiahnu. `losos.chat.federation.enable` v
**Nastavenia** > **Rozšírené** spojenie s inými servermi úplne vypne.

Repozitár v [LosOS Repos](losos-repos#a-chat-room-for-a-repository) tu môže mať
miestnosť, kam LosOS Repos píše, čo sa v ňom deje. Ľudia z iných boxov sa do
LosOS Repos prihlasujú aj svojou chatovou adresou.
