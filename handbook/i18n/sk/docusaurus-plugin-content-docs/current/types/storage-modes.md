---
title: Režimy úložiska
sidebar_position: 6
---

# Režimy úložiska

Karta úložiska na stránke Prehľad ukazuje jeden z dvoch stavov a panel
O zariadení ukazuje to isté ako odznak: **len pre seba**, vykreslené plnou
výplňou, alebo **zdieľané so sieťou mesh**, vykreslené šrafovaním. Všade,
kde sa dve veci líšia textúrou a nie farbou, admin stránky používajú tú istú
dvojicu: plná výplň pre toto zariadenie, šrafovanie pre mesh.

## Len pre seba (predvolené) \{#kept-to-itself-default}

Všetko, čo máte na zariadení, zostáva na zariadení. Zariadenie nič
nekopíruje nikam inam. Disk má dve časti:

![Panel Úložisko: disk zariadenia a miesto odložené na neskôr, s tlačidlom Použiť rezervu.](@site/docs/img/storage-sk.png)

- **použité miesto**, ktoré zaberá LosOS Cloud, LosOS Repos a systém;
- **rezerva**, časť, ktorú inštalátor nechal nevyužitú. Panel Úložisko ju môže
  kedykoľvek zabrať, pozrite si [zväčšenie disku](../manual/disk-growth).

## Zdieľané so sieťou mesh \{#shared-with-the-mesh}

Zariadenie požičiava mesh miesto, ktoré nevyužíva. Toto miesto sa pridá do
replikovaného spoločného priestoru, ktorý cez zariadenia Docker Swarm mesh
prevádzkuje Hivemind cez šifrovanú overlay sieť `losos-mesh`. Zariadenie si za
to môže samo zabrať miesto v spoločnom priestore. Platia tri veci:

![Mesh: tri zariadenia, každé si nechá súbory svojho vlastníka pre seba a miesto, ktoré nevyužíva, požičia do jedného replikovaného spoločného priestoru; dole okno od 23:00 do 07:00, keď sa požičiava voľný čas, iba v nečinnosti.](@site/docs/img/mesh-sk.svg)

![Panel Úložisko na zariadení, ktoré zdieľa: miesto požičané mesh je vykreslené šrafovane vedľa vlastného miesta zariadenia.](@site/docs/img/storage-shared-sk.png)

- Zdieľané dáta sú na zariadení v samostatnom účte `shared`, v adresári
  šifrovanom kľúčom zapečateným v TPM. Keď je zdieľanie vypnuté, zariadenie
  kľúč nenačíta a adresár je nečitateľný aj pre samotné zariadenie. Vaše
  vlastné súbory pod `notshared` a zdieľané dáta sa navzájom čítať nemôžu.
- Zdieľanie s priestorom smerovaným cez edge potrebuje dostupný edge. Bez
  neho zariadenie prepínač odmietne. Zdieľanie iba s touto sieťou, opísané
  nižšie, funguje aj bez edge.
- Prepínač je na paneli **Trh**, pretože požičať disk a dostať za to
  zaplatené je jedno rozhodnutie. Funguje bez ohľadu na to, či edge tomuto
  zariadeniu trh ponúka.

## Zdieľané iba s touto sieťou \{#shared-with-this-network-only}

Medzi tým, že si zariadenie všetko nechá pre seba, a zdieľaním s mesh je tretia
možnosť, pre zariadenie v sieti firmy alebo v domácnosti: zdieľať s ostatnými
zariadeniami tejto siete a s ničím ďalším. Prepínač je **Zdieľať s bránami tejto
siete** na paneli **Mesh**.

- Dáta sú v treťom účte `kindashared`, vo vlastnom adresári šifrovanom
  vlastným kľúčom. Otvorí sa iba vtedy, keď je toto zdieľanie zapnuté.
  `notshared`, `shared` a `kindashared` sa navzájom čítať nemôžu.
- Prepínač zapína a vypína [Hivemind](../in-depth/hivemind) aj účasť zariadenia
  v [Docker Swarme](../in-depth/docker#sharing-switch). Nič iné netreba spúšťať
  a netreba písať žiadnu adresu ani token.
- Keď je v sieti **lokálna edge brána**, Swarm spravuje brána a zariadenie sa k
  nemu samo pripojí ako pracovník. Lokálna brána je edge, na ktorý zariadenie
  dosiahne vo vlastnej sieti a ktorého spojenie je sekundárne (pozrite
  [federáciu edge](../in-depth/edge-federation)). Oficiálny edge sa nepočíta.
- Bez brány sú správcami zariadenia. Raz ich
  [spárujte](../in-depth/hivemind#párovanie) a vytvoria jeden Swarm.
- Zariadenie najprv potrebuje vlastný názov, nastavený v **Sieti**, pretože
  zariadenia v sieti sa rozlišujú podľa názvu.
- Žiadny trh. Nič, čo má `kindashared`, sa neponúka, nepredáva ani neplatí
  a zariadenie, ktoré zdieľa len takto, nemôže dať na trh miesto ani čas.
  Nakupovať na trhu sa dá ďalej.
- Kým je zapnuté a zariadenie nie je v sieti mesh, pošta a Mesh CI bežia
  ako `kindashared` a ich dáta sú v jeho adresári. Aj aplikácie možno
  inštalovať ako `kindashared`. Zariadenie, ktoré sa neskôr pripojí k sieti
  mesh, ich spúšťa ako `shared` a začína tam odznova; čo má `kindashared`,
  zostáva v jeho vlastnom adresári. Chat a hovory sem nepatria: bežia ako
  `notshared` na každom zariadení.
- Vypnutie nič nevymaže. Zariadenie sa najprv opýta a vypíše, čo sa zastaví:
  služby Swarmu sa presunú na ostatné zariadenia a zväzok s kópiami inde funguje
  ďalej aj bez tohto. Ak je toto zariadenie jediným správcom, jeho Swarm a služby
  sa zastavia a vrátia sa, keď prepínač znova zapnete.

## Požičiavanie voľného času (výpočtový výkon) \{#lending-spare-time-compute}

Toto je od disku oddelené a nachádza sa na paneli Mesh. Zariadenie spúšťa
prácu iných ľudí iba vtedy, keď platí oboje:

![Panel Mesh s pripojeným zariadením: Požičiavať toto zariadenie, kým spím, je zapnuté a hodiny sú nastavené od 23:00 do 07:00.](@site/docs/img/mesh-two-edges-sk.png)

1. čas je vnútri okna, ktoré ste nastavili, so začiatkom a koncom vo vašom
   časovom pásme;
2. zariadenie je nečinné.

Vyťaženosť môže okno zavrieť skôr, mimo nastavených hodín ho však nič
neotvorí. Čokoľvek neznáme sa počíta ako vyťaženosť. Edge kontroluje okno
v časovom pásme vášho zariadenia, takže okno od 23:00 do 07:00 zostane od
23:00 do 07:00 aj pri prechode na letný a zimný čas.
