---
title: Úlohy
sidebar_position: 4.95
slug: /manual/jobs
---

# Úlohy

Úloha je kontajner, ktorý raz prebehne a potom sa odstráni: skript nad
číslami, render, test. **Nastavenia → Mesh → Úlohy** ju spustí na boxe vášho
vlastného [Docker Swarmu](../in-depth/docker#swarm), alebo v meshi za
výpočtové hodiny kúpené na [Trhu](../in-depth/market). Vidia ju iba správcovia.

## Spustenie

Stlačte **Spustiť úlohu** a vyplňte formulár.

- **Kde** ponúka pripravené boxy vášho Swarmu. Ak máte edge, ktorý spúšťa
  úlohy, ponúkne aj mesh a váš vlastný box cez edge.
- **Obraz** je obraz kontajnera. Váš box prijme akýkoľvek. Mesh prijme iba
  tie, ktoré vymenoval prevádzkovateľ edge, každý pripnutý svojím digestom.
- **Príkaz** spustí shell obrazu. Nechajte ho prázdny pre vlastný príkaz
  obrazu.
- **vCPU**, **Pamäť** a **Časový limit** sú najviac, čo úloha smie použiť.
  Časový limit je najviac 24 hodín a úloha, ktorá ho dosiahne, sa zastaví.

Zoznam ukazuje stav každej úlohy a jej návratový kód, ak nie je nula.
**Výstup** ukáže posledných 64 KB, ktoré vypísala, aj kým beží. **Zastaviť**
ju ukončí a výstup ponechá.

## Čo úloha nemôže

- Nemá sieť, takže obraz musí obsahovať všetko, čo úloha potrebuje.
- Jej súbory sú iba na čítanie, okrem 256 MiB v `/tmp`, ktoré zaniknú s ňou.
- Beží ako bežný používateľ bez oprávnení.
- Späť dostanete iba to, čo vypíše.

## Kde úlohy bežia

Váš vlastný Swarm nepotrebuje edge. Úlohu spustite na boxe, ktorý Swarm
spravuje; box, ktorý je iba worker, žiadne neukazuje. Vaše vlastné úlohy
neberú ohľad na hodiny, v ktorých box požičiavate iným.

Úloha v meshi čaká, kým sa otvorí výpočtové okno predajcu. Ak sa okno zavrie,
kým beží, úloha sa preruší a znova sa nespustí. Úloha, ktorú do dňa neprijme
žiadny box, sa zahodí. Kým je edge nedostupný, bežiaca úloha pokračuje, až kým
neskončí alebo sa edge nevráti.

## Koľko stojí úloha v meshi

Spustenie si z vašej objednávky výpočtového výkonu vezme najdlhší možný beh:
vCPU krát časový limit, zaokrúhlené nahor na celé hodiny. Keď úloha skončí,
nepoužité hodiny sa vrátia. Prerušená úloha sa zaokrúhli nadol a tá, ktorá sa
nikdy nespustila, nestojí nič. Úloha na vlastnom boxe je zadarmo.

## Pre prevádzkovateľa edge

`losos.edgeGateway.jobs.enable` zapne prenajaté úlohy na edge, ktorý má trh
a mesh. `losos.edgeGateway.jobs.images` vymenúva obrazy, ktoré úloha smie
spustiť, a `losos.edgeGateway.jobs.memoryPerVcpu` obmedzuje pamäť na jedno vCPU,
bez zmeny na 2048 MiB.

Box sa Swarmu predstavuje sám. Nečestný box by sa mohol vydávať za iný
a pritiahnuť jeho úlohy, a tak čítať ich príkazy a výstup. Prenajímajte si
výkon na prácu, ktorú by ste predajcovi ukázali.
