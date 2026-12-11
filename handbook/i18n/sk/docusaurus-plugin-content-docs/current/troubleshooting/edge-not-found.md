---
title: Nenašiel sa žiadny edge
sidebar_position: 11
slug: /troubleshooting/edge-not-found
---

# Nenašiel sa žiadny edge

<div className="losos-symptom">

**Čo vidíte:** panel Mesh hlási **Hľadajú sa okrajové brány…** a kedy
naposledy hľadal; prepínače mesh a zdieľania disku sú sivé s textom
„Vyžaduje dostupnú okrajovú bránu.“; použitie zmien bolo odmietnuté
s hláškou „no edge gateway is reachable from this box“; verejné meno
zariadenia prestalo odpovedať.

</div>

## Čo zariadenie hľadá \{#what-the-box-looks-for}

![Čo zariadenie skúša každých 20 sekúnd: LAN cez mDNS; URL, ktorú nastavíte, je navyše; keď nič neodpovie, výsledok je Hľadajú sa okrajové brány.](@site/docs/img/edge-discovery-sk.svg)

Každých 20 sekúnd zariadenie hľadá edge samo. Predvolene počúva ohlásenia
v lokálnej sieti (`_losos-edge._tcp`), a tak nájde
[firemný edge](../types/company-edge) v tej istej LAN, bez adresy na
písanie. Ak nastavíte `losos.edgeGateway.registrarUrl`, pýta sa aj tej adresy, a
tak sa dostane k [edge LosOS](../types/official-edge) alebo k firemnému edge
inde. Predvolený hostiteľ nie je. Edge sa počíta, len čo odpovie jeho
`/health`. Panel Mesh vypíše každú okrajovú bránu, ktorú zariadenie našlo,
ako zoznam Wi-Fi: pripojenú navrchu, potom **Dostupné v tejto sieti**. Ak
nenašlo žiadnu, veta pod **Hľadajú sa okrajové brány…** hovorí, čo
zariadenie skúsilo:

| Panel hlási                                                                | Význam                                                                        |
| -------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| „Zariadenie prehľadalo svoju sieť a oslovilo `<address>`; nič neodpovedalo.“ | Zariadenie skúsilo oboje. Adresa je tá nastavená.                            |
| „Zariadenie prehľadalo svoju sieť a nič neodpovedalo.“                     | Žiadna adresa nie je nastavená, takže zariadenie prehľadalo iba lokálnu sieť. |
| „Zariadenie nemohlo prehľadať svoju sieť a inde nič neodpovedalo.“         | Služba mDNS zariadenia nebežala, takže edge v LAN by nenašlo, ani keby tam bol. Reštart službu vráti. |

## Z LAN \{#from-the-lan}

![Panel Mesh s hlásením Hľadajú sa okrajové brány a s tým, kedy zariadenie naposledy hľadalo.](@site/docs/img/mesh-searching-sk.png)

1. **Má zariadenie internet?** Edge na internete ho potrebuje, firemný edge
   v LAN nie. Prehľad ukazuje, či zariadenie odpovedá, ale kontrolku
   „internet“ zariadenie nemá. Skúste adresu edge vo vlastnom prehliadači
   z tej istej siete. Ak funguje iba lokálna sieť, pozrite
   [Funguje iba lokálna sieť](only-the-lan-works).
2. **Je adresa nastavená, keď treba?** Otvorte Nastavenia → Rozšírené a
   nájdite `losos.edgeGateway.registrarUrl`. Ak nie je nastavená, zariadenie
   prehľadáva iba lokálnu sieť. Nastavte ju iba pre edge, ktorý v tej sieti
   nie je. Firemný edge v LAN ohlasuje svoju vlastnú, zvyčajne
   `http://<edge>.local:8443`.
3. **Firemný edge v LAN: ten istý segment siete?** Ohlásenia mDNS
   neprechádzajú cez routery ani VLAN. Adresu edge zadajte ako náhradu,
   namiesto spoliehania sa na vyhľadávanie.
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
