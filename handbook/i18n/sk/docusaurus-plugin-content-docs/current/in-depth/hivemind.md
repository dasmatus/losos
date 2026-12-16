---
title: Hivemind
sidebar_position: 10
mdx:
  format: md
---

# Hivemind

Hivemind je spôsob, akým bude jeden box obsluhovať ľudí iného boxu, ktorý
je príliš vyťažený, a akým sa bude replikovať spoločné úložisko medzi
boxmi. Jeho jadro, formát a pravidlá synchronizácie, je v
`backend/hivemind`. Spojenie medzi boxmi, presun na edge a replikované
zväzky sú na ňom postavené v ďalších vydaniach.

## Objekty

Súbory človeka sú uložené ako objekty troch druhov:

- **kúsok** (chunk): 1 až 16 KiB súboru, odrezaný tam, kde to určí
  kĺzavý hash obsahu, takže úprava v strede súboru zmení jeden či dva
  kúsky a nie zvyšok;
- **súbor**: jeho veľkosť a zoznam jeho kúskov;
- **priečinok**: jeho položky, každá s menom, vektorom verzií a boxom,
  ktorý ju zapísal. Zmazaná položka ostáva ako náhrobok.

Identifikátor objektu je BLAKE3 s kľúčom daného človeka nad otvoreným
textom objektu. Box, ktorý objekty drží, ale kľúč nie, vidí
identifikátory, ktoré mu nič nepovedia, a nevie overiť, či je medzi nimi
známy súbor.

## Zapečatenie

Každý objekt je zapečatený AES-256-GCM pod kľúčom odvodeným z kľúča
človeka a identifikátora objektu. Každý obsah má vlastný kľúč, takže ten
istý objekt sa vždy zapečatí na tie isté bajty a poslať ho dvakrát
neuškodí. Box, ktorý objekt prijme, ho otvorí a overí, že sa hashuje na
identifikátor, o ktorý žiadal, takže zmenený či zamenený objekt odmietne.

## Synchronizácia

Box posiela iba svoju **hlavu**: identifikátor koreňového priečinka
človeka a vektor verzií, menej ako 100 bajtov. Rovnaké hlavy výmenu
ukončia.

- **Lenivé načítanie.** Box, ktorý obsluhuje návštevníka, si vypýta
  priečinky na ceste, ktorú návštevník otvorí, a pri súbore jeho kúsky.
  Nič iné sa neprenáša.
- **Odoslanie.** Box, ktorý má všetko, vypíše, čo druhému chýba. Box,
  ktorý drží celé podstromy, sa na každý priečinok pýta raz a dnu sa
  nevstupuje; lenivého boxu sa pýta na každý identifikátor.

Úprava desiatich bajtov v strede 200 KB súboru prenesie štyri objekty,
asi 10 KB: nový koreň, priečinok, zoznam kúskov súboru a jeden kúsok.

## Zlučovanie

Zápisy urobené na dvoch boxoch naraz sa zlúčia bez straty:

- zápis, ktorý prišiel po tom druhom, vyhrá;
- úprava vyhrá nad súčasným zmazaním;
- zmazanie urobené po úprave ostane zmazané;
- dve súčasné úpravy jedného súboru ostanú obe, druhá ako
  `meno (from box).ext`, alebo `meno (from box) 2.ext`, keď je to meno
  obsadené;
- dva naraz zmenené priečinky sa zlúčia položku po položke.

Výsledok je rovnaký, nech zlučuje ktorýkoľvek box a v akomkoľvek poradí
sa verzie stretnú.
