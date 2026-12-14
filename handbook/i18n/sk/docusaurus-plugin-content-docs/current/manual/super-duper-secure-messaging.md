---
title: Super duper bezpečný režim správ
sidebar_position: 4.61
slug: /manual/super-duper-secure-messaging
---

# Super duper bezpečný režim správ

Super duper bezpečný režim správ pridáva do [Chatu](chat) samostatné
konverzácie SimpleX vedľa vašich miestností a priamych správ Matrix. Je
nepovinný; obyčajný chat sa nemení. Konverzácie sú jedna na jedného aj v
skupinách. Zatiaľ len text: žiadne súbory; hovory zostávajú v Matrix.

## Čo to zaručuje

- **Žiadne používateľské identifikátory.** Žiadne telefónne číslo,
  používateľské meno ani ID; kontakty sa pridávajú len jednorazovým
  pozývacím odkazom alebo jeho QR kódom, ktorý sa druhým kanálom pošle.
- **Double-ratchet šifrovanie od konca po koniec.** S postkvantovou
  ochranou; relay servery (SMP) nedokážu čítať správy.
- **Predvolene Tor.** Každé spojenie s relayami SimpleX ide cez Tor; sú
  uprednostňované `.onion` adresy relayov; žiadny relay nevidí IP adresu
  zariadenia.
- **Súkromné smerovanie správ.** Server príjemcu sa nedozvie, ktorý
  server zariadenie kontaktuje.
- **Šifrovanie v pokoji.** Databáza SimpleX na zariadení je šifrovaná
  (SQLCipher, náhodný kľúč zapečatený do TPM, bez neho vlastným kľúčom
  zariadenia, nikdy uložený ako čistý text).
- **Obsah správ sa nezaznamenáva.** Obsah správ sa nikdy neloguje; nič sa
  nedotýka Synapse ani Matrix; zo zariadenia neodchádza nič iné než dáta
  šifrované pre relaye SimpleX.

## Zapnutie

Otvorte **Nastavenia** > **Funkcie** a zapnite **Super duper bezpečný
režim správ**. Chat je predvolene zapnutý; tento režim ho potrebuje.

Možnosti Nix, ktoré možno nastaviť aj v **Nastavenia** > **Rozšírené**:

- `losos.superDuperSecureMessaging.enable` zapne Super duper bezpečný režim správ, ak je zapnuté `losos.chat.enable`.
- `losos.superDuperSecureMessaging.tor.enable` posiela každé spojenie s relayami SimpleX cez Tor a uprednostňuje `.onion` adresy; je predvolene zapnuté.
- `losos.superDuperSecureMessaging.tor.socksPort` nastavuje Tor SOCKS port zariadenia na loopbacku len pre simplex-chat; je `9065`.
- `losos.superDuperSecureMessaging.smpServers` určuje relay servery SimpleX SMP, ktoré sa použijú namiesto predvolených serverov SimpleX; prázdny zoznam ponechá predvolené servery.
- `losos.superDuperSecureMessaging.suggestions.enable` zobrazuje návrh pri citlivých témach, keď konverzácia vyzerá citlivo; je predvolene zapnuté.
- `losos.superDuperSecureMessaging.port` nastavuje port WebSocket API simplex-chatu na loopbacku; je `5225`.

## Vypnutie Toru

:::warning[Relaye vidia IP adresu zariadenia]
Ak je `losos.superDuperSecureMessaging.tor.enable` `false`, spojenia s
relayami SimpleX neidú cez Tor a relaye potom vidia IP adresu zariadenia.
Vypnúť Tor je možné, ale neodporúča sa.
:::

## Pridanie kontaktu

V zozname konverzácií v časti **Super duper bezpečný režim správ** začnite
novú konverzáciu. Dve možnosti:

- **Vytvoriť pozvánku:** zariadenie vytvorí jednorazovú pozvánku a zobrazí
  ju ako odkaz alebo QR kód; pošlite ju druhému človeku kanálom, ktorému
  dôverujete; funguje raz.
- **Použiť pozvánku:** vložte odkaz, ktorý ste dostali.

## Skupiny

Vedľa konverzácií jedna na jedného sú aj skupiny. Vytvorte skupinu,
pomenujte ju a zdieľajte jej pozývací odkaz s ľuďmi, ktorých chcete pridať;
správy sú šifrované od konca po koniec pre každého člena; relay servery
nedokážu čítať správy; skupiny sú len textové.

## Karta pri citlivých témach

Keď sa konverzácia Matrix (priama správa alebo miestnosť) zdá citlivá,
nad poľom na písanie sa objaví karta; pole na písanie naďalej funguje.
Uvádza dôvod, napríklad „Zdá sa, že obsahuje daňové údaje“. Jediné
tlačidlo, **Prepnúť na Super duper bezpečný režim správ**, je všetko, čo
ponúka. Karta sa nedá odmietnuť ani zavrieť, len prepnúť. Jediný spôsob,
ako ju vypnúť, je `losos.superDuperSecureMessaging.suggestions.enable`, v
**Nastavenia** > **Funkcie** alebo **Nastavenia** > **Rozšírené**.

Návrh sa zobrazí, keď konverzácia vyzerá, že obsahuje:

- dane;
- bankovné údaje alebo platy;
- osobné údaje;
- zamestnanie alebo HR;
- zdravie;
- heslá;
- zákonná dôvernosť, napríklad NDA (dohoda o mlčanlivosti), obchodné
  tajomstvá, insider informácie, právne poradenstvo, záznamy v registri
  trestov, rodinné záležitosti a zvláštne kategórie osobných údajov podľa
  GDPR.

Kontrola beží vo vašom prehliadači, nikdy nie na zariadení; to, čo píšete
alebo prijmete, sa na ňu nikam neposiela. Malý viacjazyčný model
**multilingual-e5-small** (licencia MIT, 118 MB) sa stiahne raz zo
zariadenia a uchová v prehliadači. Ak je na zariadení vypnutá AI, rozhoduje
namiesto toho slovný zoznam.

Prepnutie nastane len kliknutím. Kliknutie pošle do konverzácie Matrix
jednu správu s pozývacím odkazom pre ostatných; nič sa nepresúva, staré
správy zostávajú kde sú.

## Obmedzenia

- Zatiaľ len text; žiadne súbory; hovory zostávajú v Matrix; obyčajný chat sa nemení.
- Kontakty sa pridávajú len jednorazovými pozývacími odkazmi; žiadne telefónne číslo, používateľské meno ani ID.
- Relaye SimpleX sú predvolené servery SimpleX, pokiaľ `losos.superDuperSecureMessaging.smpServers` neuvádza vlastné.
- Staré správy sa nikdy nepresúvajú.
