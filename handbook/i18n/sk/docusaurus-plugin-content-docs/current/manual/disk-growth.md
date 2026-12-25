---
title: Zväčšenie disku
sidebar_position: 7
---

# Zväčšenie disku

Inštalátor zámerne nechá 10 % disku nevyužitých. Zariadenie drží svoj
vlastný softvér na tom istom šifrovanom zväzku ako vaše súbory a ten softvér
rastie s každou aktualizáciou. Zväzok, ktorý by sa nikdy nemohol zväčšiť, by
sa raz zaplnil, a to na zariadení, kde nikto nemôže otvoriť shell.

## Použitie rezervy \{#claiming-the-reserve}

**Panel Úložisko → Použiť rezervu.** Dialóg povie, koľko miesta tým
pribudne. Zariadenie zväčší zväzok, šifrovaciu vrstvu a súborový systém, v
tomto poradí. Nič sa nezastaví a nič sa neodpojí. Ukazovateľ kapacity na
paneli zobrazuje rezervu ako šrafovaný dielik, kým si ju nevezmete.

![Dialóg Použiť rezervu: koľko miesta pribudne, s tlačidlom Zrušiť ako prvým.](@site/docs/img/storage-use-reserve-sk.png)

![Tri vrstvy zväčšené v poradí: logický zväzok, potom šifrovacia vrstva, potom súborový systém.](@site/docs/img/disk-growth-sk.svg)

Keď je rezerva vyčerpaná, na tlačidle stojí **Rezerva využitá** a zostane
sivé v každom prehliadači aj po opätovnom načítaní: rezervu hlási samo
zariadenie.

## Pridanie disku \{#adding-a-disk}

Zariadenie je jedna skupina zväzkov cez všetky pevné disky, ktoré inštalátor
našiel. Ak chcete neskôr pridať disk, pripojte ho k zariadeniu a stlačte **Pridať
disk…** v **Nastavenia → Úložisko**, vo webovom rozhraní alebo v termináli
klientom `losos`. Môže to len správca.

Zariadenie vypíše každý disk, ktorý nájde, a ponúkne iba prázdne: celé, pevné
disky s aspoň 1 GiB, bez oddielov, súborového systému či inej signatúry, nič
pripojené, na rovnakom type pripojenia ako disk, z ktorého zariadenie štartuje.
Ostatné disky sa zobrazia s dôvodom, prečo sa neponúkajú. Na potvrdenie napíšte
názov disku a zariadenie ho pred zápisom znova overí. Potom disk pridá do
skupiny zväzkov a zväčší zväzok o jeho miesto.

:::danger[Disk sa vymaže a zariadenie ho potom potrebuje]
Všetko na vybranom disku sa stratí. Po pridaní je disk súčasťou úložiska
zariadenia: neodpájajte ho ani nevyberajte, pretože bez neho zariadenie pri
štarte úložisko neotvorí. Najprv zálohujte.
:::

## Keď dochádza miesto \{#running-out-of-room}

Prehľad ukáže **Takmer plné** a potom **Nie je miesto**. Plný disk zabráni
LosOS Cloud prijímať nahrávané súbory. Horšie je, že môže zastaviť nočné
zostavenie. Postup nájdete v časti [Nie je miesto](../troubleshooting/out-of-room).

![Prehľad na takmer plnom zariadení: dlaždica Súbory a karta úložiska varujú.](@site/docs/img/overview-almost-full-sk.png)
