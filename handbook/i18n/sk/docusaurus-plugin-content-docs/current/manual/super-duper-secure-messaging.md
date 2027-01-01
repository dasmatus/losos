---
title: Super duper bezpečný režim správ
sidebar_position: 4.61
slug: /manual/super-duper-secure-messaging
---

# Super duper bezpečný režim správ

Super duper bezpečný režim správ (SDSMM) pridáva do [Chatu](chat) samostatné
konverzácie SimpleX vedľa vašich miestností a priamych správ Matrix. Je
predvolene zapnutý; obyčajný chat sa nemení. Konverzácie sú jedna na jedného aj v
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
- **Súkromné smerovanie správ.** Server príjemcu nevidí, ktorý server
  zariadenie kontaktuje.
- **Šifrovanie v pokoji.** Databáza SimpleX na zariadení je šifrovaná
  (SQLCipher, náhodný kľúč zapečatený do TPM, bez neho vlastným kľúčom
  zariadenia, nikdy uložený ako čistý text).
- **Obsah správ sa nezaznamenáva.** Obsah správ sa nikdy neloguje; nič
  neprechádza cez Synapse ani Matrix; zo zariadenia neodchádza nič iné než
  dáta šifrované pre relaye SimpleX.

## Vypnutie

Je zapnutý všade, kde je zapnutý chat. Vypnete ho v **Nastavenia** >
**Funkcie** prepínačom **Super duper bezpečný režim správ**.

Možnosti Nix, ktoré možno nastaviť aj v **Nastavenia** > **Rozšírené**:

- `losos.superDuperSecureMessaging.enable` spúšťa Super duper bezpečný režim správ, kým je zapnuté `losos.chat.enable`; predvolene je zapnutý.
- `losos.superDuperSecureMessaging.tor.enable` posiela každé spojenie s relayami SimpleX cez Tor a uprednostňuje `.onion` adresy; je predvolene zapnuté.
- `losos.superDuperSecureMessaging.tor.socksPort` nastavuje Tor SOCKS port zariadenia na loopbacku len pre simplex-chat; je `9065`.
- `losos.superDuperSecureMessaging.smpServers` určuje relay servery SimpleX SMP, ktoré sa použijú namiesto predvolených serverov SimpleX; prázdny zoznam ponechá predvolené servery.
- `losos.superDuperSecureMessaging.suggestions.enable` zobrazuje upozornenie na dôvernosť, keď konverzácia obsahuje niečo, čo zákon vyžaduje udržať v dôvernosti; je predvolene zapnuté.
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

![Dialóg nového SDSMM chatu v aplikácii Chat s QR kódom, jednorazovým odkazom pozvánky a tlačidlom na kopírovanie.](@site/docs/img/chat-super-duper-secure-invite.png)

## Skupiny

Vedľa konverzácií jedna na jedného sú aj skupiny. Vytvorte skupinu,
pomenujte ju a zdieľajte jej pozývací odkaz s ľuďmi, ktorých chcete pridať;
správy sú šifrované od konca po koniec pre každého člena; relay servery
nedokážu čítať správy; skupiny sú len textové.

## Upozornenie na dôvernosť

Keď sa v konverzácii v Matrixe (priama správa alebo miestnosť) objaví niečo, čo
zákon vyžaduje udržať v dôvernosti, nad poľom správy sa zobrazí upozornenie.
Jeho nadpis znie „Zákon vyžaduje, aby to zostalo dôverné“ a pod ním je dôvod a
zákon, ktorý ho určuje. Písať môžete ďalej, no **Odoslať**, priloženie súboru a
nahratie hlasovej správy zostanú vypnuté, kým neurobíte jedno z tohto:

- **Prepnúť na SDSMM** presunie konverzáciu tam.
- **Toto nie je dôverné** odomkne pole správy pre text, ktorý upozornenie
  vyvolal. Ďalší text sa znova skontroluje.
- Preformulujte alebo vymažte text v poli správy a upozornenie zmizne.

Asistenti LosOS Tag o kontrole vedia a poznajú, čo hľadá. Majú pokyn takéto
údaje neuvádzať v odpovediach ani vo svojom uvažovaní. To, čo napíše asistent,
upozornenie nevyvolá.

