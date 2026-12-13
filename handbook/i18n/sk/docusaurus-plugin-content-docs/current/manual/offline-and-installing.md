---
title: Offline a inštalácia webovej aplikácie
sidebar_position: 1.6
slug: /manual/offline-and-installing
---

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

Zatvorenie bannera si tento prehliadač zapamätá.

## Čo funguje offline \{#what-works-offline}

Keď webovú aplikáciu prvýkrát otvoríte a zariadenie je dostupné,
prehliadač si uloží jej stránky. Potom, keď zariadenie nie je dostupné, sa
stránky stále otvoria a banner hore hlási **Offline**. Prehliadač
kontroluje, či je zariadenie znova dostupné, a banner zmizne sám, keď je.

Offline sa webová aplikácia otvorí pre osobu, ktorá sa na tomto zariadení
prihlásila naposledy. Pamätá si len, kto to bol, nikdy heslo ani kľúč, a
zabudne to, keď sa odhlási. Kto sa v tomto prehliadači neprihlásil, uvidí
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
