---
title: LosOS v Telegrame
sidebar_position: 10.2
slug: /manual/telegram
---

# LosOS v Telegrame

Aplikácia LosOS beží aj v Telegrame ako Mini App, teda webová stránka, ktorú
otvorí bot v Telegrame. Má tie isté úvodné obrazovky ako aplikácia a potom
ukáže webové stránky vášho zariadenia, rovnaké ako v prehliadači. Prihlásite
sa cez LosOS Login na zariadení.

Spoločný bot LosOS neexistuje. Vytvoríte si vlastného a nepotrebuje server.

## Vytvorte bota \{#make-the-bot}

1. V Telegrame otvorte [@BotFather](https://t.me/BotFather), pošlite `/newbot`
   a vyberte názov. Odpovie tokenom. Kto má token, ovláda bota, preto ho
   nikomu nedávajte.
2. Uložte token do súboru na počítači, kde máte [Bun](https://bun.sh) a kópiu
   repozitára LosOS. Potom v repozitári spustite:

   ```sh
   bun packaging/telegram/set-up.ts < token.txt
   ```

   Bot dostane tlačidlo **Open** a popis v angličtine, slovenčine a nemčine.
   Skript token nevypíše ani neuloží. Súbor `token.txt` potom zmažte.
3. Otvorte svojho bota v Telegrame a stlačte **Open**.

Ak chcete odkaz, ktorý aplikáciu otvorí hneď, pošlite @BotFather `/mybots`,
vyberte bota a v časti **Bot Settings** > **Configure Mini App** zadajte
adresu `https://losos.dasmat.us/telegram/`. Potom `https://t.me/<bot>?startapp`
otvorí aplikáciu a `https://t.me/<bot>?startapp=switch` ju otvorí s otázkou,
ktoré zariadenie chcete.

## Otvorte svoje zariadenie \{#open-your-box}

Aplikácia sa na zariadenie opýta raz a nabudúce otvorí to isté. Iné otvoríte
cez **Prepnúť zariadenie** v ponuke pod vaším obrázkom alebo cez nastavenia vo
vlastnej ponuke Telegramu pre túto aplikáciu.

Telegram otvorí zariadenie len cez https a len s certifikátom, ktorému váš
telefón alebo počítač dôveruje. Kam sa dostanete, preto závisí od toho, kde
ste:

| Kde ste | Čo zadať | Čo sa otvorí |
| --- | --- | --- |
| V sieti zariadenia | `<name>.local` alebo adresu zariadenia, keď máte v telefóne či počítači nainštalovaný [jeho certifikát](../start/first-run#step-1-trust-this-box) | Všetky stránky ako v prehliadači |
| Kdekoľvek inde | Verejnú adresu zariadenia, ak má [bránu](../in-depth/master-proxy) | LosOS Cloud a LosOS Repos |

Správcovské stránky zostávajú zvonka zatvorené, v Telegrame aj v prehliadači.

Z Telegramu aplikácia nevie prehľadať sieť, preto neukáže zariadenia vo vašom
okolí. Názov napíšete sami.

V Telegrame pre web sa zariadenie otvorí na novej karte prehliadača, pretože
zariadenie nedovolí inej stránke ukázať svoje stránky v ráme.

## Čo vidí Telegram \{#what-telegram-can-see}

Stránky zariadenia bežia vo webovom okne aplikácie Telegram. Cez servery
Telegramu nejdú: váš telefón alebo počítač hovorí priamo so zariadením.
Samotná aplikácia Telegram však toto okno ovláda a mohla by čítať, čo ukazuje.
Ak vám to pri vašich súboroch prekáža, použite [aplikáciu
LosOS](offline-and-installing) alebo prehliadač.

Úvodná stránka nečíta, kto ste v Telegrame. Zoznam vašich zariadení ukladá len
vo vašom telefóne alebo počítači, v úložisku webového okna.