Upozornenie sa vypína voľbou
`losos.superDuperSecureMessaging.suggestions.enable` v **Nastavenia** >
**Funkcie** alebo **Nastavenia** > **Rozšírené**.

Po prepnutí už konverzácia v Matrixe v tomto prehliadači nemá pole správy.
Jej správy sa dajú ďalej čítať a tlačidlo pod nimi vedie do konverzácie v SDSMM.

Čí zákon uvádza, určuje časové pásmo prehliadača. Na Slovensku uvádza
slovenské zákony nižšie. Inde v EHP (EÚ, Island, Lichtenštajnsko a Nórsko)
uvádza iba právo EÚ, napríklad GDPR. Kdekoľvek inde, vrátane Švajčiarska, z
časového pásma nevyplýva, ktorý zákon platí, preto jeho nadpis znie „Toto
zákon zvyčajne vyžaduje držať v dôvernosti“ a dôvod pomenúva povinnosť
(lekárske tajomstvo, bankové tajomstvo, obchodné tajomstvo) bez odkazu na
konkrétny predpis.

Dôvody, ktoré rozpoznáva, a zákon, ktorý uvádza na Slovensku:

| Dôvod | Zákon, ktorý uvedie |
| --- | --- |
| Zdravie | čl. 9 GDPR; zdravotná dokumentácia podľa zákona č. 576/2004 Z. z. |
| Orientácia, náboženstvo, politika, odbory, etnický pôvod, genetika | čl. 9 GDPR |
| Záznamy v registri trestov | čl. 10 GDPR; zákon č. 330/2007 Z. z. o registri trestov |
| Čísla dokladov, rodné číslo | čl. 87 GDPR; § 78 zákona č. 18/2018 Z. z. |
| Údaje o karte a účte | GDPR; bankové tajomstvo, § 91 zákona č. 483/2001 Z. z. |
| Daňové záležitosti | daňové tajomstvo, § 11 zákona č. 563/2009 Z. z. |
| Advokátska mlčanlivosť, obchodné tajomstvo, NDA | § 23 zákona č. 586/2003 Z. z.; § 17 Obchodného zákonníka; smernica EÚ 2016/943 |
| Dôverné informácie o akciách | nariadenie EÚ o zneužívaní trhu č. 596/2014 |
| Heslá a prístupové kódy | čl. 32 GDPR; zákon o kybernetickej bezpečnosti č. 69/2018 Z. z. |

Rozhoduje sa vo vašom prehliadači, nikdy na zariadení; čo píšete alebo
dostávate, sa nikam neposiela na kontrolu. Najprv prebehnú presné kontroly:
číslo karty alebo IBAN s platnými kontrolnými číslicami, platné rodné
číslo, heslo uvedené aj s hodnotou, pomenovaná NDA. Každý iný text od troch slov,
bez mien za @ a odkazov, posúdi
malý viacjazyčný model **multilingual-e5-small** (licencia MIT, 118 MB),
ktorý si prehliadač raz stiahne zo zariadenia a ponechá. Porovná správu s
označenými príkladmi v angličtine, nemčine a slovenčine a upozornenie zobrazí,
iba keď je správa zjavne podobnejšia príkladom niektorého dôvodu než bežnému
rozhovoru. Na dvoch jadrách mu to trvá asi 20 ms na správu. Na testovacej sade
projektu rozpoznal 95 zo 108 správ s dôvodom a označil 2 zo 104 bežných. Keď je
AI na zariadení vypnutá, prebehnú iba presné kontroly.

Prepnutie nastane len kliknutím. Kliknutie pošle do konverzácie Matrix
jednu správu s pozývacím odkazom pre ostatných; nič sa nepresúva, staré
správy zostávajú kde sú.

## Obmedzenia

- Zatiaľ len text; žiadne súbory; hovory zostávajú v Matrix; obyčajný chat sa nemení.
- Kontakty sa pridávajú len jednorazovými pozývacími odkazmi; žiadne telefónne číslo, používateľské meno ani ID.
- Relaye SimpleX sú predvolené servery SimpleX, pokiaľ `losos.superDuperSecureMessaging.smpServers` neuvádza vlastné.
- Staré správy sa nikdy nepresúvajú.
