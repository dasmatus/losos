---
title: Kde bežia aplikácie
sidebar_position: 5
---

# Kde bežia aplikácie

LosOS Cloud a LosOS Repos sú služby samotného zariadenia, tak ako admin
stránky. Každá beží ako vlastná systémová služba s vlastným dátovým
adresárom a ani jedna nepotrebuje Docker Swarm ani mesh. Na každom zariadení
ich nájdete na tých istých adresách.

Aplikácie nainštalované z panela Obchod bežia na jednom z dvoch miest
podľa toho, pod kým bežia:

| Beží ako        | Kde beží                                                                                         |
| --------------- | ------------------------------------------------------------------------------------------------ |
| **notshared**   | Rootless Docker pod účtom `notshared` (doplnky na Podmane), pod vami. Mesh netreba.               |
| **shared**      | Rootless Docker pod účtom `shared`, ktorý beží iba vtedy, keď zariadenie zdieľa disk s mesh.     |

## Aplikácie zariadenia oddelene od mesh

Aplikácie zariadenia, ktoré bežia ako `shared`, bežia na jeho vlastnom
rootless Docker démone `shared`. [Mesh](../in-depth/mesh.md) je Docker Swarm,
spustený v LAN alebo za edge, a je to samostatná vrstva. LosOS aplikácie
zariadenia do Swarm mesh nikdy neumiestni. Vaše vlastné aplikácie sa musia
spustiť bez mesh a zariadenie sa každú noc o 00:07 reštartuje, takže výpadok
mesh cez polnoc ich nikdy nesmie odpojiť.

![Vnútri zariadenia: rootless Docker pre každý účet prevádzkuje aplikácie nainštalované ako shared, kým Docker Swarm je mesh s routing mesh, šifrovanou overlay sieťou losos-mesh a spoločným úložiskom Hivemind.](@site/docs/img/box-architecture-sk.svg)

## Kde sú aplikácie \{#where-the-apps-are}

![Obchod: vaše aplikácie, aplikácie na boxe a stránky pod položkou Obchod v bočnom paneli.](@site/docs/img/apps-sk.png)

| Aplikácia    | Adresa              | Poznámka                                                                                  |
| ------------ | ------------------- | ----------------------------------------------------------------------------------------- |
| LosOS Cloud  | `/cloud/`           | Aplikácie pre počítač a telefón dostanú adresu zariadenia bez cesty.                      |
| LosOS Repos    | `/repos/`             | Ak ho nechcete, vypnite ho na paneli Obchod.                                           |
| Admin stránky | `/`                | Iba LAN.                                                                                  |
| Príručka     | `/handbook/`        | Iba LAN.                                                                                  |
