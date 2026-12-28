---
title: Stroje
sidebar_position: 4.9
slug: /manual/machines
---

# Stroje

**Stroje** pod Mesh v bočnom paneli (na `/machines`) je miesto, kde box
prenajíma virtuálne stroje v sieti mesh a hosťuje stroje pre iné boxy. Stroj
sa predáva po **replikách**: každá replika je jedna kópia stroja s vlastným
diskom, ktorá mesiac beží na boxe, ktorý ju hosťuje.

Platí sa cez [Trh](../in-depth/market). Každý predaj sa delí na polovicu
medzi vlastníka hosťujúceho boxu a LosOS. Stroje bežia ako služby Docker Swarm, každý
s diskom na boxe, ktorý ho hosťuje; edge nespúšťa žiadny
z nich: jeho registrar predáva repliky a určuje, čo má hosťujúci box spustiť.

![Panel Mesh na boxe bez edge; Stroje sú pod Mesh.](@site/docs/img/mesh-none-sk.png)

## Kto to môže používať

Box ponúka stroje, na prenájom aj na hosťovanie, len vtedy, keď zdieľa svoj
disk so sieťou mesh. Na boxe, ktorý nezdieľa, stránka ukazuje jednu sivú vetu
a odkaz na panel Trh, kde je prepínač zdieľania disku. Zapnite tam zdieľanie,
použite zmenu a stránka Stroje ponúkne formulár.

## Prenájom

Katalóg ukazuje veľkosti, ktoré edge predáva. Vyberte jednu, povedzte, koľko
replík chcete, a zaplaťte. Edge ich dá spustiť na hosťujúcom boxe; každá
replika dostane vlastný disk vytvorený zo systému, ktorý si vyberiete. Stránka ukazuje stroje, ktoré
prenajímate, ich stav a kedy obdobie končí.

## Hosťovanie

Box, ktorý zdieľa, môže aj hosťovať. Stránka ukazuje, čo hosťujete a koľko
zarábate. Hosťovanie používa ten istý účet na Trhu ako predaj úložiska alebo
výpočtového výkonu. Hosťovaný stroj sa dostane na internet, ale nie k vášmu
boxu ani k iným zariadeniam vo vašej domácej sieti.

Stranu edge nájdete vo [Virtuálnych strojoch](../in-depth/virtual-machines):
ako registrar predáva repliky, ako sa importujú disky a z akých dôvodov
stránka povie, že stroje nie sú dostupné.
