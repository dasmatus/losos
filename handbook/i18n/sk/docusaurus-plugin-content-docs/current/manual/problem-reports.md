---
title: Hlásenia problémov
sidebar_position: 6.5
slug: /manual/problem-reports
---

# Hlásenia problémov

Zariadenie nemá shell a často ho nikto nesleduje, preto si samo vedie
zoznam toho, čo sa pokazilo. Keď je niečo v tom zozname pre projekt nové,
napíše hlásenie, ktoré si môžete celé prečítať a poslať vývojárom ako
issue na GitHube. Nič neopustí zariadenie, kým to neodošlete.

![Nastavenia, Problémy: oznámenie, že Hlásenia idú na dasmatus/losos na GitHub a že Spýta sa najprv; pod Čo sa pokazilo pád eva-sync.service označený Pád s Prečítať a odoslať a Skryť a filler.service, ktoré skončilo chybou, označené V príručke: Nedostatok miesta; pod Skryté ollama bol zastavený, lebo zariadeniu došla pamäť.](@site/docs/img/settings-problems-sk.png)

## Čo zariadenie zaznamenáva \{#what-the-box-notices}

Raz za minútu zariadenie prečíta svoj záznam a hľadá tri druhy problémov:

- služba, ktorá **skončila chybou**, napríklad neúspešné spustenie alebo
  vypršaný čas;
- program, ktorý **spadol**, ukončený signálom ako `SIGSEGV` alebo
  `SIGABRT`;
- program, ktorý jadro **zastavilo, lebo zariadeniu došla pamäť**.

Ak celé zariadenie niekoľko minút nebežalo, napríklad preto, že počítač, na
ktorom beží jeho virtuálny stroj, prešiel do režimu spánku, je to tiež jedna
položka, a nie jedna za každú službu, ktorá sa potom reštartovala. Pozrite
[Zariadenie zastalo](../troubleshooting/stood-still.md).

Služba, ktorá sa nespustí, spôsobí aj zlyhanie **Použitia** alebo nočnej
aktualizácie, ktorá práve bežala. Je to jedna položka, a to pre službu, a jej
hlásenie obsahuje aj výpis aktualizácie. Použitie, ktoré zlyhá z iného dôvodu,
napríklad pre chybu zostavenia, má vlastnú položku.

Ten istý problém znova je jedna položka s počtom, nie nová.
**Nastavenia → Problémy** ich zobrazuje od najnovšieho.

Zariadenie nezapisuje výpisy pamäte (core dump). Výpis bežiacej služby by
obsahoval jej tajomstvá, preto sa hlásenie píše zo záznamu.

## Problémy, ktoré príručka vysvetľuje \{#problems-the-handbook-explains}

Niektoré zlyhania už tu majú svoju stránku, napríklad disk, na ktorom
[nie je miesto](../troubleshooting/out-of-room.md), alebo
[Použitie, ktoré nemôže nič stiahnuť](../troubleshooting/apply-fails.md).
Pri nich položka povie, ktorá stránka to je, odkáže na ňu a hlásenie
neponúkne: stránka povie, čo robiť, a vývojári to už vedia.

## Čítanie hlásenia \{#reading-a-report}

**Prečítať a odoslať** otvorí celý text presne tak, ako by ho dostal GitHub:

- čo sa stalo, kedy a koľkokrát;
- stav služby;
- záznam tej služby okolo času zlyhania, alebo riadky jadra pri páde či
  zastavení pre pamäť;
- výpis prestavby systému, ak pre túto službu zlyhala;
- stroj: vydanie, firmvér, procesor, pamäť a jadro.

Odoslanie má vlastné tlačidlo **Odoslať na GitHub** vo vnútri.

Skôr ako ho uvidíte, zariadenie z neho odstráni to, čo by vás mohlo
identifikovať: IP a MAC adresy, e-mailové adresy, dlhé kľúče a tokeny,
mená Tor a I2P, vlastný názov zariadenia a mená ľudí, ktorí ho používajú.
Aj tak si ho prečítajte. Názov súboru alebo správa v zázname môže
prezradiť viac, než chcete mať verejne.

![Dialóg hlásenia o páde služby eva-sync.service (SIGSEGV): celý text, ktorý by dostal GitHub, v bloku kódu, pod ním pole s poznámkou a tlačidlá Zavrieť a Odoslať na GitHub.](@site/docs/img/settings-problems-report-sk.png)

## Odoslanie \{#sending-one}

**Odoslať na GitHub** požiada GitHub o kód. Na ľubovoľnom telefóne alebo
počítači otvorte `github.com/login/device`, prihláste sa a zadajte kód,
ktorý zobrazí panel. Hlásenie potom odíde ako issue pod vaším účtom na
GitHube, takže sa vás vývojári môžu na niečo opýtať. Zariadenie si
prihlásenie ponechá len do odoslania hlásenia. Odošle presne ten text, ktorý
ste čítali; po hodine hlásenie najprv otvorte znova.

Najprv môžete pridať poznámku, napríklad čo ste robili, keď sa to stalo.
Pridá sa nad hlásenie.

Ak ten istý problém už niekto nahlásil, vaše hlásenie sa pridá k jeho
issue ako komentár a druhé sa neotvorí. Názov každého hlásenia končí
krátkym odtlačkom, napríklad `[8c1f04e2]`, a podľa neho sa dve hlásenia
považujú za rovnaké.

**Zastaviť** kedykoľvek ukončí čakanie na kód. Nič sa neodošle.

**Skryť** odstráni položku zo zoznamu. Vráti sa, ak sa problém zopakuje.

![Ten istý dialóg hlásenia čaká na GitHub (Čakám na zadanie kódu…): kód WDJB-MJHT, tlačidlo Otvoriť github.com/login/device a Zastaviť.](@site/docs/img/settings-problems-code-sk.png)

## Z inštalátora \{#from-the-installer}

Inštalačné médium hlási rovnako, na vlastnej obrazovke:

- Keď inštalácia **zlyhá** na niečom, čo táto príručka nevysvetľuje,
  obrazovka ponúkne hlásenie. Keď to príručka vysvetľuje, obrazovka namiesto
  toho uvedie stránku.
- Počas inštalácie inštalátor sleduje **využitie pamäte a procesora**.
  Médium beží celé z pamäte, takže ak pamäť zostane nad 90 % niekoľko
  sekúnd alebo procesor nad 95 % minútu, na konci to oznámi, aj keď sa
  inštalácia dokončila, a ponúkne hlásenie.

Celé hlásenie je na obrazovke 7: podržte **Alt** a stlačte **F7**, aby ste
si ho prečítali, a **Alt+F1** vás vráti späť. Stlačením **R** ho odošlete.
Obrazovka potom ukáže adresu a kód, ktorý zadáte na inom zariadení, a po
podaní adresu issue. Akýkoľvek iný kláves pokračuje bez odoslania.

## Bez JavaScriptu \{#without-javascript}

[Stránky bez JavaScriptu](without-javascript.md) majú ten istý panel
**Problémy**. Kým čaká na kód, stránka sa každých pár sekúnd sama obnoví.
