---
title: Offline a inštalácia webovej aplikácie
sidebar_position: 1.6
slug: /manual/offline-and-installing
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import {AppStores} from '@/components/get-app';

# Offline a inštalácia webovej aplikácie

Webovú aplikáciu zariadenia si môžete nainštalovať do počítača alebo
telefónu ako aplikáciu a svoje stránky si ukladá v prehliadači, takže sa
otvoria aj vtedy, keď zariadenie nie je dostupné.

## Inštalácia \{#installing-it}

- **Chrome, Edge a ďalšie prehliadače založené na Chromiu.** Keď
  prehliadač dokáže webovú aplikáciu nainštalovať, banner hore na stránke
  ponúkne **Nainštalovať LosOS**. Zvoľte **Nainštalovať**, alebo použite
  tlačidlo inštalácie v adresnom riadku prehliadača.
- **Safari na iPhone a iPade.** Ťuknite na **Zdieľať** a potom na
  **Pridať na plochu**. Banner na stránke hovorí to isté.
- **Firefox** webové aplikácie v počítači neinštaluje. Webová aplikácia
  funguje v karte ako doteraz.

Zatvorenie bannera sa uloží v tomto prehliadači.

## Čo funguje offline \{#what-works-offline}

Keď webovú aplikáciu prvýkrát otvoríte a zariadenie je dostupné,
prehliadač si uloží jej stránky. Potom, keď zariadenie nie je dostupné, sa
stránky stále otvoria a banner hore hlási **Offline**. Prehliadač
kontroluje, či je zariadenie znova dostupné, a banner zmizne sám, keď je.

![Stránka Prehľad v režime offline s horným pruhom upozorňujúcim, že zariadenie nie je dostupné a uložené stránky sa stále otvárajú, tlačidlom opakovania a štítkom Offline v päte bočného panela.](@site/docs/img/offline-banner-sk.png)

Offline sa webová aplikácia otvorí pre osobu, ktorá sa na tomto zariadení
prihlásila naposledy. Ukladá len to, kto to bol, nikdy heslo ani kľúč, a vymaže
to, keď sa odhlási. Kto sa v tomto prehliadači neprihlásil, uvidí
prihlasovaciu stránku, ktorá potrebuje zariadenie.

Stránky offline ukazujú to, čo si prehliadač uložil. Všetko, čo od
zariadenia žiada nové údaje, počká, kým bude znova dostupné.

## Offline dokumenty \{#offline-documents}

Dokumenty, ktoré ste otvorili, ostávajú uložené v tomto prehliadači,
samostatne pre každý box a každú osobu. Keď box nie je dostupný, otvorí sa
uložená kópia.

Zmeny vykonané offline sa uložia do fronty a odošlú, keď box znova odpovie.
Prehliadače s Background Sync ich môžu odoslať na pozadí, ostatné ich odošlú
po obnovení spojenia. Malý stavový odznak ukazuje, čo čaká, čo sa odosiela a
konflikty.

Ak niekto iný zmenil dokument počas vašej offline práce, pôvodný súbor sa
neprepíše. Vaša offline verzia sa uloží vedľa neho pod novým názvom
`name (offline copy from <date>).ext`. Nič, čo už na boxe je, sa nezmaže.

Pri odhlásení sa uložené kópie dokumentov aj neodoslané zmeny v tomto
prehliadači vymažú.

## Nainštalovaná webová aplikácia a aplikácia LosOS \{#the-installed-web-app-and-the-losos-app}

Nainštalovaná webová aplikácia a karta prehliadača sú tá istá webová
aplikácia s tými istými offline stránkami. Aplikácia LosOS je pre tých,
ktorí chcú pri práci aj synchronizáciu: udržiava súbory zosúladené so
zariadením cez `losos`.

## Aplikácia LosOS v počítači \{#the-losos-app-on-a-computer}

V Linuxe je aplikácia vo **vzdialenom úložisku Flatpak LosOS**: pridaj ho raz
a aplikácia sa nainštaluje a aktualizuje ako každá iná aplikácia Flatpak.
Každé vydanie obsahuje aplikáciu LosOS pre Linux, Windows aj Mac aj na
stránke vydania v časti **Assets**.

<Tabs groupId="computer">
<TabItem value="linux" label="Linux" default>

<AppStores device="linux" />

</TabItem>
<TabItem value="windows" label="Windows">

<AppStores device="windows" />

</TabItem>
<TabItem value="mac" label="Mac">

<AppStores device="mac" />

</TabItem>
</Tabs>

### Spustenie aplikácie \{#start-the-app}

