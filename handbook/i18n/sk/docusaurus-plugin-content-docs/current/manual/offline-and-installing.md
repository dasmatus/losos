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
<TabItem value="flatpak" label="Linux · Flatpak LosOS" default>

<AppStores device="linux" />

Pridaj vzdialené úložisko a nainštaluj aplikáciu:

```sh
flatpak remote-add --if-not-exists --user losos https://losos.dasmat.us/flatpak/losos.flatpakrepo
flatpak install --user losos us.dasmat.losos.companion
```

Vzdialené úložisko obsahuje runtime Freedesktop, ktorý aplikácia potrebuje,
takže inštalácia funguje aj bez vzdialeného úložiska Flathub a nové verzie
prinesie `flatpak update`.

Ako Flatpak môže aplikácia zapisovať do priečinka so stiahnutými súbormi a do
priečinka `LosOS boxes` vo vašom domovskom priečinku, do žiadneho iného. Súbory
každého zariadenia má v `LosOS boxes` vo vlastnom priečinku a synchronizuje ich,
kým je otvorená. Nenastavuje `losos` ani vaše ostatné programy, to robí
AppImage.

Alebo stiahni `losos-app-linux-x86_64-<version>.AppImage`, nastav mu
spustiteľnosť (`chmod +x`) a spusti ho. Všetko, čo potrebuje, je
v súbore, takže sa spustí na každom 64-bitovom Linuxe s glibc 2.35 alebo
novším (Ubuntu 22.04, Debian 12 a novšie) bez toho, aby si čokoľvek
inštaloval. Kde chýba FUSE, napríklad v kontajneri, spusti ho
s `--appimage-extract-and-run`.

</TabItem>
<TabItem value="windows" label="Windows">

Stiahni `losos-app-windows-x86_64-<version>.exe` a spusti ho; nič sa
neinštaluje. Zatiaľ nie je podpísaný: ak ho SmartScreen zastaví, vyber
**Ďalšie informácie** a potom **Spustiť aj tak**.

</TabItem>
<TabItem value="mac" label="Mac">

Otvor `losos-app-macos-<version>.dmg` a presuň LosOS do priečinka Aplikácie.
Zatiaľ nie je notarizovaný: pri prvom spustení naň klikni pravým tlačidlom,
vyber **Otvoriť** a potom znova **Otvoriť**.

</TabItem>
</Tabs>

### Nastavenie počítača z aplikácie \{#set-up-from-the-app}

Na 64-bitovom x86 Linuxe aplikácia, ak nie je z Flatpaku, nastaví aj `losos`,
[terminálového klienta](terminal), a použije ho za vás. Vyberte svoje
zariadenie, porovnajte jeho certifikát a raz sa prihláste v LosOS Login.
Aplikácia medzitým:

1. stiahla `losos` z posledného vydania do `~/.local/bin` a overila ho podľa
   zverejneného kontrolného súčtu, ak vo vašej `PATH` ešte nie je `losos`,
   ktorý to vie;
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

Ak sa `losos` nedá stiahnuť alebo nemá prístup ku kľúčenke, aplikácia povie
prečo. **Otvoriť bez neho** otvorí zariadenie a LosOS Login sa opýta v okne.
Vo Windowse a na Macu otvára aplikácia zariadenie vždy takto, lebo `losos`
pre ne zatiaľ nie je.

![Nastaviť tento počítač v aplikácii LosOS: LosOS Repos, LosOS Cloud a nástroje AI, každé s prepínačom.](@site/docs/img/app-set-up-sk.png)

### Súbory v tomto zariadení \{#sync-with-the-app}

**Synchronizovať súbory do tohto zariadenia** dole v bočnom paneli aplikácie
udržiava priečinok `LosOS` vo vašom domovskom priečinku rovnaký ako vaše
súbory v LosOS Cloud, oboma smermi. Funguje v Linuxe, vo Windowse aj na Macu,
spustí sa znova po prihlásení do počítača a pokračuje aj so zatvorenou
aplikáciou. Flatpak namiesto neho používa `LosOS boxes` a synchronizuje, kým je
otvorený. Bočný panel ukazuje stav synchronizácie, kliknutie naň otvorí
priečinok a **Zastaviť synchronizáciu** ju ukončí a súbory nechá na mieste.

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

![Aplikácia LosOS: tlačidlá okna v pravom hornom rohu a stav synchronizácie dole v bočnom paneli.](@site/docs/img/app-sync.png)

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
<TabItem value="fdroid" label="Android · F-Droid" default>

<AppStores device="android" />

1. Ak ešte nemáte F-Droid, nainštalujte si ho z
   [f-droid.org](https://f-droid.org).
2. V telefóne stlačte vyššie **Pridať do F-Droid** a potvrďte. Alebo vo
   F-Droid otvorte **Nastavenia**, potom **Repozitáre** a **+** a zadajte
   adresu `https://losos.dasmat.us/fdroid/repo` s odtlačkom
   `C130ED3DB3560E2EEC370655C3C809B309337AD3AA0C656259556D3DE461D9C8`
   (zverejnený na
   [losos.dasmat.us/fdroid/repo/fingerprint.txt](https://losos.dasmat.us/fdroid/repo/fingerprint.txt)).
3. Vyhľadajte **LosOS** a nainštalujte ju. F-Droid potom ponúkne jej
   aktualizácie.

Alebo stiahnite `losos-android-<verzia>.apk` z vydania a otvorte ho. Android
sa raz opýta, či povolíte inštaláciu z prehliadača alebo správcu súborov a
aktualizácie potom budú ručné.

</TabItem>
<TabItem value="altstore" label="iPhone a iPad · AltStore">

<AppStores device="apple" />

Aplikácia nie je v App Store. Nainštalujte si AltStore Classic 2.2
alebo novší, prípadne SideStore, a na iPhone alebo iPade stlačte jeho tlačidlo
vyššie. Alebo zdroj `https://losos.dasmat.us/altstore.json` pridajte v obchode
sami. Potom z neho nainštalujte **LosOS**.
AltStore aplikáciu podpíše vo vašom telefóne vaším vlastným Apple ID a z toho
istého zdroja ju aj aktualizuje. S bezplatným Apple ID musí AltStore
aplikáciu obnoviť každých sedem dní; urobí to sám, kým je váš počítač
s AltServerom v tej istej sieti.

</TabItem>
</Tabs>

Keď sa aplikácia prvýkrát pripojí k zariadeniu, ukáže odtlačok jeho
certifikátu. Skôr než zvolíte **Áno, rovnaký**, porovnajte ho s tým v časti
**Prístup** vo webovom rozhraní zariadenia.

**Synchronizovať súbory do tohto zariadenia** je v bočnom paneli aj v telefóne.

- **Android.** Vaše súbory sú aj v aplikácii Súbory a vo výbere súborov každej
  aplikácie, v časti **LosOS**. Dajú sa tam otvoriť, meniť, pridávať aj mazať.
  Kým synchronizácia beží, Android ukazuje upozornenie.
- **iPhone a iPad.** Vaše súbory sú v aplikácii Súbory v časti **Na mojom
  iPhone**, **LosOS**. Keď je aplikácia zatvorená, o čase synchronizácie
  rozhoduje iOS.
