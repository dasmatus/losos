---
title: Nenašiel sa žiadny edge
sidebar_position: 11
slug: /troubleshooting/edge-not-found
---

# Nenašiel sa žiadny edge

<div className="losos-symptom">

**Čo vidíte:** panel Mesh hlási **Žiadny edge gateway sa nenašiel**
a **Zdieľanie je vypnuté**; prepínače mesh a zdieľania disku sú sivé
s textom „Vyžaduje dostupný edge gateway.“; použitie zmien bolo
odmietnuté s hláškou „no edge gateway is reachable from this box“; verejné
meno zariadenia prestalo odpovedať.

</div>

## Čo zariadenie hľadá \{#what-the-box-looks-for}

![Čo zariadenie skúša každých 20 sekúnd: LAN cez DNS-SD a nastavenú adresu; keď neodpovie ani jedno, výsledok je Žiadny edge gateway sa nenašiel.](@site/docs/img/edge-discovery-sk.svg)

Každých 20 sekúnd si zariadenie hľadá edge gateway samo. Predvolene počúva
ohlásenia v lokálnej sieti (`_losos-edge._tcp`), a tak nájde
[firemný edge](../types/company-edge) v tej istej LAN, bez adresy na
zadávanie. Ak nastavíte `losos.edgeGateway.registrarUrl`, pýta sa aj tej
adresy, a tak sa dostane k [edge LosOS](../types/official-edge) alebo k
firemnému edge inde. Predvolený hostiteľ nie je. Edge gateway sa počíta,
len čo odpovie jeho `/health`. Panel Mesh vypíše každý edge gateway, ktorý
zariadenie našlo, a pri každom značku, či preukázal, že je oficiálny. Ak
nenašlo žiadny, veta pod **Žiadny edge gateway sa nenašiel** hovorí,
čo zariadenie skúsilo:

| Panel hlási                                                                | Význam                                                                        |
| -------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| „Zariadenie prehľadalo svoju sieť a oslovilo `<address>`; nič neodpovedalo.“ | Zariadenie skúsilo oboje. Adresa je tá nastavená.                            |
| „Zariadenie prehľadalo svoju sieť a nič neodpovedalo.“                     | Žiadna adresa nie je nastavená, takže zariadenie prehľadalo iba lokálnu sieť. |
| „Zariadenie nemohlo prehľadať svoju sieť a inde nič neodpovedalo.“         | Služba mDNS zariadenia nebežala, takže edge v LAN by nenašlo, ani keby tam bol. Reštart službu vráti. |

## Z LAN \{#from-the-lan}

![Panel Mesh s hlásením Žiadny edge gateway sa nenašiel a s tým, čo zariadenie prehľadalo a koho oslovilo.](@site/docs/img/mesh-none-sk.png)

1. **Má zariadenie internet?** Edge na internete ho potrebuje, firemný edge
   v LAN nie. Prehľad ukazuje, či zariadenie odpovedá, ale kontrolku
   „internet“ zariadenie nemá. Skúste adresu edge vo vlastnom prehliadači
   z tej istej siete. Ak funguje iba lokálna sieť, pozrite
   [Funguje iba lokálna sieť](only-the-lan-works).
2. **Je adresa nastavená, keď treba?** Otvorte Nastavenia → Rozšírené a
   nájdite `losos.edgeGateway.registrarUrl`. Keď nie je nastavená, zariadenie
   hľadá iba v lokálnej sieti. Nastavte ju len pre edge gateway, ktorý nie
   je v tej sieti. Firemný edge gateway v LAN ohlasuje svoju vlastnú,
   zvyčajne `http://<edge>.local:8443`.
3. **Firemný edge gateway v LAN: ten istý segment siete?** Ohlásenia mDNS
   neprechádzajú cez routery ani VLAN. Namiesto spoliehania sa na
   vyhľadávanie zadajte adresu edge gateway ako náhradu.
4. **Ohlasuje sa edge?** Zariadenia nájdu firemný edge v LAN iba vtedy, keď
   je zapnuté `losos.edgeGateway.lan.advertise`. Bez neho zariadenia potrebujú
   adresu edge. Túto možnosť nastavuje ten, kto edge prevádzkuje.
5. **Je toto zariadenie zaregistrované?** Edge prijíma iba zariadenia zo
   svojho zoznamu povolených, každé s tokenom. Vyhľadávanie registráciu
   nepotrebuje, tunel áno. Preinštalované zariadenie má novú identitu a ten,
   kto edge prevádzkuje, ho musí zaregistrovať znova.
6. **Bol edge preinštalovaný?** Zariadenie si pri prvom kontakte zapamätá
   kľúč tunela edge a znovu postavený edge s novým kľúčom zámerne odmietne.
   Prevádzkovateľ buď zapamätaný kľúč na zariadení vymaže, alebo zariadenie
   zaregistruje znova. Zapamätaný kľúč je súbor medzi tajomstvami zariadenia
   a dostane sa k nemu iba prestavba.

## Zariadenie sa pripojí znova samo \{#the-box-reconnects-on-its-own}

Keď edge znova odpovie, najbližšie hľadanie ho nájde do 20 sekúnd a panel
Mesh ho o pár sekúnd neskôr ukáže. Tunel sa obnoví bez reštartu. Kým
zariadenie nenachádza žiadny edge, odmieta *zapínanie* a to rieši stránka
[Zdieľanie je odmietnuté](sharing-refused).

Po desiatich minútach bez edge zariadenie, ktoré zdieľa úložisko, samo
vypne zdieľanie a panel Mesh ukáže **Zdieľanie pozastavené**. Minútu po
tom, ako edge znova odpovie, zariadenie zdieľanie zapne, bez vášho zásahu.
