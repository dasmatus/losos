---
title: Bez JavaScriptu
sidebar_position: 1.5
slug: /manual/without-javascript
---

# Bez JavaScriptu

Správcovské stránky fungujú aj v prehliadači s vypnutým JavaScriptom. Otvorte
zariadenie na obvyklej adrese a prehliadač vás pošle na tú istú stránku pod
`/basic/`: z `https://<adresa>/settings/network` sa stane
`https://<adresa>/basic/settings/network`. Zariadenie tieto stránky vytvára
samo a posiela ich ako hotové HTML, s tým istým bočným panelom, hornou lištou,
farbami a písmom ako obvyklé stránky.

Hodí sa to, keď prehliadač blokuje skripty, napríklad cez NoScript alebo
firemné pravidlá, alebo keď sa obvyklé stránky nenačítajú.

![Prehľad s vypnutým JavaScriptom: bočný panel, meno zariadenia a dlaždice, tak ako ich ukazuje obvyklá stránka.](@site/docs/img/without-javascript-sk.png)

## Nastavenie nového zariadenia \{#setting-up-a-new-box}

Aj [prvé spustenie](../start/first-run) funguje bez JavaScriptu, s tými
istými piatimi krokmi, textami a vzhľadom. Kým zariadenie nemá majiteľa,
vedie tam každá adresa. Na ďalší krok sa dostanete tlačidlom. Líši sa pár
vecí:

- **Pravidlá hesla** sa odškrtnú naraz, keď heslo spĺňa všetky štyri, nie
  jedno po druhom.
- **Náhradný kľúč** sa označí kliknutím. Skopírujte ho cez Ctrl+C alebo
  stránku vytlačte cez Ctrl+P, vytlačí sa len kľúč.
- **Prístupový kľúč (passkey)** potrebuje JavaScript. Pridajte si ho neskôr
  v Nastaveniach.

Ak sa dá, otvorte zariadenie cez `https://`: posledný krok vás potom prihlási.
Ak zostanete na `http://`, prehliadač pokračuje s náhradným kľúčom a vymaže
ho, keď prehliadač zatvoríte.

## Prihlásenie \{#signing-in}

Prihláste sa menom a heslom, ako v LosOS Login. Ak váš účet pýta kód z
overovacej aplikácie, pýta si ho ďalšia stránka. Prístupový kľúč (passkey)
potrebuje JavaScript, takže účet, ktorý sa prihlasuje ním, sa tu neprihlási.
Použite namiesto toho náhradný správcovský kľúč. Prehliadač si ho drží, kým
ho nezatvoríte.

Prihlásenie ide iba cez https, ako LosOS Login, takže adresa `http://` sa
presmeruje na `https://`. Cez `http://` funguje len prvé spustenie a
prehliadač, ktorý z neho ešte drží náhradný kľúč.

## Čo funguje \{#what-works}

- **Prehľad.** Pozdrav, či zariadenie odpovedá, odkazy na nedávne súbory,
  repozitáre a úlohy a rýchla správa, ktorá otvorí LosOS Chat.
- **Úložisko.** Koľko miesta je obsadeného a voľného a použitie rezervy,
  ktoré sa najprv opýta.
- **Sieť.** Meno zariadenia, dostupnosť zvonka domácej siete a vaše vlastné
  domény: pridajte doménu, pozrite si jej dva záznamy a odstráňte ju.
- **Hardvér** a **Zabezpečenie.** Každý prepínač na týchto paneloch.
- **Hľadanie.** Nájde stránku zariadenia podľa názvu.
- **Vzhľad.** Vaše vlastné pozadie, bez obrázka alebo s obrázkom, ktorý
  zariadenie dodáva, a závoj nad ním. Vlastný obrázok sa nahráva so
  zapnutým JavaScriptom.
- **Téma, jazyk a bočný panel.** Svetlý, tmavý alebo podľa prehliadača a
  jazyk, vo vašej ponuke vpravo hore, a bočný panel zbalený na ikony.
  Prehliadač si to uloží.

Zmena, ktorú urobíte, sa ukáže v lište Použiť na spodku panela, ktorá zmeny
počíta. **Použiť** zariadenie prestavia ako na obvyklých stránkach a stránka
sa každých pár sekúnd sama načíta znova, kým prestavba neskončí, a potom
povie, či vyšla. **Zahodiť** zruší zmeny v paneli.

Stránky, ktoré tu ešte nie sú, napríklad Obchod, Mesh či LosOS Cloud,
povedia, že potrebujú JavaScript, a nič nemenia.

## Čo nefunguje \{#what-does-not-work}

- Nástenka s widgetmi na Prehľade. Jej widgety bežia v prehliadači a potrebujú
  skript.
- Čokoľvek, čo sa mení, kým je stránka otvorená, okrem prestavby. Načítajte
  stránku znova, aby ste videli, čo sa zmenilo.

## Prečo stránka vyzerá rovnako \{#why-the-page-looks-the-same}

Stránky bez JavaScriptu používajú štýly a texty obvyklých stránok. Ponuky,
zbalenie bočného panela a dialóg, ktorý sa pýta pred použitím rezervy, sa
otvárajú a zatvárajú len cez CSS. Oznámenia sa vysunú a samy zmiznú, tiež cez
CSS, a zostanú na stránke, ak je váš systém nastavený na obmedzenie pohybu.

## Táto príručka \{#this-handbook}

Príručka sa dá čítať aj bez JavaScriptu, na boxe aj na webe. Na telefóne
**Viac** v lište dole otvorí kapitoly ako panel. Kapitola v bočnom paneli sa
rozbalí na mieste a **Na tejto stránke**, ponuka jazykov a voľba Svetlý,
Tmavý alebo podľa prehliadača fungujú. Funguje aj tlačidlo, ktoré bočný
panel zbalí. Zvolený vzhľad a zbalený panel platia len pre stránku, na
ktorej ste ich zvolili. Vyhľadávanie potrebuje JavaScript, takže tlačidlo
vyhľadávania namiesto toho otvorí zoznam všetkých stránok, ktorý prehľadá
funkcia Hľadať vo vašom prehliadači.