Prvýkrát sa aplikácia opýta, ktoré zariadenie je vaše. Odvtedy hneď po
spustení otvorí zariadenie, ktoré ste použili naposledy. Ak neodpovedá alebo
ukáže iný certifikát, aplikácia to povie a dá vám vybrať. **Je to iné** ukončí
čakanie na zariadenie, ktoré odpovedá pomaly. Na iné zariadenie neskôr
prejdete cez **Prepnúť zariadenie**.

### Nastavenie počítača z aplikácie \{#set-up-from-the-app}

Na 64-bitovom x86 Linuxe aplikácia, ak nie je z Flatpaku, nastaví aj `losos`,
[terminálového klienta](terminal), a použije ho za vás. Vyberte svoje
zariadenie, porovnajte jeho certifikát a raz sa prihláste v LosOS Login.
Aplikácia medzitým:

1. skopírovala `losos`, ktorý je jej súčasťou, do `~/.local/bin`, ak vo vašej
   `PATH` ešte nie je taký, ktorý to vie;
2. prihlásila `losos` tak ako `losos auth login`, s prihlásením uloženým
   v kľúčenke plochy;
3. tým istým prihlásením prihlásila aj svoje okno.

Potom príde **Nastaviť tento počítač** s prepínačom pre LosOS Repos, LosOS
Cloud a nájdené nástroje AI. **Nastaviť** spustí `losos repos setup`,
`losos cloud setup` a `losos agents install` pre tie, ktoré necháte zapnuté.
Všetky použijú prihlásenie, ktoré ste schválili, takže sa LosOS Login už
nepýta.

**Nastaviť tento počítač** zostáva v aplikácii na stránke Prehľad, vedľa položky
**Použiť terminálového klienta**, ktorá otvorí `losos` vo vašom termináli.
V aplikácii na ňu odkazuje aj váš účet, stránka zariadení v LosOS Cloud
a prázdny repozitár v LosOS Repos.

Ak sa `losos` nedá skopírovať alebo nemá prístup ku kľúčenke, aplikácia povie
prečo. **Otvoriť bez neho** otvorí zariadenie a LosOS Login sa opýta v okne.
Vo Windowse a na Macu otvára aplikácia zariadenie vždy takto, lebo `losos`
pre ne zatiaľ nie je.

![Nastaviť tento počítač v aplikácii LosOS: LosOS Repos, LosOS Cloud a nástroje AI, každé s prepínačom.](@site/docs/img/app-set-up-sk.png)

### Súbory v tomto zariadení \{#sync-with-the-app}

V aplikácii otvorte **Nastavenia** > **Váš účet**. Možnosti aplikácie sú tam
prvé, v časti **Aplikácia LosOS**. Zvoľte **Synchronizovať súbory do tohto zariadenia**. Aplikácia
bude udržiavať priečinok `LosOS` vo vašom domovskom priečinku rovnaký ako vaše
súbory v LosOS Cloud, oboma smermi. Funguje v Linuxe, vo Windowse aj na Macu,
spustí sa znova po prihlásení do počítača a pokračuje aj so zatvoreným oknom.
Flatpak namiesto neho používa `LosOS boxes`. To isté miesto ukazuje stav
synchronizácie, kliknutie naň otvorí priečinok a **Zastaviť synchronizáciu** ju
ukončí a súbory nechá na mieste.

Aplikácia má ikonu v oznamovacej oblasti, na Macu v lište s ponukami. Kým je
synchronizácia vypnutá, jej ponuka aplikáciu otvorí a ukončí, a aplikáciu
ukončí aj zatvorenie okna. Kým je synchronizácia zapnutá, ikona ukazuje jej
stav: aktuálne, synchronizuje sa, pozastavené alebo zastavené chybou. Jej
ponuka vtedy hovorí, ako je na tom každé zariadenie, a otvorí aplikáciu alebo
synchronizovaný priečinok. Môžete v nej aj:

- **Pozastaviť synchronizáciu** a **Pokračovať v synchronizácii**, naraz pre
  všetky zariadenia.
- Vypnúť **Synchronizovať aj po zatvorení okna**, čo je aj v časti **Aplikácia
  LosOS**. Synchronizácia potom skončí s oknom a aplikácia sa už
  nespustí po prihlásení.
- **Ukončiť a zastaviť synchronizáciu**, kým aplikáciu znova neotvoríte alebo
  sa znova neprihlásite do počítača.

V Linuxe ikona potrebuje prostredie alebo lištu, ktorá takéto ikony ukazuje,
napríklad KDE Plasma alebo Waybar; GNOME potrebuje rozšírenie AppIndicator.
Flatpak sa po prihlásení spustí len tam, kde to prostredie pre Flatpaky
podporuje.

Súbor zmenený na oboch stranách zostane dvakrát: ten zo zariadenia pod svojím
názvom, váš pod názvom ako `notes (laptop 2026-12-22 16.30).md`. Súbor, ktorý
v priečinku zmažete, pôjde do koša cloudu. Ak chýba celý priečinok, napríklad
na nepripojenom disku, synchronizácia zastane a nič nezmaže.

Iný účet na tom istom zariadení dostane vlastný priečinok, napríklad
`LosOS (jana)`, takže súbory jedného sa nikdy nedostanú k druhému.

Vo Windowse má priečinok v Prieskumníkovi vlastnú položku **LosOS** a pri
každom súbore je vidno, či je na zariadení rovnaký. Kliknite naň pravým
tlačidlom a voľbou **Uvoľniť miesto** ho nechajte iba na zariadení; otvorením sa
znova stiahne. **Zastaviť synchronizáciu** najprv stiahne všetky takéto súbory.

Každé zariadenie má v LosOS Cloud v časti **Zariadenia** jeden záznam a jeho
zmazaním sa synchronizácia skončí. To isté urobí z terminálu
[`losos sync`](terminal#keep-a-folder-in-sync).

![Aplikácia LosOS: tlačidlá okna v pravom hornom rohu a možnosti aplikácie so stavom synchronizácie navrchu časti Váš účet v Nastaveniach.](@site/docs/img/app-sync.png)

### Okno aplikácie \{#the-apps-window}

Aplikácia sa riadi nastaveniami vášho počítača.

- **Mac.** V lište s ponukami sú stránky bočného panela v ponuke **Prejsť**,
  hľadanie v ponuke **Upraviť**, bočný panel a veľkosť v ponuke **Zobraziť** a
  synchronizovaný priečinok v ponuke **Súbor**. Aplikácia ako LosOS Office má
  počas otvorenia vlastnú ponuku. V systéme macOS 26 alebo novšom je bočný
  panel z Liquid Glass a riadi sa posuvníkom v Nastaveniach systému.
- **Windows a Linux.** Tlačidlá okna sú v pravom hornom rohu. V Linuxe sa
  riadia pracovným prostredím: rozložením tlačidiel, motívom ikon, a kde
  prostredie kreslí vlastné, tam nie sú žiadne.
- **Veľkosť.** Aplikácia sa riadi veľkosťou textu nastavenou vo Windowse, v
  linuxovom prostredí a v telefóne. **Ctrl** s **+**, **-** a **0** (na Macu
  **Cmd**) stránku zväčší alebo zmenší.

## Aplikácia LosOS v telefóne \{#the-losos-app-on-a-phone}

V Androide je aplikácia v **repozitári LosOS vo F-Droid** a na iPhone a iPade
v **zdroji LosOS v AltStore**, takže ju každý obchod aj aktualizuje. Každé
vydanie obsahuje aplikáciu LosOS pre Android aj pre iPhone a iPad aj na
stránke vydania v časti **Assets**.

<Tabs groupId="phone">
<TabItem value="android" label="Android" default>

<AppStores device="android" />

</TabItem>
<TabItem value="apple" label="iPhone a iPad">

<AppStores device="apple" />

</TabItem>
</Tabs>

AltStore PAL aplikáciu LosOS nenainštaluje. AltStore Classic (2.2 alebo novší)
a SideStore áno.

Keď sa aplikácia prvýkrát pripojí k zariadeniu, ukáže odtlačok jeho
certifikátu. Skôr než zvolíte **Áno, rovnaký**, porovnajte ho s tým v časti
**Prístup** vo webovom rozhraní zariadenia.

**Synchronizovať súbory do tohto zariadenia** je v telefóne na tom istom
mieste.

- **Android.** Vaše súbory sú aj v aplikácii Súbory a vo výbere súborov každej
  aplikácie, v časti **LosOS**. Dajú sa tam otvoriť, meniť, pridávať aj mazať.
  Kým je synchronizácia zapnutá, Android ukazuje upozornenie s jej stavom, aj
  so zatvorenou aplikáciou, a môžete ju v ňom pozastaviť.
- **iPhone a iPad.** Vaše súbory sú v aplikácii Súbory v časti **Na mojom
  iPhone**, **LosOS**. So zapnutým **Synchronizovať aj na pozadí** aplikácia
  synchronizuje aj za inými aplikáciami a upozornenie ukazuje stav. Aby smela,
  prehráva ticho, čo spotrebuje trochu batérie a vašu hudbu nezastaví. S
  vypnutým sa veľké kopírovanie, ktoré ste spustili, v systéme iOS 26 alebo
  novšom aj tak dokončí na pozadí, inak o čase synchronizácie rozhoduje iOS.
  Upozornenie môžete v iOS odstrániť potiahnutím; pri ďalšej zmene sa vráti.
  Zatvorením aplikácie v prepínači aplikácií sa synchronizácia zastaví, kým ju
  znova neotvoríte.
